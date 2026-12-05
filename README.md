# Luma Native

面向 AI 编写界面的 Rust 原生 GUI 库，基于 iced 0.14，不使用 WebView。库与展示程序分离：下游应用引用 `luma_native`，无需复制 Studio 代码。

当前版本提供版本化界面文档、严格解析、语义文本样式、行列布局、卡片、标签、分割线、四种按钮变体与禁用状态、宿主动作注册与通用原生渲染器。支持固定宽高、可选最小/最大尺寸、FillPortion 比例、行列交叉轴对齐及显式 Row 换行。新增单行输入、复选框、下拉框、开关、整数滑块、类型化 Text/Bool/Number 绑定、动态文本与声明式 required 错误。新增标签页、折叠区、提示气泡及行内通知；提供公共安全重载 API，目录每秒轮询自动刷新。尚不提供底层文件 watch、动画系统或完整 CSS 能力。

## 视觉资源与完整交互

统一中文面板现包含 **25 种组件**，新增SVG/PNG图片与明确失败状态、真实多行编辑与有界撤销/重做、单选组、命令菜单、可关闭行内通知、带遮罩与焦点协议的模态窗口。

公开接口为 `Assets`、`Runtime`、`ExperienceEvent`、`render_experience`。资源仅显式注册时加载，渲染复用句柄；新增依赖使用 iced 已采用的 image/usvg，图片解码只启用PNG/JPEG，避免默认引入AV1等无关编码器。多行编辑历史有上限，不宣称大型文本零拷贝。详细约束和完整宿主接线见 [docs/experience.md](docs/experience.md)。

弹窗为独占模态界面：打开时背景控件卸载以阻止穿透，关闭恢复绑定；不是保留背景实时画面的透明浮层。焦点/IME和新视觉效果尚待真实窗口验收，已有事件/布局测试不等于实屏通过。

## 接入

在消费项目的 Cargo.toml 中添加本地依赖（将路径替换为本仓库位置）：

```toml
[dependencies]
luma-native = { path = "../luma-native" }
```

库重新导出 `iced`，可使用 `luma_native::iced`，避免消费项目引入不兼容版本。

完整的独立应用见 [`examples/counter.rs`](examples/counter.rs)。它只使用公开 API，拥有自己的动作命名空间和业务状态。

```bash
cargo run --example counter
```

已有 Studio 是库的消费者，支持手动重载 `ui/showcase.json`。编辑 JSON 后点击 Reload UI；解析或动作校验失败时保留上一份有效界面。

```bash
cargo run --bin luma-native
```

仅检查结构，不启动窗口：

```bash
cargo run --bin luma-native -- --inspect
```

## 组件样式目录

```bash
cargo run --example components
```

这是所有现有组件的统一入口：行列布局、文本、按钮与禁用变体、三种层级面板、标签、分割线，以及输入框、复选框、下拉、开关、整数滑块、动态文本和错误提示均在同一个可滚动面板中。顶部主题/强调色/圆角/重载工具栏和底部事件状态固定显示。界面中文化，采用 Noto Sans CJK SC 字体族；本机字体查询已确认存在，旧版已确认主体中文、输入预览及表单提交，FCITX 5 组合输入和新增组件仍待验收。

表单使用真实 `Bindings / UiEvent / render_bound`：输入同步预览，禁用控件镜像对应状态但不可修改，校验表单 检查必填规则并显示结果；不执行真实删除、保存或联网操作。修改 `ui/components.json` 后每秒自动检查，也可点击 重载界面，结构、动作和当前绑定全部校验成功才替换，失败保留原文档及输入状态。主题切换也不清空输入。

“布局 / 比例与边界”区提供 1:2 伸缩分栏、有界内容区，以及自然宽度按钮/固定宽度卡片换行对照；现有 18 种组件与绑定状态保持不变。按钮与标签横排显式启用 `style.wrap=true`，可缩放窗口观察。尺寸包含外层 padding，父布局限制优先；原生换行按子项尺寸排列，不是 CSS 比例重分配或响应式断点。

面板通过 style.surface/radius/shadow/inset 调整，不依赖示例 ID。以下独立示例仍保留，作为最小 API 接入参考，无需逐个启动才能看全组件。

滑块使用 `Value::Number(i32)`，严格检查上下限、正步长、相对下限对齐和共享绑定约束；禁用滑块显示只读轨道。所有 18 种现有组件均集中展示，含概览/高级设置标签页、含必填项的折叠区、原生悬停提示及行内通知，独立示例仍保留。

## 安全热重载

`ReloadFile` 是文档唯一来源，公开 `open / poll / document / path`。候选内容先校验结构、动作与全部绑定，成功才替换；失败保留原界面和状态，文件修复后可恢复。初始加载失败明确报错。

目录通过 iced smol 每秒调用 poll，对小 JSON 做同步内容比较；不是操作系统文件监听。相同错误不重复刷日志，底部持续提示，恢复后明确反馈。大文件/慢存储需由宿主安排异步读取。

## 表单与状态绑定

```bash
cargo run --example form
```

独立表单消费者使用 `ui/form.json` 与公共 `Bindings / UiEvent / render_bound` API。输入和复选状态由宿主持有，动态文本同步更新，required 规则显示错误并在提交时检查。保存仅更新内存状态，不写文件。支持情况与边界见 AI 开发契约。

