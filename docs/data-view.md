# 固定行高虚拟列表与表格

这是一套独立公共 Rust 数据视图 API，单列是列表、多列是表格，复用同一虚拟化实现。数据不塞进 `Document` / JSON / Bindings；当前没有新增 JSON Kind，不要生成 `virtual_list` 或 `table` 节点。宿主在初始化时构建 `DataView` 并将其 Element 嵌入布局。统一中文面板已经同时展示一万行列表与表格。

## 接入

```rust
use luma_native::{DataColumn, DataEvent, DataView, Palette};
let mut table = DataView::new(
    vec![DataColumn { label: "项目".into(), width: 240 }],
    vec![vec!["示例项目".into()]],
    36, 288, 3,
)?;
// view: table.view(palette, Message::Table)
// update: return table.apply_task(event)?; // 执行键盘导航产生的原生滚动 Task
# Ok::<(), String>(())
```

- `new(columns, rows, row_height, viewport_height, overscan)` 一次性转移数据所有权并校验。不在 view 中重新构造数据集。
- 列非空，列宽至少24逻辑像素；每行单元格数必须等于列数。行高至少24，视口高度至少一行；overscan 0–64。
- 总数据高度及总列宽最多16,777,216逻辑像素，避免 f32 滚动坐标超出整数精度预算。
- `view(palette, on_event)` 只构造当前可见范围及两侧 overscan 的按钮/文本，上下剩余数据由两个占位空间表示，不构造隐藏行，不复制全部字符串。
- 共享固定列宽用于表头和内容。表头位于内部垂直滚动区之外；外层同一个原生水平滚动区统一平移表头与内容。支持水平触控板/滚动条、Shift+滚轮；内层不截获横向手势。不支持自动压缩列宽或可变行高。
- 单元格不换行，超出固定区域裁剪。只读文本，点击整行选择；不是单元格编辑器。

## 事件和生命周期

`DataEvent::Scroll { revision, offset }` 由原生 Scrollable 回调生成，offset 为逻辑像素。非有限值、负值、过期 revision 拒绝，过大偏移夹到末尾。宿主必须把事件传回同一个 DataView。

`DataEvent::Select { revision, index }` 由已挂载行生成，拒绝越界、过期版本、非已构建范围。`selected()` 返回行索引，`row(index)` 返回借用数据。选中行不因滚出视口丢失。

`replace(rows)` 保留旧接口语义：成功清除选择并归零垂直滚动，保留当前排序/筛选；失败不改变数据或状态。新旧接口都递增 revision 拒绝旧事件。

### 稳定 ID、排序与筛选

- 新接口 `DataView::with_ids(columns, Vec<DataRow { id, cells }>, row_height, viewport_height, overscan)`；ID 非空且全局唯一。`replace_with_ids` 按 ID 保留选择，删除所选 ID 才清除；成功归零垂直滚动，横向原生视口保持。旧 `new` 自动使用源索引十进制 ID，不能跨替换承诺业务身份。
- `set_query(filter, Some((column, descending)))`：区分大小写的全单元格子串匹配、稳定字典序排序（非数字语义）。`None` 恢复源顺序。只在调用时或数据替换时构建索引，不每帧排序筛选；相同查询不增加 revision。面板的筛选输入只更新草稿，点击“应用筛选”才执行扫描。
- `len` 是筛选后行数，`total_len` 是源数据量；`row/row_id/selected` 使用当前可见顺序索引，`selected_id` 返回稳定 ID。所选 ID 被筛掉时仍保留，`selected` 为 None，清除筛选后恢复。零结果显示中文空状态。
- 每个挂载槽使用精确身份 Guard；revision、索引或滚动偏移变化会丢弃旧按钮按压状态，普通不变重建仍能正确完成按下→松开。避免 keyed diff 将 Space/其他行状态复用导致 panic 或错误选行。

### 键盘与定位

点击数据视图后，上下箭头产生 `DataEvent::Navigate { revision, direction: -1|1 }`，宿主通过 `apply_task` 更新选择并执行返回的原生滚动 Task。点击外部、Tab、Escape、窗口失焦退出导航；不是完整无障碍焦点系统。`apply` 仍兼容，但处理 Navigate 后如果不执行 scroll Task，原生视口不会同步。

`scroll_to_id::<Message>(id)` 选择并显示筛选内的目标，宿主必须执行返回 Task；不存在或被过滤的 ID 报错且不改状态。没有选择时 Down 选首行、Up 选末行。固定配置视口小于父限制时正常定位；父区域强制压缩时定位按配置高度计算，不承诺最底部选中行始终在被压缩的可见区。

视口和行高在构造时固定。真实父限制可以缩小控件，此时按配置视口多构建少量行（不遗漏），不是随窗口自动扩大的列表。模态打开时宿主需卸载/隔离其他交互（统一目录已遵守）。资源注册与声明树检查不会自动包含这套独立数据视图。

## 性能与验证

- 数据存储/替换/筛选：与总数据量相关，排序 O(N log N)，由宿主低频执行；索引 O(N)，仅复制源行索引不复制全部文本。
- 范围计算：O(1)。每帧构建、文本排版和布局：O((视口行数+overscan)×列数)，原生 keyed diff仅处理挂载子项。
- 元素借用原字符串；初始化和替换之外不复制数据集。文本排版仍有正常可见项成本，不是零成本渲染。

```bash
cargo run --release --example data_bench
```

基准执行真实 Element 构建、Tree 和 tiny-skia Widget::layout（不是只构造 Element），每组100次、5组中位数。本批加入水平视口与精确状态 Guard 后，100/10,000/100,000行均构建13行，本机 release 复测耗时约118/117/126微秒。上一批主方记录约107/108/111微秒；不同运行环境/负载不能据此作严格增幅归因，但两版工作量均不随总行数线性增长；排除数据初始化，不测GPU提交、实际屏幕滚动、输入延迟或Web对照。不能把该结果称为整体GUI帧率。

测试另测10,000行中部只构建14行，真实布局节点数小于160，内容总高度320,000、表头与单元格宽度一致。原生 Widget::update 测试覆盖按下→重建→松开、真实滚轮→重建→松开、替换/排序期间取消按压、键盘事件、执行 scroll Task 后点击目标区域、横向原生偏移、空数据恢复及状态原子性。不以直接 apply 代替真实事件回归。尚未截图/实机滚动验收。
