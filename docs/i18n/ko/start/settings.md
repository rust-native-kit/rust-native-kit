<!-- english: 73d4237673f4 -->
# 앱 설정

이름, 아이콘, URL 스킴, 이미지, 글꼴, 창 크기를 앱의 Cargo.toml에서 정합니다.

공통 표시 설정은 [카운터 매니페스트](../../examples/counter/Cargo.toml)에 있습니다. 호스트 빌드가 [rnkit](../../tools/rnkit)을 알아서 호출하고, [rnkit-build](../../tools/rnkit-build)가 빌드하는 컴퓨터에서 앱 매니페스트를 읽습니다. 둘 다 런타임 의존성에는 들어가지 않습니다.

%%code 1%%

RNKit은 iOS 빌드에 [`CADisableMinimumFrameDurationOnPhone`](https://developer.apple.com/documentation/bundleresources/information-property-list/cadisableminimumframedurationonphone)을 기본으로 넣습니다. 그러면 지원하는 iPhone에서 ProMotion의 모든 범위를 요청할 수 있습니다. 실제 주사율은 iOS가 정합니다. 끄려면 `[package.metadata.rnkit.ios]` 아래에 `high_refresh_rate = false`를 적고 앱을 다시 빌드하세요.

이 Mac에 여러 팀의 인증서가 있다면 `team`에 Apple 개발 팀의 열 자리 ID를 적습니다. 환경 변수 `RNKIT_IOS_TEAM`이 있으면 그 값을 먼저 씁니다.

`rnkit run`과 `rnkit dev`에서는 기기가 우선하는 순서에 따라 맞는 CPU를 고릅니다. 따로 빌드하면 ARM64가 기본입니다. 여러 ABI를 담은 APK, App Bundle, 16 KB 페이지 확인은 [Android CPU 타깃](../release.md#android-cpu-targets)을 보세요.

새 Android 호스트는 릴리스 APK와 App Bundle에 [R8 최적화](https://developer.android.com/topic/performance/app-optimization/enable-app-optimization)를 켭니다. 최적화하지 않은 것과 비교하려면 `shrink = false`로 두세요. 설정을 빼면 Gradle 호스트에서 정한 대로 합니다. 디버그 빌드는 달라지지 않습니다. 심볼 맵과 JNI는 [릴리스 안내](../release.md)에 있습니다.

표시 이름은 비워 둘 수 없습니다. URL 스킴은 선택 사항입니다. `://`를 빼고 소문자로, 서로 겹치지 않게 적습니다. 아이콘도 선택 사항입니다. 앱의 Cargo.toml을 기준으로 한 정사각형 PNG이고 한 변이 4096픽셀 이하여야 합니다. iOS용은 투명하지 않은 1024 × 1024 이상 이미지를 쓰세요. 정하지 않으면 [RNKit 아이콘](../../tools/rnkit-build/assets/icon.png)이 들어갑니다. 호스트가 자기 파일에서 아이콘을 정했다면 그것을 그대로 씁니다.

%%code 2%%

`config`는 JSON을 출력합니다. `doctor`는 메타데이터, 아이콘, 고른 호스트 폴더, Android 실행 선언, 웹 템플릿을 확인하고 이 컴퓨터의 빌드 도구, 서명 인증서, 페어링한 휴대폰도 알려 줍니다. 호스트 어댑터는 `config --target <name> --out-dir <build-directory>`를 호출해 전용 생성 폴더에 파일을 준비합니다. 소스 폴더를 지정하지 마세요. CLI는 표시가 없고 비어 있지 않은 폴더를 쓰지 않습니다.

| 호스트 | 빌드에 반영되는 방법 |
| --- | --- |
| iOS와 iPadOS | [build.sh](../../examples/counter/hosts/ios/build.sh)가 빌드를 계획하기 전에 요청한 기기 종류를 Xcode에 넘깁니다. 프로젝트의 Rust 빌드 단계는 plist 입력을 만들고, 필요하면 예제의 아이콘 카탈로그를 컴파일합니다. Xcode를 직접 열 때는 Targeted Device Family를 `supports_tablet`과 맞추세요. 다르면 빌드가 멈춥니다. |
| Android | Gradle이 생성된 이름, 실행 아이콘(선택), 화면 방향, URI 필터를 호스트에 합칩니다. 스킴과 방향은 하나뿐인 MAIN/LAUNCHER 액티비티에 들어갑니다. 호스트의 선언과 부딪히면 빌드가 실패합니다. |
| macOS | 번들 스크립트가 표시 이름, 아이콘, 스킴을 앱의 번들 정보와 합칩니다. 기본 창은 번들에서 제목을 읽습니다. |
| Windows | MSBuild가 생성된 제목과 스킴 목록을 컴파일하고, ICO가 있으면 넣습니다. 이 호스트는 패키지가 아니므로 사용자 컴퓨터에 프로토콜을 등록하는 일은 설치 프로그램이 해야 합니다. |
| 웹 | 빌드 스크립트가 호스트 템플릿 복사본의 `<!-- rnkit:head -->` 자리에 제목, 매니페스트 링크, 아이콘(선택)을 넣습니다. `target/counter-web`을 서빙하세요. 네이티브 스킴 등록은 이 예제에 해당하지 않습니다. |

플랫폼 호스트의 파일은 앱의 것입니다. 빌드는 `Cargo.toml`에서 정한 값을 위에 덮을 뿐 파일에 쓰지 않습니다. 새 프로젝트에서는 [들어온 URL을](../guide/navigation.md#opening-a-linked-screen) 유지 중인 탭으로 보낼 수 있습니다. 카운터 설정 예제는 라우팅 데모와 별개로 스킴을 등록합니다. 다른 호스트 프로젝트는 빌드 단계를 직접 연결해야 합니다.

## 식별자와 버전

%%code 3%%

`id`는 모든 스토어에서 앱을 가리키는 이름이며, 처음 올린 뒤에는 바꿀 수 없습니다. 각 부분에는 영문자와 숫자만 씁니다. 다른 문자는 받지 않는 플랫폼이 있기 때문입니다. 한 플랫폼에서만 다르게 하려면 `ios.id`, `macos.id`, `android.id`를 씁니다. Windows는 Partner Center의 [ID](release-app.md#windows)를 씁니다.

`build`를 정하면 패키지의 버전과 이 숫자가 모든 플랫폼의 앱에 들어갑니다. 두 설정이 없으면 `hosts`에 있는 값을 그대로 쓰므로 기존 앱은 달라지지 않습니다.

식별자를 바꾸면 다른 앱이 됩니다. 이전 앱과 따로 설치되고 이전 앱의 데이터도 읽지 못합니다.

## 시작 화면

%%code 4%%

`background`는 색 하나여도 됩니다. 이미지는 정사각형 PNG이고 `size`는 포인트 단위 너비입니다. 첫 화면이 준비될 때까지 iOS, Android, 브라우저에 나옵니다. macOS와 Windows에는 시작 화면이 없습니다.

첫 화면이 데이터를 불러오는 동안 계속 보여 줄 수도 있습니다.

%%code 5%%

어느 경로로 가든 `splash::hide()`가 꼭 호출돼야 합니다. 브라우저에서 `keep`은 아무 일도 하지 않습니다.

## Android 적응형 아이콘

Android는 아이콘을 휴대폰이 쓰는 모양으로 자르고 사용자의 색으로 물들입니다.

%%code 6%%

`background`는 색이나 PNG입니다. 그림마다 중요한 부분을 가운데 3분의 2 안에 두세요. `monochrome`은 투명도만 쓰며, 알림의 작은 아이콘으로도 쓰입니다.

## 환경

테스트 버전을 실제 앱 옆에 설치하고 서버도 따로 쓸 수 있습니다.

%%code 7%%

%%code 8%%

`RNKIT_ENV=dev`도 같은 일을 합니다. 값은 `rust_native::app`으로 읽습니다.

%%code 9%%

식별자와 환경 이름은 `app::id()`와 `app::environment()`로 읽습니다. 앱을 받은 사람은 누구나 이 변수를 읽을 수 있으니 비밀을 넣지 마세요. 핫 리로드를 해도 설치된 앱의 값이 그대로 쓰입니다.

## 푸시 서비스

`[package.metadata.rnkit.android]` 아래의 `google_services`는 Firebase에서 받은 `google-services.json`의 경로이고, `[package.metadata.rnkit.macos]` 아래의 `profile`은 서명한 Mac 앱의 프로비저닝 프로필입니다. 둘 다 [푸시 알림](../guide/push.md)에서 설명합니다.

## 웹 링크

%%code 10%%

이제 `https://example.com/note/7` 같은 링크가 앱을 열고 `on_open_url`이 그 주소를 받습니다. 사이트에서도 이 앱을 허용해야 하므로 시스템마다 파일을 하나씩 둡니다.

`https://example.com/.well-known/apple-app-site-association`, 리디렉션 없이 JSON으로 서빙합니다.

%%code 11%%

`https://example.com/.well-known/assetlinks.json`:

%%code 12%%

Google이 서명하는 키의 지문은 Play Console에 나옵니다. `id_suffix`가 있는 환경에는 항목을 따로 넣으세요.

이 릴리스보다 먼저 만든 iOS 호스트에는 [현재 App.swift](../../tools/rnkit-build/templates/hosts/ios/App.swift)에서 `NSUserActivity`를 쓰는 함수 두 개를 옮겨야 합니다. 빠졌으면 빌드가 알려 줍니다. macOS에서 웹 링크 권한을 쓰려면 Developer ID나 App Store 프로필이 필요하므로 `macos.entitlements` 아래에 직접 넣으세요. Windows에는 MSIX와 [사이트에 둘 파일](https://learn.microsoft.com/en-us/windows/apps/develop/launch/web-to-app-linking)이 필요합니다.

## 데스크톱의 시작 창 크기

선택 사항인 `[package.metadata.rnkit.window]` 표는 생성된 macOS 앱과 Windows 앱의 첫 창에 적용됩니다.

%%code 13%%

너비와 높이는 65,535 이하의 양수로 짝을 지어 적습니다. 최솟값과 최댓값 자체도 범위에 들어갑니다. 모든 필드는 선택입니다. 크기는 창틀과 제목 표시줄을 뺀 내용의 크기이고 단위는 포인트 또는 DIP입니다. OS가 따로 한계를 둘 수도 있습니다. 실제 크기는 `environment().size()`로 지켜보세요. Windows에서 창 크기를 고정하면 최대화도 할 수 없습니다.

새 앱은 `size = [960, 640]`, `min_size = [360, 480]`으로 시작합니다. 크기를 정하지 않으면 AppKit이 창을 보여 주기 전에 루트 크기를 한 번 계산해, 처음의 400 × 280 내용 영역을 화면 안에서 키웁니다. 그 뒤로는 내용이 바뀌어도 사용자의 창 크기를 건드리지 않습니다. WinUI는 크기 요청이나 제한이 없으면 네이티브 기본 크기로 시작합니다. 제한은 지금 쓰는 모니터에 맞춰 변환합니다. 모바일과 브라우저 호스트는 이 표를 무시합니다.

설정을 적용하려면 CLI로 빌드하세요. `rnkit init`은 진입 파일을 한 번만 씁니다. 오래된 앱에 이 기능을 넣으려면 [macOS 진입 파일](../../tools/rnkit-build/templates/hosts/macos/entry.rs)의 변경을, Windows라면 [Rust 진입 파일](../../tools/rnkit-build/templates/hosts/windows/entry.rs)과 [C# 호스트](../../tools/rnkit-build/templates/hosts/windows/Program.cs)의 변경을 모두 합치세요. 직접 넣은 시작 코드와 활성화 코드는 유지하세요. 예전의 `macos::run`과 `windows::mount_window`는 직접 만든 호스트에서 계속 쓸 수 있습니다.