## 布局与选择控件

```bash
cargo run --example preferences
```

`ui/preferences.json` 展示固定标签宽度、行垂直居中、列右对齐、Text 下拉与 Bool 开关。非空选择必须属于选项；共享绑定修改也执行全局约束校验，非法事件不改变状态。示例保存只更新内存。固定尺寸、交叉轴对齐不等于完整 CSS/响应式布局。

## AI 开发入口

先阅读 [`docs/ai-guide.md`](docs/ai-guide.md)，按其中字段契约生成界面，不凭空添加 Web/CSS 属性。公开 Rust API 可通过 `cargo doc --no-deps` 生成。

## 工程检查

```bash
cargo fmt --check
cargo test --all-targets
cargo test --doc
cargo clippy --all-targets -- -D warnings
cargo build --all-targets
```

当前没有发布到 crates.io。原生窗口的视觉、输入法与性能对照验收尚未完成，测试通过不代表这些能力已验收。

## 绑定更新性能基准

```bash
cargo run --release --example binding_bench
```

对比旧整状态 clone 与新单值更新：每组 1000 次更新、5 组取中位数，两条路径均保留更新前后完整校验。本机复测无关文本负载为 0 B / 1 MiB / 16 MiB 时，旧策略分别为 90 / 22,395 / 2,173,950 ns/次，新策略为 31 / 27 / 24 ns/次。

这是隔离无关 payload 拷贝成本的微基准，不是 GUI 性能倍数，也不是与 Web 的对照；结果随机器和负载变化。单值更新仍有完整文档遍历与校验开销。

## 按 ID 编辑界面

```bash
cargo run --example edit_node
```

此命令使用公开 `Document::find_node` / `replace_node` 更新中文标题并向标准输出打印 JSON，不启动 GUI、不写文件。查询包含隐藏分支；替换保持目标 ID，完整结构、宿主允许动作和当前绑定全部通过校验后才生效，失败不修改文档或状态。

`find_node` 是线性树查询；`replace_node` 克隆并序列化候选文档以执行严格验证，属于开发编辑路径，不用于每帧或每次输入。它不会修改 `ReloadFile` 的磁盘文件；文件持久化与重载仍由宿主明确处理。

## 虚拟列表与表格

统一中文面板底部已加入一万行列表与固定表头表格，支持横向/纵向滚动、稳定行 ID 选择、保留选择的数据更新、排序/筛选/空结果、点击后上下键导航与按 ID 定位。面板包含同一套交互控制，不另开示例。两者共用公共 `DataView`，数据由宿主持有，不进入每帧 JSON；仅构造可见行和 overscan。当前是固定行高、固定列宽的 Rust API，不是新增 JSON 节点。接口、限制和真实布局基准见 [docs/data-view.md](docs/data-view.md)。运行 `cargo run --release --example data_bench` 复测。

## AI 机器可读组件契约

统一中文面板顶部“组件契约”打开同一侧栏，查看全部25种节点的字段类型、required、默认值、枚举及数值边界。`component_contract()` 返回缓存的 JSON Schema（Draft 2020-12 结构子集）；结构由构建脚本直接读取 `src/schema.rs` 的 Rust/serde 声明生成，Style 默认值取真实 `Style::default()`，不再手抄一份字段表。新增不支持的类型/serde字段标记会使构建失败，需显式扩展生成器。

`Document::parse_detailed` 保留原 parse API，并提供 `ParseDiagnostic { pointer, node_id, message, phase }`：结构错误定位字段 JSON Pointer；跨字段/全局语义错误当前保留原错误消息，pointer 为文档根（空字符串），不伪造精确源码位置。该接口多一次结构遍历，适合开发工具，不放每帧路径。

契约不是业务校验器：全局 ID、跨字段尺寸、宿主绑定/权限/资源仍由 Document 与宿主检查；详情见 AI 指南。契约按进程生成一次，面板文本首次打开缓存，关闭/重开不重新序列化，渲染不读取源码。

## 机器可读节点检查

同一侧栏还提供文本节点编辑器：填写目标 ID（如 title 或 subtitle）和新文案，点击“应用文本修改”；只允许静态 text 节点，未知 ID 或其他组件会被拒绝。通过公开 `ReloadFile::replace_node` 预览，不写文件、不清空输入；“恢复磁盘版本”可撤销内存预览。编辑框输入期间不执行文档克隆与检查快照重建，点击应用时才进行完整校验。未变化的轮询保留预览；磁盘出现新的合法内容时覆盖预览。恢复操作重新校验磁盘，失败保留当前界面。

统一面板顶部点击“节点检查”，在同一窗口并排查看真实组件与节点 JSON；关闭后不生成检查快照。展开时操作控件或成功重载会刷新快照，未变化的定时轮询不重新生成。面板入口仍为 `cargo run --example components`，下面的命令行入口仅用于脚本接入。

`Document::inspect_nodes(&bindings)` 导出节点类型、ID、JSON Pointer、父节点、声明可见性、禁用状态及动作/绑定引用，不导出用户输入或文案。它是按需开发接口，不执行于每帧；不是实际布局坐标或自动操作接口。

```bash
cargo run --example inspect_nodes
```
