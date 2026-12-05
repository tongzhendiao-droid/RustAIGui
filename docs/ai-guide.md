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
| row | children: 节点数组 | 横向布局，style.wrap=true 时原生换行 |
| text | value: 字符串 | 静态文本，可包含换行 |
| button | label: 字符串，action: 字符串 | 按钮与宿主动作名称；可选 disabled 布尔值，默认 false |
| panel | children: 节点数组 | 带背景、边框与圆角的纵向卡片 |
| badge | label: 字符串 | 不可点击的胶囊标签 |
| divider | 无 | 水平分割线 |
| input | binding: 字符串 | 单行输入；可选 placeholder 字符串默认空、disabled 默认 false、required 非空错误消息字符串 |
| checkbox | binding、label: 字符串 | 布尔复选框；可选 disabled 默认 false、required 非空错误消息字符串 |
| select | binding: 字符串、options: 字符串数组 | Text 绑定下拉框；可选 placeholder 默认空、disabled 默认 false、required 错误消息 |
| toggle | binding、label: 字符串 | Bool 绑定开关；可选 disabled 默认 false、required 错误消息 |
| slider | binding: 字符串，min/max/step: i32 整数 | Number 整数滑块；可选 disabled 默认 false |
| bound_text | binding: 字符串 | 动态文本，支持 Text 或 Number 十进制显示；支持 role |
| field_error | binding: 字符串 | 显示该绑定当前首条 required 错误，合法时为空 |
| tabs | binding: 字符串、labels: 字符串数组、children: 节点数组 | Text 值为直接子节点 ID；可选 disabled=false |
| disclosure | binding、label: 字符串，children: 节点数组 | Bool 控制展开；可选 disabled=false |
| tooltip | tip: 字符串，children: 节点数组 | 恰好一个子节点，原生上方悬停提示 |
| notice | title、value: 字符串 | 非空白行内常驻通知，无系统消息或自动关闭 |

每个节点可选 `style`：

| 字段 | 默认值 | 范围与作用 |
|---|---|---|
| spacing | 16 | 0–65535 整数逻辑像素，仅 row/column/panel 子项间距；换行 row 同时作为行距 |
| wrap | false | 布尔值，仅 row 生效，启用原生自动换行；其他节点忽略 |
| padding | 0 | 0–65535 整数逻辑像素，节点四周外层容器留白 |
| role | body | body / heading / caption / accent，仅 text 生效 |
| variant | primary | primary / secondary / ghost / danger，作用于 button、badge |
| width | shrink | shrink / fill / {"fixed":240} / {"fill_portion":2}，节点宽度策略 |
| height | shrink | shrink / fill / {"fixed":64} / {"fill_portion":2}，节点高度策略 |
| min_width / max_width | null | 可选 0–65535 整数逻辑像素，外层宽度下限/上限 |
| min_height / max_height | null | 可选 0–65535 整数逻辑像素，外层高度下限/上限 |
| align | start | start / center / end，row 的垂直对齐，column/panel 的水平对齐 |
| surface | flat | flat / raised / accent，仅 panel：平面 / 浮起 / 原生渐变强调 |
| radius | null | null 跟随 Palette.radius；0–65535 整数覆盖 panel 圆角，0 为直角 |
| shadow | auto | auto / none / soft / strong，仅 panel；auto 在 flat 无阴影，其他为 soft |
| inset | 16 | 0–65535 整数，仅 panel 内部留白；padding 仍是外部留白 |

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

公共 `ReloadFile::open(path, actions, &bindings)` 加载初始文档；`poll(actions, &bindings)` 返回 ReloadStatus::Unchanged / Reloaded，错误为保留路径及 I/O 原因的 ReloadError。调用 document() 读取唯一有效文档。候选结构、动作、所有分支绑定全部校验成功才替换，失败保留原文档；初始失败明确报错，不生成替代内容。文件内容未变化也检查当前动作与绑定。失败后重试可恢复，绑定状态由宿主持有不被清空。

统一目录启用 iced smol 的 1 秒 subscription，每次调用公共 poll；也保留手动重载按钮。每次同步读取并比较小文件完整内容，不依赖 mtime，不是底层文件 watch。相同错误不重复打印，底部持续显示失败状态，修正后显示恢复；适合本地小 JSON，大文件或慢存储应由宿主安排异步任务，不在 UI 更新内阻塞读取。

修改时保留无关节点 ID；先局部修改 JSON，再运行结构检查与项目测试。`Document::inspect()` 输出声明树，不包含实际布局边界，也不能替代截图验收。

