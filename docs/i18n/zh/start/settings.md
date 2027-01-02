<!-- english: 73d4237673f4 -->
# 应用设置

名称、图标、URL scheme、图片、字体和窗口大小，都在应用的 Cargo.toml 中设置。

[计数器的 manifest](../../examples/counter/Cargo.toml) 包含各平台共用的显示设置。构建宿主时会自动调用 [rnkit](../../tools/rnkit)，[rnkit-build](../../tools/rnkit-build) 则在构建机器上读取应用的 manifest。这两个工具都不属于运行时依赖。

%%code 1%%

RNKit 在 iOS 构建中默认设置 [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone)，让应用在支持的 iPhone 上可以使用完整的 ProMotion 刷新率范围。实际刷新率由 iOS 决定。如果不需要，在 `[package.metadata.rnkit.ios]` 下设置 `high_refresh_rate = false`，再重新构建应用。

如果这台 Mac 上有多个团队的证书，请把 `team` 设为 Apple 开发团队的十位 ID。环境变量 `RNKIT_IOS_TEAM` 优先级更高。

使用 `rnkit run` 和 `rnkit dev` 时，会按设备的偏好顺序选择第一个兼容的 CPU 架构。单独构建时默认使用 ARM64。多 ABI 的 APK、App Bundle 和 16 KB 页检查见 [Android CPU 目标](../release.md#android-cpu-targets)。

新的 Android 宿主会为发布版 APK 和 App Bundle 启用 [R8 优化](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization)。设置 `shrink = false` 可以得到未优化的版本用于对比。不写这项设置时，以 Gradle 宿主的选择为准。调试构建不受影响。符号映射和 JNI 见[发布指南](../release.md)。

显示名称不能为空。URL scheme 可选，必须是互不相同的小写名称，不带 `://`。图标也可选，是相对于应用 Cargo.toml 的正方形 PNG，边长最多 4096 像素。iOS 的图标必须不透明，并且至少为 1024 × 1024。没有设置图标的应用会使用 [RNKit 图标](../../tools/rnkit-build/assets/icon.png)。如果宿主在自己的文件中指定了图标，则保留宿主的图标。

%%code 2%%

`config` 输出 JSON。`doctor` 检查元数据、图标、所选宿主目录、Android 启动器声明和 Web 模板，还会报告这台电脑上的构建工具、签名证书和已配对的手机。构建宿主时，会调用 `config --target <name> --out-dir <build-directory>`，把文件生成到专用的目录。不要把它指向源码目录。如果目录不为空，又没有 RNKit 的标记，CLI 会拒绝使用。

| 宿主 | 与构建的结合方式 |
| --- | --- |
| iOS 和 iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh) 在规划构建之前，把要求的设备系列传给 Xcode。项目的 Rust 构建阶段生成 plist 输入，并可以编译示例的图标目录。直接打开 Xcode 时，请让 Targeted Device Family 与 `supports_tablet` 保持一致，不一致会中止构建。 |
| Android | Gradle 把生成的名称、可选的启动器图标、屏幕方向和 URI 过滤器合并到宿主。scheme 和屏幕方向应用于唯一的 MAIN/LAUNCHER activity。宿主中有冲突的声明时，构建失败。 |
| macOS | 打包脚本把显示名称、图标和 scheme 与应用自己的包信息合并。主窗口的标题从包中读取。 |
| Windows | MSBuild 编译生成的标题和 scheme 列表，并包含可选的 ICO。这是未打包的宿主，在用户电脑上注册协议由安装程序负责。 |
| Web | 构建脚本在宿主模板的副本中，把标题、manifest 链接和可选图标插入到 `<!-- rnkit:head -->` 处。通过 HTTP 提供 `target/counter-web` 即可。原生 scheme 注册不适用于这个示例。 |

