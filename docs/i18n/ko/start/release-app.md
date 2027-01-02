<!-- english: 81c4fc80910a -->
# 앱 출시하기

스토어나 다른 컴퓨터에 배포할 앱에 서명하고, 올리기 전에 확인합니다.

## 먼저 확인하기

%%code 1%%

스토어에서 거절당하거나 사용자 눈에 띌 만한 문제를 찾아 줍니다. 시작 템플릿의 식별자, 키트의 기본 아이콘, 빠진 키, 내 컴퓨터를 가리키는 변수 같은 것입니다. `!`가 붙은 줄은 조언이고, `✗`가 붙은 줄은 출시를 막습니다. 하나라도 남아 있으면 명령이 오류로 끝납니다.

출시할 환경을 함께 주세요: `rnkit doctor ios --release --env staging`.

## 버전 올리기

%%code 2%%

`version`은 사람들에게 보이는 번호입니다. `build`는 올린 횟수를 세는 번호이고, 스토어는 같은 번호를 두 번 받지 않습니다. [앱 설정](settings.md#identifier-and-version)을 보세요.

## 서명하기

%%code 3%%

`--signed`가 없으면 전처럼 서명하지 않은 결과물이 나옵니다.

### iOS

%%code 4%%

서명은 Xcode가 하고, 인증서나 프로필이 없으면 만들어 줍니다. Xcode의 Settings, Accounts에서 한 번 로그인하세요. 서버에서는 대신 App Store Connect의 키를 줍니다.

| 변수 | 값 |
| --- | --- |
| `RNKIT_APPLE_KEY` | `.p8` 파일의 경로 |
| `RNKIT_APPLE_KEY_ID` | 키의 ID |
| `RNKIT_APPLE_KEY_ISSUER` | 키의 발급자 |

`.ipa`는 [Transporter](https://apps.apple.com/app/transporter/id1450874784)로 보냅니다. RNKit은 아무것도 올리지 않습니다.

모든 iOS 빌드에는 키트가 쓰는 시스템 함수를 적은 [개인정보 매니페스트](https://developer.apple.com/documentation/bundleresources/privacy-manifest-files)가 들어갑니다. 앱이 모으는 것은 Apple이 정한 이름으로 추가하세요.

%%code 5%%

호스트의 Xcode 프로젝트에 `PrivacyInfo.xcprivacy`가 있으면 생성된 것 대신 그것을 씁니다.

### Android

업로드 키는 한 번만 만들고 복사본을 보관하세요. Google Play는 그다음부터 같은 키로 서명한 것만 받습니다.

%%code 6%%

%%code 7%%

비밀번호는 절대 파일에 넣지 않습니다. `RNKIT_ANDROID_STORE_PASSWORD`로 주고, 키의 비밀번호가 따로 있으면 `RNKIT_ANDROID_KEY_PASSWORD`도 정하세요. 호스트에서 `signingConfig`를 직접 정해도 됩니다. 그럴 때는 이 표를 빼세요. 어느 쪽이든 RNKit이 결과물의 서명을 확인합니다.

### macOS

App Store 밖에서 나눠 줄 앱이라면 `security find-identity -v -p codesigning`에 나오는 Developer ID 인증서를 적습니다.

%%code 8%%

Apple의 공증도 받아야 합니다. 받지 않으면 macOS가 사용자에게 경고를 띄웁니다. `xcrun notarytool store-credentials notes`로 계정을 저장한 뒤 `RNKIT_NOTARY_PROFILE=notes`를 주고 빌드하세요. RNKit이 답을 기다렸다가 앱에 붙입니다.

### Windows

%%code 9%%

세 값은 모두 Partner Center에 있습니다. Microsoft Store는 패키지에 직접 서명하므로 서명하지 않은 MSIX면 됩니다. 다른 곳에서 내려받게 하려면 `RNKIT_WINDOWS_CERTIFICATE`에 주체가 `publisher`와 같은 `.pfx` 파일을, `RNKIT_WINDOWS_CERTIFICATE_PASSWORD`에 그 비밀번호를 정하세요.

## 심볼 보관하기

릴리스마다 iOS의 dSYM, Android의 `mapping.txt`, 심볼을 떼지 않은 라이브러리를 복사해 두세요. 없으면 [크래시 리포트](../guide/crashes.md)를 읽기 어렵습니다.
