# Permissions and app settings

Everything that a plist, an entitlements file or an Android manifest needs goes into `Cargo.toml`.

## Common permissions

One line covers every platform. The text is the reason that Apple platforms show with the question.

```toml
[package.metadata.rnkit.permissions]
camera = "Take pictures for your diary."
location = "Remember where you were."
notifications = true
```

| Name | Apple | Android |
| --- | --- | --- |
| `camera` | camera | `CAMERA` |
| `microphone` | microphone | `RECORD_AUDIO` |
| `speech` | speech recognition | `RECORD_AUDIO` |
| `photos` | photo library | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | add to the photo library | `WRITE_EXTERNAL_STORAGE` through API 28 |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | while the app is in use | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | always | also `ACCESS_BACKGROUND_LOCATION` |
| `contacts` | contacts | `READ_CONTACTS` |
| `calendar` | calendars | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | reminders | |
| `motion` | motion and fitness | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | local network | `NEARBY_WIFI_DEVICES` |
| `tracking` | tracking | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | asked at run time | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | asked at run time | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | asked at run time, adds the capability | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

The code behind `device::take_photo`, `device::locate` and `device::authenticate` is in an Apple app only when `camera`, `location` or `biometrics` is named. The same holds for asking about `microphone` and `photos`.

Android refuses the network to an app without `internet`. `rnkit init` and `rnkit target add android` write `internet = true` for that reason. Take the line out of an app that never goes online.

## Anything else

Use the platform's own name for an entry that is not in the table. The kit passes it on without knowing it, so an entry that Apple or Google adds later works right away.

```toml
[package.metadata.rnkit.ios.plist]
UIBackgroundModes = ["audio", "voip"]

[package.metadata.rnkit.ios.entitlements]
aps-environment = "production"
"com.apple.security.application-groups" = ["group.com.example.notes"]

[package.metadata.rnkit.ios.settings]
MARKETING_VERSION = "1.2.0"
CURRENT_PROJECT_VERSION = "14"

[package.metadata.rnkit.macos.plist]
LSApplicationCategoryType = "public.app-category.lifestyle"

[package.metadata.rnkit.android]
permissions = [
    "android.permission.FOREGROUND_SERVICE",
    { name = "android.permission.BLUETOOTH", maxSdkVersion = 30 },
]
features = [{ name = "android.hardware.camera", required = false }]
application_xml = '<service android:name=".SyncService" android:exported="false"/>'

[package.metadata.rnkit.android.application]
usesCleartextTraffic = false

[package.metadata.rnkit.android.activity]
windowSoftInputMode = "adjustResize"

[package.metadata.rnkit.android.meta_data]
"com.google.android.geo.API_KEY" = "..."
```

- A list, table, number or boolean becomes the matching type in the plist.
- `manifest_xml` and `application_xml` take XML for services, receivers, providers and queries.
- `rnkit dev ios` and `rnkit run ios` sign with the entitlements that your profile allows and name the ones that it does not.
- `ios.settings` applies to builds through `rnkit`. Set the version in Xcode as well when you archive there.
- The [version](../start/settings.md#identifier-and-version) and [web links](../start/settings.md#web-links) have settings of their own.
- The files under `hosts` still work. An attribute in `Cargo.toml` wins over the same one in the host's manifest.
