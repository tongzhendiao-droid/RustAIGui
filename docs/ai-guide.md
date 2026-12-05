# AI 界面开发契约（协议 v1）

## 先确认职责

- JSON 描述界面，不执行代码、不授予权限。
- Rust 宿主维护业务状态、注册动作并处理消息。
- `render` 返回 iced Element，可嵌入任意 iced 应用。
- 节点 ID 仅用于定位，不能决定外观；用 `style.role` 指定文本层级。

## 最小合法文档

```json
{
  "version": 1,
  "title": "项目管理",
  "root": {
    "id": "page",
    "type": "column",
    "style": { "spacing": 20, "padding": 24 },
    "children": [
      { "id": "heading", "type": "text", "value": "我的项目", "style": { "role": "heading" } },
      { "id": "save", "type": "button", "label": "保存", "action": "project.save" }
    ]
  }
}
```

## 字段契约

文档必填：`version`（整数，只支持 1）、`title`（字符串）、`root`（节点）。

所有节点必填 `id`、`type`。ID 是区分大小写、全局唯一的非空字符串，建议使用稳定的点分路径。不因文案改变而改变 ID。

| type | 额外必填字段 | 含义 |
|---|---|---|
| column | children: 节点数组 | 纵向布局 |
| row | children: 节点数组 | 横向布局，不自动换行 |
| text | value: 字符串 | 静态文本，可包含换行 |
| button | label: 字符串，action: 字符串 | 按钮与宿主动作名称；可选 disabled 布尔值，默认 false |
| panel | children: 节点数组 | 带背景、边框与圆角的纵向卡片 |
| badge | label: 字符串 | 不可点击的胶囊标签 |
| divider | 无 | 水平分割线 |
| input | binding: 字符串 | 单行输入；可选 placeholder 字符串默认空、disabled 默认 false、required 非空错误消息字符串 |
| checkbox | binding、label: 字符串 | 布尔复选框；可选 disabled 默认 false、required 非空错误消息字符串 |
| select | binding: 字符串、options: 字符串数组 | Text 绑定下拉框；可选 placeholder 默认空、disabled 默认 false、required 错误消息 |
| toggle | binding、label: 字符串 | Bool 绑定开关；可选 disabled 默认 false、required 错误消息 |
| bound_text | binding: 字符串 | 动态文本，绑定值必须是 Text；支持 role |
| field_error | binding: 字符串 | 显示该绑定当前首条 required 错误，合法时为空 |

每个节点可选 `style`：

| 字段 | 默认值 | 范围与作用 |
|---|---|---|
| spacing | 16 | 0–65535 整数逻辑像素，仅 row/column/panel 子项间距 |
| padding | 0 | 0–65535 整数逻辑像素，节点四周外层容器留白 |
| role | body | body / heading / caption / accent，仅 text 生效 |
| variant | primary | primary / secondary / ghost / danger，作用于 button、badge |
| width | shrink | shrink / fill / {"fixed":240}，节点宽度策略 |
| height | shrink | shrink / fill / {"fixed":64}，节点高度策略 |
| align | start | start / center / end，row 的垂直对齐，column/panel 的水平对齐 |

默认文本尺寸：body/accent 17、heading 48、caption 13。宿主可通过 `Palette` 覆盖尺寸、正文、次级、强调色以及 surface、border、danger、radius。`Palette::default()` 为暗色，`Palette::light()` 为浅色；宿主还需同步选择 iced Theme 控制窗口等宿主控件。role 不改变按钮样式。按钮区分悬停、按下与禁用状态，disabled=true 不产生动作消息，但动作引用仍须注册校验。

未知字段、未知类型、未知 role、负数样式、重复/空 ID、空动作与不支持的版本均拒绝。不要添加 `class`、`css`、`onClick` 等尚未实现的字段。

## Rust 接入顺序

1. 使用 `Document::parse(source)`；不要用直接 serde 反序列化替代协议校验。
2. 创建 `Actions<State>`，通过 `register(name, handler)` 注册宿主能力。名称精确匹配，重复注册报错，旧处理器不被覆盖。
3. 调用 `actions.validate(&document)`，拒绝引用未注册动作的文档。
4. 在 view 中调用 `render(&document.root, palette, Message::Action)`。
5. 在 update 中调用 `actions.dispatch(&name, &mut state)`，处理返回的错误。

完整可编译代码见 `examples/counter.rs`。同步处理器只能快速更新状态，不要在其中阻塞网络/磁盘。需要异步任务时可不用 Actions，直接将 render 生成的消息接入宿主 iced Task 流程；仍须调用 `document.validate_actions(allowed_names)` 检查能力引用。动作注册不是操作系统沙箱，业务权限检查仍由宿主负责。

## 修改与重新加载

先解析候选文档，再校验动作；全部成功才替换当前文档。业务状态独立存储，不随替换清零。Studio 已实现此流程，但自动监听和通用 reload API 尚未提供。

修改时保留无关节点 ID；先局部修改 JSON，再运行结构检查与项目测试。`Document::inspect()` 输出声明树，不包含实际布局边界，也不能替代截图验收。

## 样式目录与调整

