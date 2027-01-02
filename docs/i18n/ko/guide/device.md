<!-- english: 0b9e1954b2e7 -->
# 기기 기능

클립보드, 공유, 저장소 같은 시스템 기능을 공통 코드에서 씁니다.

버튼이나 다른 이벤트에서 호출하세요. 답은 요청한 화면으로 오고, 그 화면이 이미 닫혔으면 버려집니다.

%%code 1%%

| 함수 | iOS | Android | macOS | Windows | 웹 |
| --- | --- | --- | --- | --- | --- |
| `clipboard`, `storage`, `open_link`, `toast`, `choose`, `pick_date`, `pick_time` | 예 | 예 | 예 | 예 | 예 |
| `share` | 예 | 예 | 예 | 아니요 | 브라우저에 있으면 |
| `platform`, `development`, `today` | 예 | 예 | 예 | 예 | 예 |
| `secrets` | 예 | 예 | 예 | 예 | 아니요 |
| `data_dir`, `SecretStore` (네이티브 코드) | 예 | 예 | 예 | 예 | 아니요 |
| `pick_file`, `files().read` | 예 | 예 | 예 | 아니요 | 예 |
| `files().copy` | 예 | 예 | 예 | 아니요 | 아니요 |
| `take_photo` | 예 | 예 | 아니요 | 아니요 | 브라우저에 있으면 |
| `notify` | 예 | 예 | 예 | 아니요 | 브라우저에 있으면 |
| `Notice` 바로 | 예 | 예 | 예 | 아니요 | 브라우저에 있으면 |
| `Notice` 나중에 | 예 | 예 | 예 | 아니요 | 아니요 |
| `permission` | 예 | 예 | 예 | 아니요 | 브라우저에 있으면 |
| `open_settings` | 예 | 예 | 예 | 예 | 아니요 |
| `connection` | 예 | 예 | 예 | 예 | 온라인 여부만 |
| `keep_awake` | 예 | 예 | 예 | 예 | 브라우저에 있으면 |
| `locate` | 예 | 예 | 예 | 예 | 예 |
| `authenticate` | 예 | 예 | 예 | 예 | 아니요 |
| `Haptic` | 예 | 예 | 아니요 | 아니요 | 아니요 |
| `StatusBar` | 예 | 예 | 아니요 | 아니요 | 아니요 |

`Answer::Unsupported`는 기기나 플랫폼에 그 기능이 없다는 뜻이고, `Answer::Denied`는 사용자가 거절했다는 뜻입니다.

## 크기에 상관없이 파일 고르기

`pick_file`과 `files().read`는 이름과 바이트를 줍니다. 크기 제한이 없고, 파일을 읽는 동안에도 화면은 멈추지 않습니다. 다만 바이트 크기만큼 메모리가 필요하니 영상이나 큰 문서는 경로로 받으세요.

%%code 2%%

종류는 확장자나 MIME 타입으로 적습니다. 플랫폼이 지원하는 곳에서만 다른 파일을 고르지 못하게 막으므로, 받은 것을 확인하세요.

복사본은 앱의 임시 파일 폴더에 놓입니다. 계속 쓰려면 옮기세요. 하루가 지난 복사본은 키트가 지웁니다.

## 실행 중인 호스트

플랫폼에 따라 화면을 다르게 하려면 `device::platform()`을 씁니다. 예를 들어 `device::platform().mobile()`은 iOS와 Android에서 참입니다. 핫 리로드 VM에서 실행 중인 화면도 실제 호스트를 알 수 있습니다. 보통의 브라우저 빌드에서는 `device::Platform::Web`이 나옵니다. 이 열거형은 non-exhaustive입니다.

`device::today()`는 현지 날짜를 반환합니다. `date.weekday()`는 일요일이 0, 토요일이 6입니다. 화면이 밤새 열려 있을 수 있다면 앱으로 돌아왔을 때 날짜를 다시 읽으세요. `device::development()`는 호스트의 디버그 단언이 켜져 있는지 알려 줍니다. 접근 권한은 네이티브 코드와 서버 코드에서 막으세요.

## 네이티브 저장소

