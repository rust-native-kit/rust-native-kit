<!-- english: 3cb9396f8adc -->
# 权限与应用设置

plist、entitlements 文件和 Android manifest 需要的所有内容，都写在 `Cargo.toml` 中。

## 常用权限

一行就能覆盖所有平台。其中的文字是 Apple 平台在询问时显示的理由。

%%code 1%%

| 名称 | Apple | Android |
| --- | --- | --- |
| `camera` | 相机 | `CAMERA` |
| `microphone` | 麦克风 | `RECORD_AUDIO` |
| `speech` | 语音识别 | `RECORD_AUDIO` |
| `photos` | 照片图库 | `READ_MEDIA_IMAGES`、`READ_MEDIA_VIDEO` |
| `photos_add` | 添加到照片图库 | `WRITE_EXTERNAL_STORAGE`，直到 API 28 |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | 使用应用期间 | `ACCESS_FINE_LOCATION`、`ACCESS_COARSE_LOCATION` |
| `location_always` | 始终 | 另加 `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | 通讯录 | `READ_CONTACTS` |
| `calendar` | 日历 | `READ_CALENDAR`、`WRITE_CALENDAR` |
| `reminders` | 提醒事项 | |
| `motion` | 运动与健身 | `ACTIVITY_RECOGNITION` |
| `bluetooth` | 蓝牙 | `BLUETOOTH_SCAN`、`BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | 本地网络 | `NEARBY_WIFI_DEVICES` |
| `tracking` | 跟踪 | `AD_ID` |
| `biometrics` | 面容 ID | `USE_BIOMETRIC` |
| `notifications` | 运行时询问 | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | 运行时询问 | `POST_NOTIFICATIONS`、`RECEIVE_BOOT_COMPLETED` |
| `push` | 运行时询问，并添加推送能力 | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

只有写了 `camera`、`location` 或 `biometrics`，Apple 应用中才会包含 `device::take_photo`、`device::locate` 和 `device::authenticate` 背后的代码。查询 `microphone` 和 `photos` 也是如此。

没有 `internet` 的应用，Android 会拒绝它访问网络。因此，`rnkit init` 和 `rnkit target add android` 会写入 `internet = true`。如果应用从不联网，请删掉这一行。

## 其他条目

表中没有的条目，使用平台自己的名称即可。工具包不需要认识它，会原样传递，所以 Apple 或 Google 以后新增的条目也能马上使用。

%%code 2%%

- 列表、表、数字或布尔值，会变成 plist 中对应的类型。
- `manifest_xml` 和 `application_xml` 接收用于 service、receiver、provider 和 queries 的 XML。
- `rnkit dev ios` 和 `rnkit run ios` 用描述文件允许的 entitlement 签名，并指出哪些不被允许。
- `ios.settings` 适用于通过 `rnkit` 进行的构建。如果在 Xcode 中归档，也要在那里设置版本。
- [版本](../start/settings.md#identifier-and-version)和[网页链接](../start/settings.md#web-links)有各自的设置。
- `hosts` 下的文件仍然有效。`Cargo.toml` 中的属性优先于宿主 manifest 中的同名属性。