运行 `cargo run --example components`，查看真实库组件。顶部可以切换深浅主题、强调色与圆角。编辑 `ui/components.json` 后点击 Reload JSON 调整间距、留白、宽度、文本角色和变体。无效修改保留旧界面，动作按钮只显示事件，不执行删除等业务操作。

`panel` 默认有 16 逻辑像素内部留白，style.padding 为其外层容器额外留白。row 不自动换行；窄窗口需要宿主调整布局，不要假设 width=fill 自动实现响应式。

## 布局尺寸与选择控件

运行 `cargo run --example preferences` 查看固定宽度标签、居中对齐行、右对齐操作区、下拉框与开关。布局由 `ui/preferences.json` 定义，宿主业务在独立 example 内。

width/height 共用 Rust `Width` 枚举：`Shrink`、`Fill`、`Fixed(u16)`。固定尺寸是 0–65535 整数逻辑像素，受父布局约束，不代表突破父容器的强制尺寸。height 应用在外层容器以及行列布局；叶控件保持其内部默认排列。panel 固定内部留白仍计入布局。align 不改变叶控件内部文字对齐；只有交叉轴有空余空间时对齐效果才明显。fill 高度需要有限父高度，在垂直滚动区域不要依赖 fill。当前没有 min/max、百分比、自动换行或完整 CSS。

select.options 必须非空，每项去除空白后非空，且按原始字符串精确去重。Text 值为空字符串表示未选择；非空值必须精确匹配 options。disabled 选择框目前渲染为不可点击的按钮式当前值（iced PickList 没有禁用 API），不会打开菜单；它仍须满足类型与选项校验。toggle 复用 Bool 规则。

## 表单绑定与声明式校验

完整独立应用：`cargo run --example form`，文档在 `ui/form.json`。这些组件不是示例专用：公开 API 为 `Bindings`、`Value`、`UiEvent` 和 `render_bound`。

- 宿主用 `Bindings::new` 声明键值；Value 只有 Text(String) 和 Bool(bool)，不自动转换。初始化重复键采用最后一项，调用方应使用唯一键。
- input / bound_text / select 必须引用 Text，checkbox / toggle 必须引用 Bool，field_error 必须引用存在的键。`Document::validate_bindings` 校验全部引用（含禁用字段），错误带节点 ID。共享同一键的组件必须有一致类型。
- `render_bound(&document, &state, palette, Message::Ui)` 返回 Result<Element, String>，每次渲染校验引用，错误交由宿主显式显示。不静默补默认值。
- 控件产生 `UiEvent::Change { node_id, value }`，宿主调用 `state.apply(&document, &event)`。它先校验文档，再拒绝未知节点、非输入节点、禁用节点和错误类型；更新先在候选状态验证整个文档，包括共享键的所有 select 选项约束，失败不改变状态。Action 仍由宿主注册/校验/分发，apply 不执行动作。
- 宿主更新派生文案使用 `state.set(key, Value::Text(...))`。set 只允许已有键及原类型，不持有文档，所以宿主直接 set 后须验证文档选项约束；render_bound 也会拒绝无效值。state 与 document 独立，重新加载前须同时验证动作和绑定，再替换文档。
- `required` 是错误消息而非布尔值：Text 去除首尾空白后为空、Bool 为 false 时失败。禁用字段不参加 required 校验，但仍校验绑定类型。`field_errors` 返回按绑定键索引的错误，同键多条规则取文档顺序首条。输入非法业务值仍允许写入，错误由规则展示。
- required 错误立即显示，无 touched/dirty 延迟策略。提交按钮不会自动禁用，宿主提交前必须检查 `document.field_errors(&state)?` 是否为空。
- 表单控件及下拉菜单现在从 Palette 派生配色，不再混用宿主默认强调色；输入框统一圆角、留白、悬停与焦点边框，required 失败时使用 danger 边框。禁用状态优先弱化显示。宿主可用 `.theme(palette.theme())` 同步窗口与其他 iced 控件；输入标签布局仍由声明结构控制。
- 旧 `render` 签名及旧 JSON 保持兼容；绑定组件必须用 render_bound。误用旧 render 会显示明确诊断文字，不触发绑定事件。

例：`{"id":"name","type":"input","binding":"project.name","required":"请输入名称"}`。binding 是字面键名，不解释点分路径、不执行模板表达式。密码控件尚未提供，不用普通输入绑定存放密钥。

## 当前边界

- 已支持单行输入、复选框、下拉框、开关和 Text/Bool 绑定；尚不支持多行编辑、滑块、条件节点、循环、异步校验、复杂验证规则、图片、动画、网格或自动响应式布局。
- 文档结构可序列化；公共 Rust 字段可直接构造，但这样不会自动执行 parse 的校验。
- 未对不可信超大文档设置资源配额；不要直接把远端输入视为安全内容。
- 首版样式变量不是完整设计系统；视觉与性能不能仅凭构建成功判断。

## 验收命令

`cargo test --all-targets` 验证库、应用目标和示例测试；`cargo test --doc` 编译并执行库文档代码；`cargo clippy --all-targets -- -D warnings` 检查所有目标。涉及外观还必须实际启动窗口检查。
