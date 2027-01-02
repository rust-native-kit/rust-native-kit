<!-- english: 0b9e1954b2e7 -->
# 设备功能

在共享代码中使用剪贴板、分享、存储等系统功能。

请在按钮或其他事件中调用它们。结果会返回给发起请求的界面；如果界面已经关闭，结果就会丢弃。

%%code 1%%

| 功能 | iOS | Android | macOS | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `clipboard`、`storage`、`open_link`、`toast`、`choose`、`pick_date`、`pick_time` | 是 | 是 | 是 | 是 | 是 |
| `share` | 是 | 是 | 是 | 否 | 取决于浏览器 |
| `platform`、`development`、`today` | 是 | 是 | 是 | 是 | 是 |
| `secrets` | 是 | 是 | 是 | 是 | 否 |
| `data_dir`、`SecretStore`（原生代码） | 是 | 是 | 是 | 是 | 否 |
| `pick_file`、`files().read` | 是 | 是 | 是 | 否 | 是 |
| `files().copy` | 是 | 是 | 是 | 否 | 否 |
| `take_photo` | 是 | 是 | 否 | 否 | 取决于浏览器 |
| `notify` | 是 | 是 | 是 | 否 | 取决于浏览器 |
| `Notice`，立即显示 | 是 | 是 | 是 | 否 | 取决于浏览器 |
| `Notice`，稍后显示 | 是 | 是 | 是 | 否 | 否 |
| `permission` | 是 | 是 | 是 | 否 | 取决于浏览器 |
| `open_settings` | 是 | 是 | 是 | 是 | 否 |
| `connection` | 是 | 是 | 是 | 是 | 仅能判断是否在线 |
| `keep_awake` | 是 | 是 | 是 | 是 | 取决于浏览器 |
| `locate` | 是 | 是 | 是 | 是 | 是 |
| `authenticate` | 是 | 是 | 是 | 是 | 否 |
| `Haptic` | 是 | 是 | 否 | 否 | 否 |
| `StatusBar` | 是 | 是 | 否 | 否 | 否 |

`Answer::Unsupported` 表示设备或平台没有这项功能，`Answer::Denied` 表示用户拒绝了。

## 选择任意大小的文件

`pick_file` 和 `files().read` 提供文件名和字节。文件大小没有限制，读取期间界面照常运行。这些字节会占用同样多的内存，所以视频和大文档请改为取得路径：

%%code 2%%

类型可以是扩展名或 MIME 类型。在平台支持的情况下，用户选不了其他类型的文件，但你仍应检查收到的内容。

副本放在临时文件夹中，归你的应用所有。要保留它，请移动到别处。工具包会删除超过一天的副本。

## 当前宿主

如果显示方式取决于宿主，请使用 `device::platform()`。例如，`device::platform().mobile()` 涵盖 iOS 和 Android。热重载 VM 中的界面得到的是实际的宿主。普通的浏览器构建返回 `device::Platform::Web`。这个枚举以后可能增加新的值。

`device::today()` 返回本地的日历日期。`date.weekday()` 在星期日为 0，星期六为 6。如果界面可能开着过夜，请在恢复时重新读取日期。`device::development()` 表示宿主是否启用了调试断言。访问控制必须在原生代码和服务器代码中执行。

## 原生存储

