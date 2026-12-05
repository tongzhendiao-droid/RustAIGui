# 视觉资源与完整交互（公开 API）

所有能力都在 `cargo run --example components` 的同一个中文面板，不需要另开示例。新增 7 种节点，总计 25 种。

## 节点契约

公共 id/type/style 不变；额外字段之外的未知字段仍拒绝。

| type | 必填 | 可选 |
|---|---|---|
| image | asset（宿主注册键）、alt（非空说明） | 无 |
| svg | asset、alt | 无 |
| text_area | binding（Text） | placeholder=""、disabled=false |
| radio_group | binding（Text）、options（非空唯一字符串数组） | disabled=false |
| menu | label、labels、actions（非空且长度一致） | disabled=false |
| toast | binding（Bool）、title、value | 无 |
| modal | binding（Bool）、title、focus、restore_focus、children | 无 |

菜单每项标签必须唯一，选择产生 UiEvent::Action，不隐式执行功能；宿主仍须完整注册和校验动作。当前菜单为原生下拉命令菜单，不是系统菜单栏/右键菜单。radio_group 值必须为空或匹配选项，禁用时展示只读选中标记（底层 Radio 无禁用接口）。toast 为可关闭行内通知，不是系统通知，不自动计时消失；宿主可重新置 Bool=true。

## 资源缓存

宿主创建 `Runtime::default()`，通过 `runtime.assets.image(key, bytes)` / `.svg(key, bytes)` 显式注册。JSON 不接受路径/URL，不触发文件或网络读取。注册 PNG/JPEG 一次性解码为 RGBA、生成稳定句柄；渲染只查询和克隆句柄，不重新解码。SVG 在注册时验证并规范化，外部 href 与嵌入图片禁用；原生渲染器首次使用时解析规范化 SVG，此后复用句柄缓存。资源重注册显式替换缓存，`remove` 释放宿主引用，GPU资源生命周期由 iced 管理。

注册失败返回 Err，并缓存失败状态，组件显示 alt 与错误说明；未注册/类型错误也明确显示。`Assets::status` 可以查询结果。图片编码上限16MiB、边长8192、解码分配上限64MiB；SVG编码上限2MiB。这不是针对恶意复杂SVG的完整沙箱，宿主应注册可信资源。注册可能耗时，应放初始化或宿主后台加载流程，不放view。当前示例只用自制SVG/PNG，不联网。

`Assets::validate(&document)` 按需检查整个声明树（含隐藏分支），一次返回所有缺失、注册失败或类型不匹配的资源及节点 ID；只查缓存、不读取文件、不解码。它不验证绑定或结构，需结合 Document 校验使用。统一面板的节点检查输出包含 `nodes` 与 `resource_errors`，不在每帧自动执行资源扫描。

## Runtime 与渲染

1. 解析文档、初始化Bindings、validate_actions。
2. 创建Runtime并注册资源，`runtime.sync(&document, &bindings)?` 初始化持久多行状态。
3. view调用 `render_experience(&document, &bindings, &runtime, palette, Message::Experience)`。
4. 普通Change和编辑事件交给 `runtime.apply(&document, &mut bindings, event)`；动作先检查 `runtime.allows_action(...)`，再由宿主处理。
5. 接受重载/外部状态更新后调用sync；保持未改变编辑器的光标和历史。旧render/render_bound API仍支持旧节点，新资源/编辑器需要完整Runtime接口。

Runtime不存全局数据、不后台轮询、不自行写文件。动作允许查询仅约束可见启用控件与当前模态作用域，不替代业务权限。

## 多行编辑

使用 iced 原生 TextEditor::Content 持久保存选择、光标和滚动，不用单行输入拼接。`ExperienceEvent::Edit` 传递真实编辑/选择/滚动动作；支持Ctrl/Cmd+Z、Ctrl/Cmd+Shift+Z及公开Undo/Redo事件。

撤销采用单编辑器文本快照，每个历史栈最多64项、4MiB；不是大型代码编辑器的rope增量历史，真实文本编辑仍有全文复制和绑定校验成本。移动/选择/滚动不生成文本历史，也不复制全部Bindings。撤销/重做重建内容，光标回到原生默认位置（不承诺恢复滚动/选择）。外部修改绑定会重建对应编辑器并清空该编辑器历史，共享绑定同步到其他编辑器。非法候选文本（如与Select共享绑定却不在选项中）回滚文本及光标；禁用/隐藏/模态外编辑事件拒绝。不要将密码放入这些调试示例。

中文显示与粘贴可由原生字体处理；本批未实机验收FCITX 5组合输入，不声称完整输入法兼容。

## 弹窗与焦点协议

modal 是声明在任意布局中的节点，关闭时不占空间；同一时刻最多一个可见modal打开，禁止嵌套modal。focus必须指向内部启用的input/text_area，restore_focus必须指向外部启用input/text_area，打开时两个目标都须声明可见。

打开时render_experience**仅挂载弹窗子树**，外部控件卸载；返回填满父区域的深色遮罩和居中内容，不是透明展示背景的玻璃浮层。这样背景不会参与鼠标、键盘或焦点遍历。关闭后业务Bindings和多行Content保留，但原生背景滚动/瞬时控件状态可能重置。

宿主必须让返回Element独占交互区域（目录打开时隐藏工具栏/检查栏），并执行以下协议：
- 每次事件或重载后调用 `runtime.focus_transition(...)`；返回Some(id)时运行 `iced::widget::operation::focus(id)` Task。
- Escape派发 `ExperienceEvent::CloseModal`；关闭按钮发同一事件。点击遮罩不关闭，避免误操作。
- Tab/Shift+Tab派发原生focus_next/focus_previous操作（只有弹窗输入被挂载）。
- 原生Button目前不提供可设置ID的键盘焦点，关闭提供Escape替代；不能声称所有按钮完整键盘/无障碍支持。

本批测试覆盖焦点目标状态转换和真实布局尺寸，但不等于操作系统焦点/屏幕阅读器验收。集成范例在examples/components.rs，不省略Task返回值。
