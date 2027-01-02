<!-- english: 3cb9396f8adc -->
# 権限とアプリの設定

plist、エンタイトルメントのファイル、Android のマニフェストに必要なものは、すべて `Cargo.toml` に書きます。

## よく使う権限

1 行で、すべてのプラットフォームに対応します。文字列は、Apple のプラットフォームで許可を求めるときに表示される理由です。

%%code 1%%

| 名前 | Apple | Android |
| --- | --- | --- |
| `camera` | カメラ | `CAMERA` |
| `microphone` | マイク | `RECORD_AUDIO` |
| `speech` | 音声認識 | `RECORD_AUDIO` |
| `photos` | 写真ライブラリ | `READ_MEDIA_IMAGES`、`READ_MEDIA_VIDEO` |
| `photos_add` | 写真ライブラリへの追加 | API 28 まで `WRITE_EXTERNAL_STORAGE` |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | アプリの使用中 | `ACCESS_FINE_LOCATION`、`ACCESS_COARSE_LOCATION` |
| `location_always` | 常に | `ACCESS_BACKGROUND_LOCATION` も追加 |
| `contacts` | 連絡先 | `READ_CONTACTS` |
| `calendar` | カレンダー | `READ_CALENDAR`、`WRITE_CALENDAR` |
| `reminders` | リマインダー | |
| `motion` | モーションとフィットネス | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`、`BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | ローカルネットワーク | `NEARBY_WIFI_DEVICES` |
| `tracking` | トラッキング | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | 実行時に確認 | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | 実行時に確認 | `POST_NOTIFICATIONS`、`RECEIVE_BOOT_COMPLETED` |
| `push` | 実行時に確認。機能の宣言も追加 | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

Apple のアプリに `device::take_photo`、`device::locate`、`device::authenticate` のコードが入るのは、`camera`、`location`、`biometrics` を書いたときだけです。`microphone` と `photos` の許可を求めるコードも同じです。

Android では、`internet` のないアプリはネットワークを使えません。そのため、`rnkit init` と `rnkit target add android` は `internet = true` を書き込みます。オンラインにならないアプリでは、この行を消してください。

## それ以外のもの

表にない項目は、プラットフォームでの名前をそのまま使います。キットは中身を知らなくてもそのまま渡すので、Apple や Google が後から追加した項目もすぐに使えます。

%%code 2%%

- リスト、テーブル、数値、真偽値は、plist の対応する型になります。
- `manifest_xml` と `application_xml` には、サービス、レシーバー、プロバイダー、クエリの XML を書けます。
- `rnkit dev ios` と `rnkit run ios` は、プロファイルが許すエンタイトルメントで署名し、許されないものの名前を示します。
- `ios.settings` は、`rnkit` を使ったビルドに適用されます。Xcode でアーカイブするなら、バージョンは Xcode でも設定してください。
- [バージョン](../start/settings.md#identifier-and-version)と [Web リンク](../start/settings.md#web-links)には、専用の設定があります。
- `hosts` の下のファイルも引き続き使えます。同じ属性がホストのマニフェストにもある場合は、`Cargo.toml` が優先されます。
