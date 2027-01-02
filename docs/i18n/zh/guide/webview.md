<!-- english: c25815b49d5c -->
# 应用中的网页

`rnkit-webview` 包使用各平台的 Web 视图，把网页或你自己的 HTML 显示为界面的一部分。

| 平台 | 视图 |
| --- | --- |
| iOS、macOS | `WKWebView` |
| Android | `android.webkit.WebView` |
| Windows | `WebView2` |
| Web | `<iframe>`，功能较少。见[在浏览器中](#in-a-browser) |

如果只是要打开一个网站，用 `device::open_link` 就够了，不需要额外的包。Google 登录不允许在 Web 视图中使用。

%%code 1%%

## 显示网页

%%code 2%%

网页没有自己的大小，所以要给视图设置一个。来源是一个函数：其中的状态改变时，视图会加载新的页面。`WebSource::html(html)` 显示应用提供的 HTML，`.base(url)` 设置其中相对链接的起点。

`page` 是一个很小的值，可以复制到各个处理函数里。它有 `back`、`forward`、`reload` 和 `stop`。视图不在屏幕上时，它们返回 `WebError::NotShown`。

## 跟踪网页

| `WebEvent` | 何时发生 |
| --- | --- |
| `Started { url }` | 网页开始加载 |
| `Finished { url, back, forward }` | 加载完成。两个标志表示能否后退和前进 |
| `Failed { url, message }` | 网页本身没有加载成功。缺少图片不会报告 |
| `Title(text)` | 标题改变了 |
| `Message { text, origin }` | 网页发来一条消息 |
| `Outside(url)` | 规则不允许在应用内打开的链接 |

## 决定哪些链接在应用内打开

- `Links::all()` 让所有网址都在应用内打开，这是默认设置。
- `Links::only(["example.com", "*.example.com"])` 只让这些主机在应用内打开。`*.` 包含子域名，但不包含主机本身。
- `.report_only()` 把其他链接作为 `WebEvent::Outside` 交给你，不会打开它们。

规则之外的链接，如果以 `http`、`https`、`mailto`、`tel` 或 `sms` 开头，会在浏览器中打开。其他地址只会报告，因为网页可以借助它们启动任意应用。要求打开新窗口的链接，会在同一个视图中打开。

## 与网页通信

`evaluate` 运行 JavaScript，并以 JSON 返回最后一个值：

%%code 3%%

网页用 `rnkit.postMessage("saved")` 发送文字，你会收到 `WebEvent::Message`。视图打开的任何网页都可以调用它，所以处理消息之前，请检查 `origin`。

脚本抛出异常时，在 iOS、macOS、Windows 上，以及在浏览器中显示自己的 HTML 时，会得到 `WebError::Script`。Android 返回 `null`。在 Android 上收发消息，需要支持 Web 消息监听器的 Android System WebView。在较旧的版本上，网页中没有 `rnkit` 对象。

## 在浏览器中

浏览器不允许一个网站访问另一个网站的内容。对于其他网站的地址，`back`、`forward`、`stop` 和 `evaluate` 返回 `WebError::Unsupported`，`Title`、`Failed` 和链接规则不起作用，`reload` 会回到最初的地址。这种网页用 `parent.postMessage("saved", "https://your-app.example")` 发送消息。网站也可能拒绝在框架中显示。

你自己的 HTML 在沙盒中运行，不能访问你的网站。在这种情况下，`evaluate`、标题、消息和链接规则都能使用。

## 界面关闭时

视图会停止网页并释放内存。在 Android 上，应用处于后台时网页也会暂停，其他系统会自行暂停网页。

Cookie 保存在应用自己的存储中，与浏览器分开。在 Windows 上，它们位于 `%LOCALAPPDATA%\rnkit`。Windows 11 自带 WebView2 运行时。较旧的 Windows 可能需要 [Microsoft 的安装程序](https://developer.microsoft.com/microsoft-edge/webview2/)。
