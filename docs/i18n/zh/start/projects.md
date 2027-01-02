<!-- english: 038210911216 -->
# 创建项目

本页介绍 `rnkit init` 会生成什么、各平台需要哪些构建工具，以及初始模板的内容。

如果用 `cargo install rnkit` 安装 CLI，新应用会使用同一版本的已发布 crate。如果在源码目录中用 `./scripts/install.sh` 构建 CLI，新应用就会通过本地路径引用这个目录，所以不要删掉它。你也可以用 `--registry` 或 `--kit-path PATH` 明确指定其中一种。想用本地打包的 crate 试验准确的 Cargo 版本，请看[发布演练](../release.md)。

%%code 1%%

在交互式终端中运行 `rnkit init my-app`，可以用方向键、空格键和回车选择平台。传入 `--targets` 会跳过选择，`--id com.example.reader` 则设置[商店使用的标识符](settings.md#identifier-and-version)。默认应用有 Home 和 Docs 两个标签页。要在当前目录创建，使用 `rnkit init . --name reader --targets web`。每个应用都带有 [AGENTS.md 和供 AI 助手使用的连接](ai.md)，不需要的话传入 `--no-ai`。init 在写入之前会检查冲突。如果 CLI 是在别处构建的，请使用 `--kit-path <checkout>`。SDK 和应用的相对位置要保持不变，否则需要更新 Cargo.toml 中的本地工作区依赖路径。

CLI、生成的 README 和 AI 助手指南会推荐一个运行平台：如果你选的第一个平台能在当前系统上运行，就推荐它；否则先找本机桌面平台，再找当前系统支持的其他已选平台。`rnkit doctor <platform>` 用来检查工具。

先从需要的平台开始。以后可以在应用目录中运行 `rnkit target add ios,android`。这条命令会保留已有的宿主工程、源文件和自定义的 profile 设置。如果新文件会与已有文件冲突，它会停下来，不添加任何宿主工程。添加之后，要先解析新的依赖，才能使用 `--locked`：用相应的工具链运行 `rnkit check --target ios`，或者运行 `cargo generate-lockfile`。最后检查一遍锁文件的变化。

新应用有自己的 Cargo 工作区。每个[原生入口](../../tools/rnkit-build/templates/hosts)都链接同一个应用 crate。可以从 [Home 界面](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs)开始改。生成的[应用入口](../../tools/rnkit-build/templates/app/src/app.rs)负责连接标签页和它们的路由。

在任意目录运行 `rnkit doctor`，都能看到各平台需要什么。在应用内运行时，它还会检查该项目的设置和宿主文件。它会到 Android Studio、Homebrew 和 Gradle wrapper 的安装位置查找 Android SDK、JDK 和 Gradle，所以 `ANDROID_HOME` 和 `JAVA_HOME` 可以不设。安装脚本会在需要时把 Cargo 的可执行文件目录加入用户 PATH。如果 Cargo 已经在 PATH 中，也可以使用 `cargo install --locked --path tools/rnkit`。

| 平台 | 开发 | 构建发布版 |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

加上 `--debug`，构建出的是未优化的版本。构建命令只生成产物，不会安装应用。旧写法 `rnkit build --target PLATFORM` 仍然默认生成调试版，iOS 也仍以模拟器为目标。

只有一个平台时，`rnkit build` 会自动选择它。有多个平台时，使用 `--target` 或在终端里选择。在应用目录之外，使用 `--manifest-path <app>/Cargo.toml`。使用 `--locked` 之前，先运行一次 `cargo generate-lockfile` 或 `cargo test`，并提交 Cargo.lock。这个选项只检查 Cargo 的锁文件，原生工具会自行解析它们的依赖。`rnkit build ios` 这种位置参数写法生成发布版，调试时请加 `--debug`。旧的 `--target` 写法保留调试版默认值。构建结束后会打印产物在 `target/rnkit` 下的路径，安装和启动由你自己完成。

| 目标 | 初始模板使用的构建工具 | 产物 |
| --- | --- | --- |
| macos | 装有 Xcode 和本机 Rust 工具链的 Mac | 带本地 ad hoc 签名的 AppKit .app |
| ios | 装有 Xcode 和 `aarch64-apple-ios` 的 Mac | 未签名的真机 .app。构建模拟器版时，使用 `--simulator` 和 `aarch64-apple-ios-sim` |
| android | `aarch64-linux-android`、JDK 17、SDK 36、NDK 27.1.12297006、Gradle 9.4.1 | 默认是适用于 API 28 及以上的 ARM64 APK。[也可以选择其他 ABI](../release.md#android-cpu-targets)。要生成 AAB，使用 `--release --android-bundle`。发布产物默认未签名 |
| windows | Windows x64，装有 MSVC、Windows SDK、.NET 8 Desktop 和 `x86_64-pc-windows-msvc` | WinUI App.exe 及其附带文件。`--release --windows-msix` 生成[未签名的 MSIX](../release.md#windows-packages)，`--release --windows-portable` 生成包含运行时的 ZIP |
| web | `wasm32-unknown-unknown` 和 wasm-pack | 一个站点目录。把命令打印出的目录用 HTTP 服务器提供即可 |

在 Android 上请设置 `ANDROID_HOME`，`ANDROID_NDK_HOME` 可选。构建会使用 `GRADLE` 指定的可执行文件、宿主工程中添加的 wrapper，或 PATH 中的 Gradle。初始模板在 manifest 中声明 MainActivity，并在 Rust 中用 `components!` 注册它。在 iOS 上，请修改 App.swift 中的 Swift delegate。在 macOS 上，Rust 入口通过 `macos::run_with_window` 调用 AppKit。

CLI 构建的是 `init` 创建的工作区结构。已有的原生项目，包括下文的计数器，仍使用它们各自的宿主命令。

## 新应用里有什么

新应用有 Home 和 Docs 两个标签页，以及一个从 Home 打开的详情界面。它会跟随浅色和深色模式。

| 文件 | 内容 |
| --- | --- |
| `src/app.rs` | 组成应用的根界面 |
| `src/screens/home/mod.rs` | Home 的 `#[screen]` 入口 |
| `src/screens/details/mod.rs` | 详情界面和它的返回操作 |
| `src/screens/docs/mod.rs` | Docs 标签页 |
| `src/screens/docs/link.rs` | 文档链接的 `#[component]` |
| `src/router/tabs.rs` | 标签页及其标题和图标 |
| `src/router/routes.rs` | 地址，例如 `/home/details` |
| `src/components/` | 各界面共用的内容 |
| `src/theme.rs` | 浅色和深色模式的颜色 |
| `tests/ui.rs` | 操作运行中应用的 `open_details` 测试 |

### 添加功能

每个界面放在 `src/screens/<name>/mod.rs` 中。只在这个界面使用的组件放在同级文件里，例如 `screens/docs/mod.rs` 声明了 `mod link;`，以便使用 `screens/docs/link.rs` 中的链接。多个界面共用的控件放进 `src/components/`。

共享的 `page` 给每个界面加上 20 个单位的水平内边距。它的内容使用 `.fill_width().max_width(480)`。原生父视图会在第一帧和大小改变时测量它，热重载期间也是如此。

当功能需要共享状态或原生操作时，再添加下面的模块，并在 `src/lib.rs` 中用 `mod models;` 和 `mod api;` 声明。

| 需要时添加 | 示例 |
| --- | --- |
| `src/models/inbox.rs`，由 `src/models/mod.rs` 导出 | 定义 `#[model] struct Inbox`，并在 `impl Inbox` 中写一个 `mark_read` 方法。按钮可以调用 `model::<Inbox>().mark_read(id)`。 |
| `src/api.rs` | 把 `#[api]` 函数放在这里。共享的原生客户端使用 `Service`，监听它的变化使用 `Callback::forward`。 |

参见[模型方法与有序保存](../guide/state.md#model-methods-and-ordered-saves)和[原生服务](../guide/api-functions.md#open-a-native-service)。这些文件位置只是约定。已有项目的模块组织方式不同也没关系，这些宏照样能用。

应用自带供 [AI 助手](ai.md)使用的 `AGENTS.md`。更改目标平台后，运行 `rnkit ai` 来刷新其中的命令。