## 样式目录与调整

运行 `cargo run --example components`，在同一个面板查看全部现有 Kind：column、row、text、button、panel、badge、divider、input、checkbox、select、toggle、slider、bound_text、field_error、tabs、disclosure、tooltip、notice，共 18 种。顶部工具栏固定显示，可切换深浅主题、强调色与圆角；底部固定显示事件状态。

目录通过 render_bound 渲染，输入与勾选等事件由 Bindings::apply 处理，动态文本即时读取相同状态；校验表单 调用 field_errors，仅在内存展示提交结果。禁用输入、下拉、复选框、开关均有对照，不执行真实删除、保存或联网。编辑 `ui/components.json` 后每秒自动检查，也可点击 重载界面：结构、动作、绑定类型及选项约束全部检查通过才替换，失败保留旧文档与状态。新增绑定键需同时更新宿主初始化，不能只在 JSON 中引用不存在的键。

`panel` 默认有 16 逻辑像素内部留白，可用 style.inset 调整，style.padding 为其外层容器额外留白。row 默认不换行，需显式设置 style.wrap=true；不要假设 width=fill 自动启用换行或响应式断点。

### 面板视觉层级

例如 `"style":{"surface":"accent","shadow":"soft","inset":32,"radius":24,"width":"fill"}`。这些字段作用于 panel 和 notice 的表面，不改变子控件主题，不根据 ID 选择样式。旧 JSON 默认仍为平面卡片。Rust 构造 Style 时建议 `..Style::default()`，完整结构体字面量需补新字段。

accent 使用 iced 原生三段线性渐变，颜色由 surface/accent 混合生成，跟随主题及强调色，不接受任意 CSS 或图片背景。raised 使用轻微提亮的面色与投影；阴影预设软阴影偏移 3、模糊 12，强阴影偏移 8、模糊 24（逻辑像素）。shadow=none 可以显式关闭。阴影不占布局空间，滚动裁剪边界附近应留足 padding；不是背景模糊或玻璃效果。

目录展示三个层级、渐变主面板与独立操作区。圆角按钮只影响未显式指定 radius 的面板。风格计算有测试，但不能替代屏幕上的对比度、裁剪和交互验收。

## 布局尺寸与选择控件

运行 `cargo run --example preferences` 查看固定宽度标签、居中对齐行、右对齐操作区、下拉框与开关。布局由 `ui/preferences.json` 定义，宿主业务在独立 example 内。

width/height 共用 Rust `Width` 枚举：`Shrink`、`Fill`、`Fixed(u16)`、`FillPortion(u16)`。固定尺寸是 0–65535 整数逻辑像素；比例必须为 1–65535，0 会被拒绝。父 row 的横轴或 column 的纵轴上，fill_portion 按剩余空间分配份额；fill 等价于 1 份，不是百分比。例如同一行两个子节点分别设 `"width":{"fill_portion":1}` 和 `"width":{"fill_portion":2}`。

min_width/max_width/min_height/max_height 默认 null，0 为合法尺寸；min 不得大于 max，fixed 不得落在所声明区间外。矛盾配置在 parse 阶段报错并包含节点 ID。所有约束作用于包含 style.padding 的外层区域；panel.inset 是面板内部留白，也计入整体尺寸。父布局限制优先，min 不会强制撑破不足的父区域；max 限制下的多余空间不保证重新分配给其他兄弟。

实现直接使用 iced 原生布局：FillPortion 映射原生比例，max 使用 Container 上限；iced Container 没有通用 min API，仅声明 min 的轴增加原生行/列与零厚度占位元素提供固有下限，不引入自定义多轮测量算法。max 使用外层约束容器；完全未指定 min/max 的旧节点不增加这些包装。

height 应用在外层容器以及行列布局；叶控件保持其内部默认排列。align 不改变叶控件内部文字对齐；只有交叉轴有空余空间时对齐效果才明显。fill/fill_portion 高度需要有限父高度，在垂直滚动区域不要依赖它们。当前没有百分比或完整 CSS。统一中文目录的“布局 / 比例与边界”区展示 1:2 行布局、有界内容面板，以及自然宽度按钮和固定宽度卡片换行，无新增绑定或业务状态。

