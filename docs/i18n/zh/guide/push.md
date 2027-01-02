<!-- english: 6a80d11d9462 -->
# 推送通知

你的服务器通过各平台的服务发送消息，用户点按后打开应用中的某个界面。`rnkit-push` 包负责取得服务器需要的令牌，在应用运行时报告消息，并把所点消息中的链接像其他链接一样交给应用。

| 平台 | 服务 | 令牌的内容 |
| --- | --- | --- |
| iOS、macOS | Apple Push Notification service | 设备令牌，以及它是否属于沙盒环境 |
| Android | Firebase Cloud Messaging | Firebase 安装 ID |
| Windows | Windows Push Notification Services | 通道地址。只适用于带有 Partner Center 标识的 MSIX |
| Web | Web Push | 浏览器的订阅 |

如果通知由设备自己安排，不需要这个包，见 [`device::Notice`](./device.md)。

## 设置

%%code 1%%

- **iOS**：`push = true` 会添加推送能力。请在 Apple 开发者网站为标识符开启 Push Notifications，并创建一个 APNs 密钥，供服务器签名使用。用于 App Store、ad hoc 或企业分发的 `rnkit build ios --signed` 使用生产环境，其他构建都使用沙盒环境。要自己选择，在 `[package.metadata.rnkit.ios.entitlements]` 下设置 `"aps-environment"`。
- **macOS**：如果应用声明了推送却没有描述文件，macOS 不会启动它，所以开发构建会返回 Apple 的错误。使用 `rnkit build macos --signed` 时，请创建一个带推送通知的 Developer ID 描述文件，并在 `[package.metadata.rnkit.macos]` 下设置 `profile = "Notes.provisionprofile"`。
- **Android**：在 Firebase 控制台中用你的标识符添加应用，并下载 `google-services.json`。构建会读取与应用标识符对应的条目，所以你在那里添加的每个[环境](../start/settings.md)都可以共用一个文件。设备需要有 Google Play 服务。
- **Windows**：在 Partner Center 中预留应用，并在 `[package.metadata.rnkit.windows]` 下设置 `identity`、`publisher` 和 `publisher_name`。如果应用不是从带有该标识的 MSIX 安装的，会返回 `PushError::Unsupported`。Microsoft 的文档把这个通道用于 UWP 应用，并建议桌面应用使用 Windows App SDK 的通知管理器。但后者不能在所有自包含应用中工作，而工具包构建的正是自包含应用。
- **Web**：用你的 Web Push 库创建一对 VAPID 密钥，把公钥放进 `PUSH_WEB_KEY`，私钥留在服务器上。推送需要 `https` 或 `localhost`。在 iPhone 上，用户必须先把应用添加到主屏幕。

## 取得令牌

%%code 2%%

`register` 会请求权限，所以第一次请在按钮中调用。之后每次启动都要调用，并把令牌重新发送给服务器，因为服务可能会更换它。`Token` 会序列化为带有服务名称的 JSON：

%%code 3%%

`unregister` 停止向这台设备发送消息，例如退出登录之后。`show_while_open(false)` 在应用打开时不显示消息，只进行报告，例如用户正在看这段对话时就很合适。浏览器则总是会显示消息。

## 发送消息

把界面的地址放进 `link`。点按后，应用会通过其他链接也使用的 [`on_open_url` 和路由](./navigation.md)打开那个界面。请使用应用的某个 `schemes` 或 `domains`。

**APNs**：发送到 `api.push.apple.com`；如果 `sandbox` 为 true，则发送到 `api.sandbox.push.apple.com`。topic 是应用的标识符。`link` 与 `aps` 并列。

%%code 4%%

**FCM**：使用 HTTP v1 API，把安装 ID 作为 `fid`。只发送 `data`，应用就会自己显示消息，使用自己的图标，无论应用是否打开，效果都一样。

%%code 5%%

如果带有 `notification` 部分，应用关闭时由 Firebase 显示消息，`data` 中的链接仍然有效。要使用应用的单色图标，把 `android.notification.icon` 设为 `rnkit_notification`。

**WNS**：带上请求头 `X-WNS-Type: wns/toast`，把 toast 发送到通道。链接由 Windows 自己打开，所以需要使用应用的某个 `schemes`。

%%code 6%%

**Web Push**：用你的库加密下面的 JSON。`link` 是同一网站的地址。`tag` 会替换之前具有相同 tag 的消息。

%%code 7%%

在 Apple 和 Android 上与 `link` 并列的其他文字，以及在 Web 上 `data` 下的其他文字，都会出现在 `message.data` 中。负责传递的服务可以读到标题和正文，所以不要写入需要保密的内容。

## 不包含的功能

- 静默唤醒已关闭应用的消息。应用关闭时，Android 不会为消息运行你的任何 Rust 代码。
- 通知中的图片、按钮和回复。
- 应用在后台时，由系统显示的消息不会产生 `Event::Message`。
