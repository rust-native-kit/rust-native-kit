<!-- english: 038210911216 -->
# 프로젝트 만들기

`rnkit init`이 만드는 것, 플랫폼별 빌드 도구, 시작 템플릿을 설명합니다.

CLI는 `cargo install rnkit`으로 설치합니다. 이렇게 하면 새 앱은 crates.io에 올라온 같은 버전의 크레이트를 씁니다. 체크아웃에서 `./scripts/install.sh`로 빌드한 CLI는 대신 그 체크아웃의 로컬 경로를 쓰므로 폴더를 지우지 마세요. `--registry`나 `--kit-path PATH`로 직접 고를 수도 있습니다. 로컬에서 패키징한 크레이트로 정확한 Cargo 버전을 테스트하려면 [릴리스 예행연습](../release.md)을 보세요.

%%code 1%%

터미널에서 `rnkit init my-app`을 실행하면 화살표 키, Space, Enter로 플랫폼을 고릅니다. `--targets`를 주면 고르는 단계를 건너뛰고, `--id com.example.reader`로는 [스토어에서 쓸 식별자](settings.md#identifier-and-version)를 정합니다. 기본 앱에는 Home 탭과 Docs 탭이 있습니다. 지금 폴더에 만들려면 `rnkit init . --name reader --targets web`을 씁니다. 모든 앱에는 [AI용 AGENTS.md와 연결 설정](ai.md)이 들어가며, 필요 없으면 `--no-ai`를 붙입니다. init은 파일을 쓰기 전에 충돌이 없는지 확인합니다. CLI를 다른 곳에서 빌드했다면 `--kit-path <checkout>`을 쓰세요. SDK와 앱의 상대 위치는 바꾸지 마세요. 옮겼다면 Cargo.toml에서 로컬 워크스페이스 의존성 경로를 고쳐야 합니다.

CLI와 생성된 README, AI용 안내서는 처음 고른 타깃을 지금 OS에서 쓸 수 있으면 그 타깃을 추천합니다. 쓸 수 없으면 이 컴퓨터의 데스크톱, 이 OS에서 되는 다른 타깃 순서로 찾습니다. 도구가 갖춰졌는지는 `rnkit doctor <platform>`으로 확인합니다.

필요한 플랫폼만으로 시작하세요. 나중에 앱 폴더에서 `rnkit target add ios,android`를 실행하면 추가할 수 있습니다. 이미 있는 호스트, 소스 파일, 직접 고친 프로필 설정은 그대로 둡니다. 새 파일이 기존 파일과 부딪히면 호스트를 설치하기 전에 멈춥니다. `--locked`를 쓰려면 먼저 알맞은 툴체인으로 `rnkit check --target ios`를 실행하거나 `cargo generate-lockfile`로 새 의존성을 해결하고, 만들어진 lockfile을 살펴보세요.

새 앱은 자기만의 Cargo 워크스페이스입니다. [네이티브 진입점](../../tools/rnkit-build/templates/hosts)은 모두 같은 앱 크레이트를 링크합니다. 처음 볼 곳은 [Home 화면](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs)입니다. 탭과 라우트는 생성된 [앱 진입 파일](../../tools/rnkit-build/templates/app/src/app.rs)에서 이어집니다.

`rnkit doctor`는 어느 폴더에서든 플랫폼마다 무엇이 필요한지 알려 줍니다. 앱 안에서는 그 프로젝트의 설정과 호스트 파일도 확인합니다. Android SDK, JDK, Gradle은 Android Studio, Homebrew, Gradle wrapper가 설치한 자리에서 알아서 찾으므로 `ANDROID_HOME`과 `JAVA_HOME`은 없어도 됩니다. Cargo의 실행 파일 폴더가 사용자 PATH에 없으면 설치 스크립트가 넣어 줍니다. Cargo가 이미 PATH에 있다면 `cargo install --locked --path tools/rnkit`으로 설치해도 됩니다.

| 플랫폼 | 개발 | 릴리스 빌드 |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| 웹 | `rnkit dev web` | `rnkit build web` |

최적화하지 않은 결과물이 필요하면 `--debug`를 씁니다. 빌드는 앱을 설치하지 않습니다. 예전 형식인 `rnkit build --target PLATFORM`은 지금도 디버그가 기본이고 iOS 시뮬레이터용으로 빌드합니다.

플랫폼이 하나뿐이면 `rnkit build`가 알아서 고릅니다. 여러 개면 `--target`을 주거나 터미널에서 고르세요. 앱 폴더 밖에서는 `--manifest-path <app>/Cargo.toml`을 씁니다. `--locked`를 쓰기 전에는 `cargo generate-lockfile`이나 `cargo test`를 한 번 실행하고 Cargo.lock을 커밋하세요. 이 플래그는 Cargo의 lockfile만 확인하며, 네이티브 도구의 의존성은 그 도구가 따로 해결합니다. `rnkit build ios`처럼 플랫폼을 바로 적으면 릴리스 빌드입니다. 디버깅할 때는 `--debug`를 붙입니다. 예전 `--target` 형식은 계속 디버그가 기본입니다. 빌드가 끝나면 `target/rnkit` 아래의 결과물 경로를 출력하고, 설치와 실행은 개발자에게 맡깁니다.

| 타깃 | 시작 템플릿이 쓰는 빌드 도구 | 결과물 |
| --- | --- | --- |
| macos | Xcode와 네이티브 Rust 툴체인이 있는 Mac | 로컬 ad hoc 서명이 된 AppKit .app |
| ios | Xcode와 `aarch64-apple-ios`가 있는 Mac | 서명하지 않은 기기용 .app. 시뮬레이터용은 `aarch64-apple-ios-sim`과 함께 `--simulator`를 씁니다 |
| android | `aarch64-linux-android`, JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1 | 기본은 API 28 이상용 ARM64 APK. [다른 ABI 고르기](../release.md#android-cpu-targets). AAB는 `--release --android-bundle`. 릴리스 결과물은 기본으로 서명하지 않습니다 |
| windows | Windows x64와 MSVC, Windows SDK, .NET 8 Desktop, `x86_64-pc-windows-msvc` | WinUI App.exe와 옆에 놓인 파일들. [서명하지 않은 MSIX](../release.md#windows-packages)는 `--release --windows-msix`, 런타임까지 담은 ZIP은 `--release --windows-portable` |
| web | `wasm32-unknown-unknown`과 wasm-pack | 출력된 사이트 폴더를 HTTP로 서빙합니다 |

Android에서는 `ANDROID_HOME`을 정하고, 필요하면 `ANDROID_NDK_HOME`도 정합니다. 빌드는 `GRADLE`에 적힌 실행 파일, 호스트에 넣은 wrapper, PATH의 Gradle 가운데 하나를 씁니다. 시작 템플릿은 MainActivity를 매니페스트에 선언하고 Rust에서 `components!`로 등록합니다. iOS에서는 App.swift의 Swift delegate를 고치면 됩니다. macOS에서는 Rust 진입 코드가 `macos::run_with_window`로 AppKit을 호출합니다.

CLI는 `init`이 만든 워크스페이스 구조를 빌드합니다. 아래의 카운터를 비롯한 기존 네이티브 프로젝트는 원래 쓰던 호스트 명령을 그대로 씁니다.

## 새 앱에 들어 있는 것

새 앱에는 Home과 Docs 탭, 그리고 Home에서 여는 상세 화면이 있습니다. 라이트 모드와 다크 모드를 따릅니다.

| 파일 | 들어 있는 것 |
| --- | --- |
| `src/app.rs` | 앱을 조립하는 루트 화면 |
| `src/screens/home/mod.rs` | Home의 `#[screen]` 진입점 |
| `src/screens/details/mod.rs` | 상세 화면과 뒤로 가기 동작 |
| `src/screens/docs/mod.rs` | Docs 탭 |
| `src/screens/docs/link.rs` | 문서 링크를 그리는 `#[component]` |
| `src/router/tabs.rs` | 탭의 제목과 아이콘 |
| `src/router/routes.rs` | `/home/details` 같은 주소 |
| `src/components/` | 여러 화면이 함께 쓰는 것 |
| `src/theme.rs` | 라이트 모드와 다크 모드의 색 |
| `tests/ui.rs` | 실행 중인 앱을 조작하는 `open_details` 테스트 |

### 기능 추가하기

화면은 `src/screens/<name>/mod.rs`에 하나씩 둡니다. 그 화면에서만 쓰는 컴포넌트는 옆 파일에 두세요. 예를 들어 `screens/docs/mod.rs`는 `mod link;`를 선언해 `screens/docs/link.rs`의 링크를 씁니다. 여러 화면이 쓰는 컨트롤은 `src/components/`에 둡니다.

공통으로 쓰는 `page`는 모든 화면에 가로 여백 20을 줍니다. 내용에는 `.fill_width().max_width(480)`이 적용돼 있어서, 첫 프레임부터 네이티브 부모가 너비를 정하고 크기가 바뀔 때마다 다시 계산합니다. 핫 리로드 중에도 마찬가지입니다.

공유 상태나 네이티브 작업이 필요해지면 다음 모듈을 추가하고, `src/lib.rs`에 `mod models;`와 `mod api;`로 선언합니다.

| 필요할 때 추가하는 것 | 예 |
| --- | --- |
| `src/models/inbox.rs`, `src/models/mod.rs`에서 내보냄 | `#[model] struct Inbox`와 `mark_read` 메서드가 있는 `impl Inbox`를 정의합니다. 버튼에서 `model::<Inbox>().mark_read(id)`를 호출할 수 있습니다. |
| `src/api.rs` | `#[api]` 함수를 둡니다. 함께 쓰는 네이티브 클라이언트에는 `Service`를, 그 변화를 지켜볼 때는 `Callback::forward`를 씁니다. |

[모델 메서드와 순서대로 저장하기](../guide/state.md#model-methods-and-ordered-saves), [네이티브 서비스](../guide/api-functions.md#open-a-native-service)도 참고하세요. 파일 위치는 관례일 뿐입니다. 모듈을 다르게 나눈 기존 프로젝트에서도 같은 매크로가 동작합니다.

앱에는 [AI](ai.md)를 위한 `AGENTS.md`가 들어 있습니다. 타깃을 바꾼 뒤에는 `rnkit ai`를 실행해 안에 적힌 명령을 새로 고치세요.