UI 설정에는 `device::storage`를 씁니다. 저장, 불러오기, 지우기가 모두 비동기입니다. `device::secrets`는 지원하는 기기에서 작은 비밀 값을 화면에서 쓰게 해 줍니다. 데이터베이스 키처럼 호스트만 알아야 하는 인증 정보는 [네이티브 서비스](api-functions.md#open-a-native-service-once) 안에 두세요. 아래의 동기 API는 디스크나 OS의 승인을 기다릴 수 있습니다.

%%code 3%%

앱 식별자는 바뀌지 않는 것을 쓰고, 데이터베이스마다 인증 정보 이름을 다르게 하세요. `data_dir`은 Apple 플랫폼에서 Application Support, Android에서 앱의 백업하지 않는 폴더, Windows에서 Local AppData 아래에 하위 폴더를 만듭니다. `SecretStore`는 Apple 플랫폼에서 Keychain을, Android에서 Android Keystore와 앱 전용 암호화 레코드를, Windows에서 Credential Manager를 씁니다. 브라우저 앱은 브라우저에 맞는 저장 방법을 직접 마련해야 합니다.

- 항목이 없으면 `get`은 `Ok(None)`을 반환합니다. 저장소에 접근할 수 없으면 오류입니다. `StorageError::NoAccess`는 지금 세션에서 OS가 접근을 막았다는 뜻입니다. Windows에서는 프로세스가 로그인한 사용자의 데스크톱 세션에서 실행 중인지 확인하세요.
- `set`은 값을 바꾸고, `remove`는 항목이 없어도 성공합니다.
- `database_key`는 새 데이터베이스일 때만 32바이트 무작위 키를 만들어 소문자 16진수로 줍니다. 데이터는 있는데 키가 없으면 `StorageError::Missing`을 반환합니다. 오류를 알리고, 원래 키를 되찾은 뒤에 데이터베이스를 다시 여세요.
- 기존 Android 앱은 호환되는 암호화 설정에서 [예전 키를 옮겨 올](../native/android.md#native-dependencies-and-storage) 수 있습니다.
- `get_or_create_key`는 처음 만들 때 씁니다. 한 프로세스 안에서 동시에 호출하면 차례대로 처리합니다. 프로세스가 여러 개라면 따로 조율하세요.

시뮬레이터에서 Keychain을 쓰려면 Xcode 서명이 필요합니다. macOS에서는 개발 인증서로 서명하면 네이티브를 다시 빌드할 때마다 접근 허가를 묻는 일을 피할 수 있습니다. [개발 서명](../native/apple.md#development-signing)을 보세요.

## 기기의 알림

%%code 4%%

같은 이름의 두 번째 알림은 첫 번째를 대신합니다. 알림을 누르면 앱이 열리고 링크는 [`on_open_url`](navigation.md#opening-a-linked-screen)로 옵니다. 누르면서 앱이 새로 켜지는 경우, 이 릴리스보다 먼저 만든 iOS 호스트에는 [현재 App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift)의 `rnkit_device_ready` 호출과 `App.h`의 해당 줄이 필요합니다. [권한](permissions.md)에 `notifications`를 적고, `after`를 쓴다면 `scheduled_notifications`를 적으세요. Android는 배터리를 아끼려고 나중 알림을 정한 시각에서 몇 분 안에 보내며, 휴대폰을 다시 켜도 알림은 남아 있습니다.

## 묻기 전에 확인하기

%%code 5%%

시스템은 허가를 한 번만 묻습니다. 거절한 뒤에는 시스템 설정에서만 바꿀 수 있습니다.

## 네트워크와 화면

`device::connection()`은 기기의 네트워크 연결 상태를 실시간으로 나타내는 상태를 반환합니다. 값은 `Offline`, `Wifi`, `Cellular`, `Wired`, `Other`이고, 시스템이 답하기 전에는 `None`입니다. Android에서는 권한에 `connection = true`가 필요합니다. 연결돼 있다고 해서 서버가 응답한다는 보장은 없습니다.

`device::keep_awake(true)`는 요리법을 보여 줄 때처럼 화면이 꺼지지 않게 합니다. `on_dispose`에서 `false`로 호출하세요.

## 터치 피드백

탭 핸들러에서 `Haptic::Light.play()`를 호출하면 iOS에서는 가벼운 충격을, Android에서는 `KEYBOARD_TAP`을 요청합니다. 고른 값이 바뀔 때는 `Haptic::Selection.play()`를 쓰세요. 상호작용 하나에 한 번만 요청합니다. `.haptics(true)`를 켠 드로어나 탭 바는 이미 스스로 피드백을 요청합니다.

%%code 6%%

실제로 느껴지는지는 하드웨어와 기기의 터치 피드백 설정에 달려 있습니다. 세기는 실제 휴대폰에서 확인하세요.

## 상태 표시줄

휴대폰 맨 위에서 시계, 신호, 배터리를 보여 주는 시스템 막대입니다. 글자 색은 라이트 모드와 다크 모드를 따릅니다. 막대 뒤의 화면 색이 다르면 글자 색을 직접 고르고, 그림이나 영상을 화면 가득 보여 줄 때는 숨길 수 있습니다.

%%code 7%%

| 호출하는 것 | 막대 |
| --- | --- |
| `StatusBar::new().apply()` | 화면 모드를 따릅니다 |
| `StatusBar::new().light().apply()` | 밝은 글자, 어두운 화면용 |
| `StatusBar::new().dark().apply()` | 어두운 글자, 밝은 화면용 |
| `StatusBar::new().hidden().apply()` | 숨김 |

마지막에 적용한 것이 모든 화면에서 유지됩니다. Android에서는 위쪽 가장자리에서 쓸어내리면 숨긴 막대가 잠깐 보입니다. 데스크톱과 브라우저에는 이런 막대가 없어 호출을 무시합니다.

## 직접 만든 토스트

`device::toast`는 시스템 모양으로 한 줄을 보여 줍니다. `toaster()`는 어떤 뷰든 보여 주고 어디서 나올지도 고를 수 있습니다.

%%code 8%%

## 권한

앱이 쓰는 것을 `Cargo.toml`에 적습니다. 모든 이름과 그 밖의 항목을 추가하는 방법은 [권한 안내](permissions.md)에 있습니다.

%%code 9%%

Apple 플랫폼에서는 해당 줄이 없으면 `take_photo`, `locate`, `authenticate`가 `Answer::Unsupported`로 답하고, 앱에 그 코드가 들어가지 않습니다.
