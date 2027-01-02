<!-- english: 2afb3a43e8b6 -->
# 原生包

在 Rust 包中附带 Swift、Kotlin、C# 或 JavaScript 源码。

如果需要 HTTP、共享查询、WebSocket、gRPC 或查看调试流量，请先看 [RNKit 网络包](../guide/networking.md)。在生成的 RNKit 应用中，启用这些客户端只需要一个 Cargo feature。

完全由工具包视图组成的组件用不到这一页，[编写自己的组件](../guide/parts.md)介绍了如何编写、测试和发布。普通的 Rust 依赖只需要 Cargo。带图片的包在 `[package.metadata.rnkit] images` 下列出图片，并用 `asset!("assets/...")` 引用，应用会自动打包，见[包内的图片](../guide/images.md#images-inside-a-package)。带有原生源文件的包，可以参考[五平台 observer](../../tools/rnkit-build/tests/fixtures/observer)。要在生成的应用中试用这个示例，把下面的内容加入应用的 manifest，并把相对路径改成你的 SDK 源码位置。

%%code 1%%

%%code 2%%

在浏览器中检查 `main#app` 的 `data-extension` 属性。停止服务器，不带 `--features observer` 再次运行，就会移除它。在 macOS 和 iOS 上，请在应用日志中查找 `RnkitObserver attached`。Android 使用日志标签 `RnkitObserver`。在 Windows 上，扩展会在窗口标题后加上“· Observer”。

`check` 为所选宿主运行 Cargo 类型检查。它把 [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) 与编译产物对应起来，再遍历普通依赖，被依赖的包排在前面。同一个依赖就算用了不同的别名，也只注册一次。输出的计划会说明每个包是通过哪条依赖路径引入的。`build`、`run`、`dev` 和 `test` 的宿主部分还会编译平台源码。所以光是检查通过，还不能确定原生入口的签名正确，也不能保证 SDK 在运行时可用。

**包作者**声明一个 `[package.metadata.rnkit.extension]`，或者一组这样的表。下面是某个包的 Android 部分，它只在应用启用相机 feature 时运行。

%%code 3%%

- 每个平台的表中写 `sources`，路径相对于包，`entry` 可选。Web 模块必须有入口，而且要在这个列表里。如果允许缺少某个平台，在扩展一级设置 `optional = true`，计划中会列出跳过的 ID。必需的目标平台不受支持、ID 重复、入口冲突、路径无效或依赖版本不一致时，会在原生链接之前失败。
- 如果 Android 扩展从 Rust 按名称调用 JVM 类，可以声明 `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]`。请尽量写准确的 JVM 名称。只有生成的绑定确实需要时，才用 `org.example.camera.**` 包含整个子包。扩展启用时，RNKit 会保留这些类及其成员。
- Android 包可以向 manifest 的 application 添加条目。`services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]` 声明一个只能由应用自己启动的服务，`meta_data` 表保存普通的值。`providers = [{ name = "org.example.Files", authority = "example.files" }]` 声明一个 content provider，其他应用只能通过你的应用给出的地址访问它。最终的 authority 是“应用的 authority.你的名称”，所以两个应用用了同一个包，也能装在同一台设备上。应用 Cargo.toml 中 `android.meta_data` 下的值优先于包中的值。
- `artifacts` 在 Android 上接受固定版本的 Maven 坐标，在 Windows 上接受 NuGet 包和版本。[Android 库绑定](../../platforms/android/rnkit-android-libraries/Cargo.toml)根据启用的 Cargo feature 选择 Maven 输入。Swift 包可以列出 Apple 的 `frameworks`。更复杂的构建需求，请在扩展源码或可编辑的宿主中提供原生 SDK 适配器。
- 应用在自己的 [Cargo.toml](../guide/permissions.md) 或宿主的 manifest 中写明权限。何时询问以及运行时如何处理权限，由应用决定。
- `rnkit dev` 会监视所选本地扩展的 manifest 和声明的原生源码，包括应用目录之外的文件。包的其他本地输入用 `--watch` 添加。构建报告位于 `target/rnkit/<target>/<profile>/extensions.json`，不在发布的网站中。构建生成的宿主文件只供这次构建使用，绝不会覆盖你可以编辑的项目文件。

| 目标平台 | 入口和清理的约定 |
| --- | --- |
| iOS、macOS | Swift 类型提供 main-actor 的静态方法 `install`，接收根 UIView 或 NSView，返回 main-actor 的清理闭包 |
| Android | Kotlin object 或静态 Java 方法 `install(Activity)`，为每个启动 activity 返回 `AutoCloseable` |
| Windows | 静态方法 `Install(Window)` 为该 WinUI 窗口返回 `IDisposable` |
| Web | 具名导出 `install(root)` 返回清理函数。保留在前进/后退缓存中的页面会保留注册 |

宿主直接调用这些入口，正常退出时按相反的顺序清理。如果进程突然终止，清理回调不一定会执行。扩展代码拥有与应用相同的权限，所以构建不熟悉的包之前，请先检查它的原生代码和依赖。