行换行示例：`"style":{"width":"fill","wrap":true,"spacing":12}`。实现直接调用 iced 原生 Row::wrap，不新增自定义测量循环；spacing 同时决定水平间距和换行行距，align 保留每一行内部的交叉轴对齐。外层 padding 会缩小可用内容宽度，参与换行阈值计算。推荐使用自然宽度（shrink）或固定宽度子项；换行布局按子项测量尺寸顺序排列，不是 CSS flex-wrap，也不按每行剩余空间重新分配 fill_portion 比例。需要比例分栏时保留不换行 row；固定高度仍受原有约束，不保证容纳全部换行内容。wrap=false 和省略 wrap 保持旧路径，非 row 节点忽略该字段。已有真实 Widget::layout 测试验证宽/窄父约束、padding 和 spacing，不等于完整响应式系统。

select.options 必须非空，每项去除空白后非空，且按原始字符串精确去重。Text 值为空字符串表示未选择；非空值必须精确匹配 options。disabled 选择框目前渲染为不可点击的按钮式当前值（iced PickList 没有禁用 API），不会打开菜单；它仍须满足类型与选项校验。toggle 复用 Bool 规则。

## 表单绑定与声明式校验

完整独立应用：`cargo run --example form`，文档在 `ui/form.json`。这些组件不是示例专用：公开 API 为 `Bindings`、`Value`、`UiEvent` 和 `render_bound`。

- 宿主用 `Bindings::new` 声明键值；Value 包含 Text(String)、Bool(bool) 和 Number(i32)，不自动转换。初始化重复键采用最后一项，调用方应使用唯一键。
- input / select / tabs 必须引用 Text，checkbox / toggle / disclosure 必须引用 Bool，slider 必须引用 Number；bound_text 接受 Text 或 Number（不接受 Bool），field_error 必须引用存在的键。`Document::validate_bindings` 校验全部引用（含禁用字段），错误带节点 ID。共享同一键的组件必须有一致类型。
- `render_bound(&document, &state, palette, Message::Ui)` 返回 Result<Element, String>，每次渲染校验引用，错误交由宿主显式显示。不静默补默认值。
- 控件产生 `UiEvent::Change { node_id, value }`，宿主调用 `state.apply(&document, &event)`。它先校验文档，再拒绝未知节点、非输入节点、禁用节点和错误类型；更新先在候选状态验证整个文档，包括共享键的所有 select 选项约束及 slider 范围/步长约束，失败不改变状态。Action 仍由宿主注册/校验/分发，apply 不执行动作。
- 宿主更新派生文案使用 `state.set(key, Value::Text(...))`。set 只允许已有键及原类型，不持有文档，所以宿主直接 set 后须验证文档选项约束；render_bound 也会拒绝无效值。state 与 document 独立，重新加载前须同时验证动作和绑定，再替换文档。
- `required` 是错误消息而非布尔值：Text 去除首尾空白后为空、Bool 为 false 时失败。禁用字段不参加 required 校验，但仍校验绑定类型。`field_errors` 返回按绑定键索引的错误，同键多条规则取文档顺序首条。输入非法业务值仍允许写入，错误由规则展示。
- required 错误立即显示，无 touched/dirty 延迟策略。提交按钮不会自动禁用，宿主提交前必须检查 `document.field_errors(&state)?` 是否为空。
- 表单控件及下拉菜单现在从 Palette 派生配色，不再混用宿主默认强调色；输入框统一圆角、留白、悬停与焦点边框，required 失败时使用 danger 边框。禁用状态优先弱化显示。宿主可用 `.theme(palette.theme())` 同步窗口与其他 iced 控件；输入标签布局仍由声明结构控制。
- 旧 `render` 签名及旧 JSON 保持兼容；绑定组件必须用 render_bound。误用旧 render 会显示明确诊断文字，不触发绑定事件。

例：`{"id":"name","type":"input","binding":"project.name","required":"请输入名称"}`。binding 是字面键名，不解释点分路径、不执行模板表达式。密码控件尚未提供，不用普通输入绑定存放密钥。

## 整数滑块

示例：`{"id":"volume","type":"slider","binding":"volume","min":0,"max":100,"step":5,"style":{"width":"fill"}}`，宿主初始化 `Value::Number(50)`。min/max/step 必填且为 i32 整数，要求 min < max、step > 0、(max-min) 能被 step 整除；当前值必须在闭区间且相对 min 对齐。差值和步长计算使用 i64 避免 i32 极值溢出。范围可以跨零或全为负数。

渲染内部把整数映射到从零开始的步索引，避免原生控件的键盘步进与非零起点错位。绑定与事件均保持 i32，不接受小数或字符串转换。滑块无 required 属性，因为初始化必须提供合法数值；非法事件拒绝且保留旧状态。共享键的所有滑块（含禁用项）都参与约束校验。

