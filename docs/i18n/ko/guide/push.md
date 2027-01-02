<!-- english: 6a80d11d9462 -->
# 푸시 알림

서버가 플랫폼마다의 서비스로 메시지를 보내고, 사용자가 누르면 앱의 화면이 열립니다. `rnkit-push` 패키지는 서버에 필요한 토큰을 받고, 앱이 실행되는 동안 온 메시지를 알리고, 누른 메시지의 링크를 다른 링크와 똑같이 앱에 넘깁니다.

| 플랫폼 | 서비스 | 토큰에 든 것 |
| --- | --- | --- |
| iOS, macOS | Apple Push Notification service | 기기 토큰과 샌드박스인지 여부 |
| Android | Firebase Cloud Messaging | Firebase 설치 ID |
| Windows | Windows Push Notification Services | 채널 주소. Partner Center의 ID가 있는 MSIX에서만 |
| 웹 | Web Push | 브라우저의 구독 |

기기에서 직접 예약하는 알림에는 패키지가 필요 없습니다. [`device::Notice`](./device.md)를 보세요.

## 준비하기

%%code 1%%

- **iOS**: `push = true`가 푸시 capability를 추가합니다. Apple 개발자 포털에서 식별자의 Push Notifications를 켜고, 서버가 서명에 쓸 APNs 키를 만드세요. App Store, ad hoc, enterprise용 `rnkit build ios --signed`는 운영 서비스를 쓰고, 나머지 빌드는 모두 샌드박스를 씁니다. 직접 고르려면 `[package.metadata.rnkit.ios.entitlements]` 아래에 `"aps-environment"`를 적습니다.
- **macOS**: 푸시 권한을 선언하고도 프로필이 없는 앱은 macOS가 실행해 주지 않습니다. 그래서 개발 빌드에서는 Apple의 오류가 돌아옵니다. `rnkit build macos --signed`에는 푸시 알림이 있는 Developer ID 프로필을 만들고 `[package.metadata.rnkit.macos]` 아래에 `profile = "Notes.provisionprofile"`을 적으세요.
- **Android**: Firebase 콘솔에 앱의 식별자로 앱을 추가하고 `google-services.json`을 내려받습니다. 빌드는 앱의 식별자에 맞는 항목을 읽으므로, 거기에 추가해 둔 모든 [환경](../start/settings.md)에 파일 하나면 됩니다. 기기에는 Google Play 서비스가 있어야 합니다.
- **Windows**: Partner Center에서 앱을 예약하고 `[package.metadata.rnkit.windows]` 아래에 `identity`, `publisher`, `publisher_name`을 적습니다. 그 ID의 MSIX로 설치하지 않은 빌드는 `PushError::Unsupported`로 답합니다. Microsoft는 이 채널을 UWP 앱용으로 설명하고 데스크톱 앱에는 Windows App SDK의 알림 관리자를 권합니다. 하지만 그것은 키트가 만드는 것과 같은 독립 실행형 앱에서는 안 될 때가 있습니다.
- **웹**: Web Push 라이브러리로 VAPID 키 쌍을 만들고 공개 키를 `PUSH_WEB_KEY`에 넣습니다. 비공개 키는 서버에 둡니다. 푸시에는 `https`나 `localhost`가 필요합니다. iPhone에서는 사용자가 먼저 앱을 홈 화면에 추가해야 합니다.

## 토큰 받기

%%code 2%%

`register`는 알림 허가를 묻습니다. 그러니 처음에는 버튼에서 호출하세요. 그 뒤로는 앱을 켤 때마다 호출해 토큰을 서버에 다시 보냅니다. 서비스가 토큰을 바꿀 수 있기 때문입니다. `Token`은 서비스 이름이 든 JSON으로 직렬화됩니다.

%%code 3%%

`unregister`는 로그아웃했을 때처럼 이 기기로 오는 메시지를 멈춥니다. `show_while_open(false)`는 앱이 열려 있는 동안 메시지를 보여 주지 않고 앱에만 알립니다. 지금 보고 있는 대화의 메시지 같은 경우입니다. 브라우저는 언제나 보여 줍니다.

## 메시지 보내기

`link`에 화면의 주소를 넣습니다. 누르면 다른 링크와 똑같이 [`on_open_url`과 라우트](./navigation.md)를 거쳐 앱의 그 화면이 열립니다. 앱의 `schemes`나 `domains` 가운데 하나를 쓰세요.

**APNs**: `api.push.apple.com`으로 보내고, `sandbox`가 참이면 `api.sandbox.push.apple.com`으로 보냅니다. topic은 앱의 식별자입니다. `link`는 `aps` 옆에 둡니다.

%%code 4%%

**FCM**: HTTP v1 API를 쓰고 설치 ID를 `fid`로 넣습니다. `data`만 보내세요. 그러면 앱이 열려 있든 닫혀 있든 앱이 자기 아이콘으로 똑같이 메시지를 보여 줍니다.

%%code 5%%

`notification` 부분이 있으면 닫힌 앱의 메시지를 Firebase가 보여 줍니다. 링크는 그래도 `data`에서 읽습니다. 앱의 단색 아이콘을 쓰려면 `android.notification.icon`을 `rnkit_notification`으로 정하세요.

**WNS**: 헤더 `X-WNS-Type: wns/toast`와 함께 토스트를 채널로 보냅니다. 링크는 Windows가 직접 열기 때문에 앱의 `schemes` 가운데 하나여야 합니다.

%%code 6%%

**Web Push**: 이 JSON을 라이브러리로 암호화합니다. `link`는 같은 사이트의 주소입니다. `tag`가 같으면 앞의 메시지를 대신합니다.

%%code 7%%

Apple과 Android에서 `link` 옆에 둔 다른 문자열, 웹에서 `data` 아래에 둔 문자열은 `message.data`로 옵니다. 제목과 본문은 메시지를 전달하는 서비스가 읽을 수 있으니 비밀로 할 내용은 빼세요.

## 들어 있지 않은 것

- 아무것도 보여 주지 않고 닫힌 앱을 깨우는 메시지. Android는 앱이 닫혀 있는 동안 메시지가 와도 Rust 코드를 실행하지 않습니다.
- 알림 안의 이미지, 버튼, 답장.
- 앱이 백그라운드에 있을 때 시스템이 보여 준 메시지의 `Event::Message`.
