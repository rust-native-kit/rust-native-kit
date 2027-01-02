<!-- english: 3cb9396f8adc -->
# 권한과 앱 설정

plist, entitlements 파일, Android 매니페스트에 들어갈 것은 모두 `Cargo.toml`에 적습니다.

## 자주 쓰는 권한

한 줄이면 모든 플랫폼에 적용됩니다. 적은 글은 Apple 플랫폼에서 권한을 물을 때 이유로 나옵니다.

%%code 1%%

| 이름 | Apple | Android |
| --- | --- | --- |
| `camera` | 카메라 | `CAMERA` |
| `microphone` | 마이크 | `RECORD_AUDIO` |
| `speech` | 음성 인식 | `RECORD_AUDIO` |
| `photos` | 사진 보관함 | `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO` |
| `photos_add` | 사진 보관함에 추가 | API 28까지 `WRITE_EXTERNAL_STORAGE` |
| `music` | Apple Music | `READ_MEDIA_AUDIO` |
| `location` | 앱을 쓰는 동안 | `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION` |
| `location_always` | 항상 | `ACCESS_BACKGROUND_LOCATION`도 함께 |
| `contacts` | 연락처 | `READ_CONTACTS` |
| `calendar` | 캘린더 | `READ_CALENDAR`, `WRITE_CALENDAR` |
| `reminders` | 미리 알림 | |
| `motion` | 동작 및 피트니스 | `ACTIVITY_RECOGNITION` |
| `bluetooth` | Bluetooth | `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT` |
| `nfc` | NFC | `NFC` |
| `local_network` | 로컬 네트워크 | `NEARBY_WIFI_DEVICES` |
| `tracking` | 추적 | `AD_ID` |
| `biometrics` | Face ID | `USE_BIOMETRIC` |
| `notifications` | 실행 중에 물음 | `POST_NOTIFICATIONS` |
| `scheduled_notifications` | 실행 중에 물음 | `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED` |
| `push` | 실행 중에 묻고 capability를 추가함 | `POST_NOTIFICATIONS` |
| `connection` | | `ACCESS_NETWORK_STATE` |
| `internet` | | `INTERNET` |
| `vibration` | | `VIBRATE` |

`device::take_photo`, `device::locate`, `device::authenticate`의 코드는 `camera`, `location`, `biometrics`를 적었을 때만 Apple 앱에 들어갑니다. `microphone`과 `photos`의 허가를 묻는 코드도 마찬가지입니다.

Android에서는 `internet`이 없는 앱이 네트워크를 쓸 수 없습니다. 그래서 `rnkit init`과 `rnkit target add android`는 `internet = true`를 적어 둡니다. 네트워크를 전혀 쓰지 않는 앱이라면 그 줄을 지우세요.

## 그 밖의 것

표에 없는 항목은 플랫폼이 쓰는 이름 그대로 적습니다. 키트는 무엇인지 모르는 채로 그대로 넘기므로, Apple이나 Google이 나중에 추가한 항목도 바로 쓸 수 있습니다.

%%code 2%%

- 목록, 표, 숫자, 불리언은 plist에서 그에 맞는 타입이 됩니다.
- `manifest_xml`과 `application_xml`에는 서비스, 리시버, 프로바이더, 쿼리를 XML로 적습니다.
- `rnkit dev ios`와 `rnkit run ios`는 프로필이 허용하는 entitlement로 서명하고, 허용하지 않는 것은 이름을 알려 줍니다.
- `ios.settings`는 `rnkit`으로 빌드할 때 적용됩니다. Xcode에서 아카이브한다면 버전을 Xcode에서도 정하세요.
- [버전](../start/settings.md#identifier-and-version)과 [웹 링크](../start/settings.md#web-links)에는 전용 설정이 있습니다.
- `hosts` 아래의 파일도 그대로 쓸 수 있습니다. 호스트 매니페스트에 같은 속성이 있으면 `Cargo.toml`에 적은 값이 우선합니다.
