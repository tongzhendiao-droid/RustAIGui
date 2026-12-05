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
// update: table.apply(event)?;
# Ok::<(), String>(())
```

- `new(columns, rows, row_height, viewport_height, overscan)` 一次性转移数据所有权并校验。不在 view 中重新构造数据集。
- 列非空，列宽至少24逻辑像素；每行单元格数必须等于列数。行高至少24，视口高度至少一行；overscan 0–64。
- 总数据高度最多16,777,216逻辑像素，避免 f32 滚动坐标超出整数精度预算。
- `view(palette, on_event)` 只构造当前可见范围及两侧 overscan 的按钮/文本，上下剩余数据由两个占位空间表示，不构造隐藏行，不复制全部字符串。
- 共享固定列宽用于表头和内容。表头位于内部垂直滚动区之外，滚动内容不带走表头。窄父容器裁剪，不自动压缩列宽；没有横向滚动、排序、筛选或可变行高。
- 单元格不换行，超出固定区域裁剪。只读文本，点击整行选择；不是单元格编辑器。

## 事件和生命周期

`DataEvent::Scroll { revision, offset }` 由原生 Scrollable 回调生成，offset 为逻辑像素。非有限值、负值、过期 revision 拒绝，过大偏移夹到末尾。宿主必须把事件传回同一个 DataView。

`DataEvent::Select { revision, index }` 由已挂载行生成，拒绝越界、过期版本、非已构建范围。`selected()` 返回行索引，`row(index)` 返回借用数据。选中行不因滚出视口丢失。

`replace(rows)` 校验成功才替换；失败保留数据、选择、滚动、revision。成功会清除选择、归零滚动、新建原生滚动身份并递增 revision，旧队列事件被拒绝。行身份为“当前版本+索引”，不承诺跨数据替换保持选择。可见行使用 keyed Column，以免滚动时不同索引错误复用按钮按压状态。

视口和行高在构造时固定。真实父限制可以缩小控件，此时按配置视口多构建少量行（不遗漏），不是随窗口自动扩大的列表。模态打开时宿主需卸载/隔离其他交互（统一目录已遵守）。资源注册与声明树检查不会自动包含这套独立数据视图。

## 性能与验证

- 数据存储/替换：O(总行数×列数)，由宿主低频执行。
- 范围计算：O(1)。每帧构建、文本排版和布局：O((视口行数+overscan)×列数)，原生 keyed diff仅处理挂载子项。
- 元素借用原字符串；初始化和替换之外不复制数据集。文本排版仍有正常可见项成本，不是零成本渲染。

```bash
cargo run --release --example data_bench
```

基准执行真实 Element 构建、Tree 和 tiny-skia Widget::layout（不是只构造 Element），每组100次、5组中位数。当前机器100/10,000/100,000行均构建13行，最终版本复测耗时约136/106/119微秒；排除数据初始化，不测GPU提交、实际屏幕滚动、输入延迟或Web对照。不能把该结果称为整体GUI帧率。

测试另测10,000行中部只构建14行，真实布局节点数小于160，内容总高度320,000、表头与单元格宽度一致；覆盖空数据、无效事件、数据替换、overscan和末端夹取。尚未截图/实机滚动验收。