平台宿主的文件始终归你所有。构建时会用 `Cargo.toml` 中的设置覆盖相应内容，但从不写入这些文件。新项目可以根据收到的 URL [打开对应的标签页](../guide/navigation.md#opening-a-linked-screen)，标签页原来的状态会保留。计数器配置示例单独注册它的 scheme，与路由演示无关。其他宿主项目需要自行接入构建阶段。

## 标识符和版本

%%code 3%%

`id` 是应用在所有商店中的标识，第一次上传之后就不能更改。它的各段只能包含字母和数字，因为其他字符并不是在所有平台上都能使用。`ios.id`、`macos.id` 和 `android.id` 可以在单个平台上替换它。Windows 的[标识](release-app.md#windows)来自 Partner Center。

设置了 `build` 之后，包的版本和这个数字会写进每个平台的应用。两项都不设置时，仍以 `hosts` 中的值为准，已有的应用不受影响。

更改标识符会变成另一个应用：它与旧应用并存，也看不到旧应用的数据。

## 启动画面

%%code 4%%

`background` 也可以只写一种颜色。图片是正方形 PNG，`size` 是它的宽度，单位是点。在 iOS、Android 和浏览器中，启动画面会一直显示到第一个界面就绪。macOS 和 Windows 没有启动画面。

如果第一个界面需要加载数据，可以让启动画面继续停留：

%%code 5%%

每条执行路径最后都必须调用 `splash::hide()`。在浏览器中，`keep` 不起作用。

## Android 分层图标

Android 会把图标裁成手机所用的形状，并用用户选择的颜色着色。

%%code 6%%

`background` 是一种颜色或一张 PNG。每张图片的重要内容要放在中间三分之二的范围内。`monochrome` 只看透明度，它同时也是通知的小图标。

## 环境

可以把测试版装在正式版旁边，并让它使用自己的服务器。

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev` 的效果相同。用 `rust_native::app` 读取这些值：

%%code 9%%

`app::id()` 和 `app::environment()` 提供其余信息。拿到应用的人都能读出这些变量，所以不要在里面放机密。热重载时，这些值以已安装的应用为准。

## 推送服务

`[package.metadata.rnkit.android]` 下的 `google_services` 是 Firebase 提供的 `google-services.json` 的路径，`[package.metadata.rnkit.macos]` 下的 `profile` 是已签名 Mac 应用的描述文件。两者的说明见[推送消息](../guide/push.md)。

## 用网页链接打开应用

%%code 10%%

设置之后，`https://example.com/note/7` 这样的链接会打开应用，并由 `on_open_url` 接收。网站一方也要授权，为每个系统各提供一个文件。

`https://example.com/.well-known/apple-app-site-association`，以 JSON 提供，不能有重定向：

%%code 11%%

`https://example.com/.well-known/assetlinks.json`：

%%code 12%%

Play Console 会显示 Google 签名所用密钥的指纹。带有 `id_suffix` 的环境需要单独的条目。

在这个版本之前创建的 iOS 宿主，需要从[当前的 App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift) 中加入两个带 `NSUserActivity` 的函数，构建时会提示你。在 macOS 上，网页链接的 entitlement 需要 Developer ID 或 App Store 描述文件，请自行添加到 `macos.entitlements`。Windows 需要 MSIX 和[网站上的一个文件](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking)。

## 桌面窗口的初始大小

可选的 `[package.metadata.rnkit.window]` 表作用于生成的 macOS 和 Windows 应用的初始窗口。

%%code 13%%

宽和高必须是正数，最大 65,535，上下限包含端点。每个字段都可以省略。所有尺寸指的都是内容区域，单位是点或 DIP，不包括原生边框和标题栏。操作系统可能有自己的限制。用 `environment().size()` 可以得到实际尺寸。在 Windows 上，固定大小的窗口也不能由用户最大化。

新应用的初始设置是 `size = [960, 640]` 和 `min_size = [360, 480]`。没有设置大小时，AppKit 从 400 × 280 的内容区域开始，在显示之前测量一次根视图，需要时放大，但不超出屏幕的可见范围。之后的变化不会影响用户的窗口大小。WinUI 使用系统的默认大小，除非设置的大小或限制要求调整。限制值会按当前显示器换算。移动端和浏览器宿主会忽略这个表。

用 CLI 构建才能应用这些设置。`rnkit init` 只写入一次入口文件。要在旧应用中使用这项功能，请从 [macOS 入口](../../tools/rnkit-build/templates/hosts/macos/entry.rs)合并改动，Windows 则需要合并 [Rust 入口](../../tools/rnkit-build/templates/hosts/windows/entry.rs)和它的 [C# 宿主](../../tools/rnkit-build/templates/hosts/windows/Program.cs)。请保留你自己的启动和激活逻辑。自定义宿主仍可以使用以前的 `macos::run` 和 `windows::mount_window`。