禁用滑块显示为不可交互的数值进度轨道，旁边可用 bound_text 显示精确整数；不伪造拖动消息。该轨道像素比例使用 f32，仅用于绘制，不改变精确绑定。旧 render 不能渲染绑定滑块，须使用 render_bound。

## 中文目录

统一面板的标题、按钮、提示、必填错误和选项已中文化；ID、动作与绑定名不翻译。当前示例指定系统字体族 `Noto Sans CJK SC`（本机已查询到），不捆绑字体、不修改系统配置；其他系统需提供该字体或自行更换 default_font。高级诊断保留在终端，面板显示中文失败说明。旧版目录已实机确认主体中文、工具写入中文与动态预览、主题/选择/滑块/提交流程；这不等于 FCITX 5 组合输入验收。本批窗口标题使用 ASCII 的 Luma Component Gallery 避免标题装饰中文缺字，主体仍中文；新增组件和自动轮询尚待运行新二进制实机验收。

## 标签页、折叠区、提示和通知

`tabs.labels` 非空白且数量与非空 children 相同，绑定 Text 必须精确匹配一个直接子节点 ID，不能用标签文案或索引。`disclosure` 的 label 非空白，绑定 Bool。两者切换均产生 UiEvent::Change，交给 Bindings::apply；隐藏字段的值保留，伪造隐藏节点变更被拒绝。disabled 仅禁止切换/展开，不递归禁用当前可见子控件。

所有分支（含隐藏分支）仍执行唯一 ID、结构、动作和绑定约束校验；required 只检查当前可见分支，未激活标签页或折叠区不阻止提交。切换前候选状态仍整体校验。`tooltip` 的 tip 非空白且恰好一个孩子，不提供绑定；`notice` 的 title/value 非空白，常驻行内，不是弹窗、系统通知或 toast。notice 使用 panel 的 surface/radius/shadow/inset；variant=danger 使用危险标题色，其余为强调色。

目录的“应用级交互”区提供概览/高级设置两页，折叠区内含必填输入，可以直接观察显示与校验边界。

## 资源、多行与应用交互

已新增 image、svg、text_area、radio_group、menu、toast、modal，详见 [完整交互契约](experience.md)。使用 `Runtime` 与 `render_experience`；菜单动作、模态焦点Task、Escape路由和资源显式注册均须按契约接入。统一目录覆盖全部25种组件。

## 当前边界

- 已支持单行输入、复选框、下拉框、开关、整数滑块和 Text/Bool/Number 绑定；新增多行编辑、图片/SVG、单选组、命令菜单、关闭通知和模态交互；尚不支持浮点数值、通用条件节点、循环、异步校验、复杂验证规则、动画、网格或自动响应式布局。
- 文档结构可序列化；公共 Rust 字段可直接构造，但这样不会自动执行 parse 的校验。
- 未对不可信超大文档设置资源配额；不要直接把远端输入视为安全内容。
- 首版样式变量不是完整设计系统；视觉与性能不能仅凭构建成功判断。

## 验收命令

`cargo test --all-targets` 验证库、应用目标和示例测试；`cargo test --doc` 编译并执行库文档代码；`cargo clippy --all-targets -- -D warnings` 检查所有目标。涉及外观还必须实际启动窗口检查。

## 按 ID 查询和原子编辑

- `document.find_node(id)`：精确且区分大小写地查询声明树，包含隐藏分支，返回只读节点引用；找不到返回 None。它是线性树查找，不表示节点可见，也不提供屏幕坐标。
- `document.replace_node(id, replacement, allowed_actions, &bindings)`：替换目标子树，replacement.id 必须与目标 id 相同，不能用该接口重命名目标或隐式新建目标。根节点也可替换。
- 宿主每次传入完整允许动作集合；不仅新节点，未修改的隐藏分支也必须通过动作与绑定校验。接口不会注册新动作、执行动作或创建缺失绑定。
- 候选文档经过完整结构、唯一 ID、动作及当前绑定校验才替换；失败保留原文档和状态。required 是面向用户的表单规则，不阻止结构编辑。
- 推荐先克隆 find_node 返回的单节点，再局部修改其 kind/style，保留不相关属性。完整命令行例子见 `examples/edit_node.rs`；运行 `cargo run --example edit_node`，输出更新中文标题后的 JSON，不启动 GUI、不写用户文件。
- 编辑实现克隆整个候选 Document 并序列化后重用严格解析，不克隆 Bindings。它是低频开发编辑 API，不是输入更新、逐帧更新或增量布局优化；输入继续使用 Bindings::apply。
- 不会修改 ReloadFile 的磁盘内容或它内部持有的文档。需要编辑时可克隆 `reload.document()`，通过编辑 API 验证后由宿主明确决定是否保存；磁盘写入、并发文件变更协调和后续 poll 不由 replace_node 隐式完成。