界面偏好设置可以使用 `device::storage`，它提供异步的保存、读取和删除。在支持的设备上，`device::secrets` 向界面提供小段机密数据。数据库密钥和其他只供宿主使用的凭据，请留在[原生服务](api-functions.md#open-a-native-service-once)中。下面的同步 API 可能需要等待磁盘访问或系统授权。

%%code 3%%

应用标识符要保持稳定，每个数据库使用单独的凭据名称。`data_dir` 创建一个子目录：在 Apple 平台上位于 Application Support，在 Android 上位于应用的不备份目录，在 Windows 上位于 Local AppData。`SecretStore` 在 Apple 平台上使用 Keychain，在 Android 上使用 Android Keystore 和应用私有的加密记录，在 Windows 上使用 Windows Credential Manager。浏览器应用需要自行决定存储方式。

- 项目不存在时，`get` 返回 `Ok(None)`。存储无法访问时，返回错误。`StorageError::NoAccess` 表示系统在当前会话中拒绝了访问。在 Windows 上，请检查进程是否运行在已登录用户的桌面会话中。
- `set` 替换已有的值。`remove` 在项目不存在时也会成功。
- `database_key` 只为新数据库生成一个 32 字节的随机密钥，以小写十六进制编码。如果已有数据却缺少密钥，返回 `StorageError::Missing`。请显示这个错误，并在重新打开数据库之前找回原来的密钥。
- 现有的 Android 应用如果使用兼容的加密偏好设置，可以选择[迁移旧密钥](../native/android.md#native-dependencies-and-storage)。
- `get_or_create_key` 用于首次创建密钥。初始化函数会让同一进程中的并发调用依次执行。多个独立的进程需要另行协调。

模拟器上使用 Keychain 需要 Xcode 签名。在 macOS 上，使用开发签名身份可以避免每次原生构建后重复询问访问权限。参见[开发签名](../native/apple.md#development-signing)。

## 设备上的通知

%%code 4%%

同名的第二条通知会替换第一条。点按通知会打开应用，链接则传给 [`on_open_url`](navigation.md#opening-a-linked-screen)。如果点按通知时应用尚未启动，在这个版本之前创建的 iOS 宿主需要从[当前的 App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift) 中加入 `rnkit_device_ready` 的调用，以及 `App.h` 中对应的一行。请在[权限](permissions.md)下写上 `notifications`；使用 `after` 时，则写 `scheduled_notifications`。为了省电，Android 上定时通知的送达时间可能与预定时间相差几分钟。手机重启后，通知仍然保留。

## 先查看权限，再询问

%%code 5%%

系统只会询问一次。用户拒绝之后，只能在系统设置中更改。

## 网络和屏幕

`device::connection()` 返回一个状态，跟随设备连接网络的方式：`Offline`、`Wifi`、`Cellular`、`Wired` 或 `Other`。系统给出结果之前，它是 `None`。Android 需要在权限下写 `connection = true`。有网络连接并不保证你的服务器会响应。

`device::keep_awake(true)` 让屏幕保持常亮，例如显示菜谱时。在 `on_dispose` 中用 `false` 再调用一次。

## 触觉反馈

在点按的处理函数中调用 `Haptic::Light.play()`，会在 iOS 上请求轻微的冲击反馈，在 Android 上请求 `KEYBOARD_TAP`。选中的值改变时，使用 `Haptic::Selection.play()`。每次交互只请求一次。设置了 `.haptics(true)` 的抽屉或标签栏已经会自己请求反馈。

%%code 6%%

用户能否感觉到，取决于硬件支持和设备的触觉设置。请在真实的手机上检查强度。

## 状态栏

手机顶部的系统状态栏显示时间、信号和电量，文字颜色跟随浅色或深色外观。如果状态栏后面的界面是其他颜色，可以自行选择文字颜色；全屏显示图片或视频时，也可以隐藏状态栏。

%%code 7%%

| 调用 | 状态栏 |
| --- | --- |
| `StatusBar::new().apply()` | 跟随外观 |
| `StatusBar::new().light().apply()` | 浅色文字，适合深色界面 |
| `StatusBar::new().dark().apply()` | 深色文字，适合浅色界面 |
| `StatusBar::new().hidden().apply()` | 隐藏 |

在所有界面上，状态栏都保持最后一次的设置。在 Android 上，从顶部边缘滑动会让隐藏的状态栏短暂出现。桌面和浏览器没有这种状态栏，会忽略调用。

## 自定义提示条

`device::toast` 以系统样式显示一行文字。`toaster()` 可以显示任意视图，并由你选择它从哪里出现。

%%code 8%%

## 权限

在 `Cargo.toml` 中写明应用使用的功能。[权限指南](permissions.md)列出了所有名称，并说明如何添加其他条目。

%%code 9%%

没有相应的行时，`take_photo`、`locate` 和 `authenticate` 在 Apple 平台上返回 `Answer::Unsupported`，应用中也不会包含它们的代码。
