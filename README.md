# Luma Native

面向 AI 编写界面的 Rust 原生 GUI 库，基于 iced 0.14，不使用 WebView。库与展示程序分离：下游应用引用 `luma_native`，无需复制 Studio 代码。

当前版本提供版本化界面文档、严格解析、语义文本样式、行列布局、卡片、标签、分割线、四种按钮变体与禁用状态、宿主动作注册与通用原生渲染器。支持固定宽高与行列交叉轴对齐。新增单行输入、复选框、下拉框、开关、整数滑块、类型化 Text/Bool/Number 绑定、动态文本与声明式 required 错误。尚不提供自动文件监听、动画系统或完整 CSS 能力。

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

这是所有现有组件的统一入口：行列布局、文本、按钮与禁用变体、三种层级面板、标签、分割线，以及输入框、复选框、下拉、开关、整数滑块、动态文本和错误提示均在同一个可滚动面板中。顶部主题/强调色/圆角/重载工具栏和底部事件状态固定显示。界面中文化，采用 Noto Sans CJK SC 字体族；本机字体查询已确认存在，尚未实际验收中文显示及输入法。

表单使用真实 `Bindings / UiEvent / render_bound`：输入同步预览，禁用控件镜像对应状态但不可修改，校验表单 检查必填规则并显示结果；不执行真实删除、保存或联网操作。修改 `ui/components.json` 后点击 重载界面，结构、动作和当前绑定全部校验成功才替换，失败保留原文档及输入状态。主题切换也不清空输入。

面板通过 style.surface/radius/shadow/inset 调整，不依赖示例 ID。以下独立示例仍保留，作为最小 API 接入参考，无需逐个启动才能看全组件。

滑块使用 `Value::Number(i32)`，严格检查上下限、正步长、相对下限对齐和共享绑定约束；禁用滑块显示只读轨道。所有 14 种现有组件均集中展示，独立示例仍保留。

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