## 热重载中的内存编辑预览

`ReloadFile::replace_node(id, replacement, actions, &bindings)` 复用 Document 原子编辑，改变当前内存文档但不改磁盘和已接受文件内容缓存。文件未变化的 poll 校验并保留预览；文件发生变化且合法时，以新文件替换预览。`reset_preview(actions, &bindings)` 明确重新读取磁盘并放弃预览，读取或校验失败保留当前文档。两者均不修改绑定，也不自动保存。统一中文面板“节点检查”侧栏可直接体验。

## 机器可读组件契约与结构诊断

调用 `luma_native::component_contract()` 获取缓存的 JSON Schema Draft 2020-12 结构契约。`$defs/Node/oneOf` 覆盖全部25种节点；每种对象合并公共 id/type/style 和变体字段，并设置 additionalProperties=false，避免 flatten 导致公共字段被错误拒绝。required、字段类型与 serde 默认标记来自实际声明；Style 的每个 default 来自运行时序列化 `Style::default()`。枚举/整数范围自动生成，x-semantic-rules 补充跨字段及宿主校验限制。

构建时利用依赖树已有 syn 解析 Rust 声明，不在 view 或输入时生成；新类型、不支持的 serde 标记应使构建失败而非默默导出错误。当前生成器面向本仓库声明子集，不是任意 Rust 类型的通用派生器。契约通过测试与实际解析器对照，但**Document::parse 是最终权威**：唯一 ID、非空白、slider 对齐、modal 焦点引用、绑定类型、动作权限和资源必须继续实际校验。不得把 schema 通过视为宿主能力已授权。

`Document::parse_detailed(source)` 返回结构化 ParseDiagnostic：phase 为 syntax/structure/semantic，pointer 是规范化 JSON Pointer，node_id 是最近节点 ID。未知字段、类型错误、缺字段、枚举与数值边界可定位字段。语义错误目前定位文档根（空 pointer），保留原 parser 消息；不是源码行号，也不保证跨字段错误都有精确节点 ID。旧 parse 签名和行为不变。详细入口会额外遍历结构，不作为逐帧路径。

统一中文面板点击“组件契约”查看；与节点检查互斥显示，不读取业务状态，不暴露输入值，首次打开才序列化一次。

## 机器可读节点检查

调用 `document.inspect_nodes(&bindings)?` 返回可序列化的 `Vec<NodeInfo>`，按前序包含所有隐藏分支。字段为 id、kind、pointer、parent_id、visible、disabled、binding、action。pointer 是规范化文档中的 JSON Pointer（如 `/root/children/0`），不是源文件行号。visible 仅表示标签页/折叠区声明逻辑是否可见，不表示当前屏幕内、未裁剪或实际像素可见；disabled 仅表示节点本身，不递归传播。

检查前完整验证绑定，无效状态返回错误，不猜测可见性。不导出文案、输入值、占位文字或错误内容；ID、动作名和绑定名仍会导出，宿主应避免在这些标识中放秘密。接口按需遍历并分配元数据，不接入绘制或输入热路径。尚无实际布局坐标、源码映射或自动点击能力。

运行 `cargo run --example inspect_nodes` 输出静态展示文档的节点 JSON，不启动窗口、不写文件。

## 大数据列表与表格

使用独立公共 `DataView` Rust API，单列列表、多列表格共享虚拟化实现。宿主一次性传入数据，view仅借用并构造可见范围；不要向JSON写入万行children，也不要臆造table/virtual_list节点。稳定数据使用 `DataRow { id, cells }` 与 `with_ids/replace_with_ids`；`set_query` 在数据变化时计算索引，切勿在 view 内排序。原生键盘导航必须用 `apply_task` 并执行返回 Task；`scroll_to_id` 同样返回 Task。横向表头与行共享视口，查询变化拒绝旧版本事件。见 `docs/data-view.md` 的完整接入、DataEvent revision、固定行高/列宽限制。统一面板底部可查看一万行演示，不需要新窗口。
