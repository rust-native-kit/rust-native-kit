<!-- english: 2afb3a43e8b6 -->
# 네이티브 패키지

Swift, Kotlin, C#, JavaScript 소스를 Rust 패키지에 담아 배포합니다.

HTTP, 함께 쓰는 쿼리, WebSocket, gRPC, 디버그 통신이 필요하다면 [RNKit 네트워크 패키지](../guide/networking.md)부터 보세요. 생성된 RNKit 앱에서는 Cargo 기능만 켜면 됩니다.

키트의 뷰로 만든 부품에는 이 페이지의 내용이 필요 없습니다. 만들고, 테스트하고, 배포하는 방법은 [부품 직접 만들기](../guide/parts.md)에 있습니다. 평범한 Rust 의존성은 Cargo만 있으면 됩니다. 이미지가 있는 패키지는 `[package.metadata.rnkit] images` 아래에 적고 `asset!("assets/...")`로 가리킵니다. 앱에는 알아서 들어가며, [패키지 안의 이미지](../guide/images.md#images-inside-a-package)에서 설명합니다. 네이티브 소스 파일이 있는 패키지의 예는 [다섯 플랫폼 관찰자](../../tools/rnkit-build/tests/fixtures/observer)입니다. 생성된 앱에서 써 보려면 매니페스트에 다음 부분을 추가하고 SDK 체크아웃까지의 상대 경로를 맞추세요.

%%code 1%%

%%code 2%%

브라우저에서 `main#app`의 `data-extension` 속성을 확인합니다. 없애려면 서버를 멈추고 `--features observer` 없이 실행하세요. macOS와 iOS에서는 앱 로그에서 `RnkitObserver attached`를 찾습니다. Android의 로그 태그는 `RnkitObserver`입니다. Windows에서는 확장이 창 제목에 “· Observer”를 붙입니다.

`check`는 고른 호스트로 Cargo 타입 검사를 합니다. [Cargo 메타데이터](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)를 컴파일된 타깃 결과물과 맞추고, 일반 의존성을 의존되는 쪽부터 따라갑니다. 별칭이 달라도 같은 의존성은 한 번만 등록합니다. 계획에는 고른 패키지마다 거기까지 이르는 경로가 나옵니다. `build`, `run`, `dev`와 `test`의 호스트 부분은 플랫폼 소스도 컴파일합니다. 검사에 통과했다고 해서 네이티브 진입 시그니처가 맞거나 실행할 때 SDK를 쓸 수 있다는 뜻은 아닙니다.

**패키지를 만드는 사람**은 `[package.metadata.rnkit.extension]` 하나 또는 표의 배열을 선언합니다. 다음은 앱이 카메라 기능을 골랐을 때만 실행되는 패키지의 Android 부분입니다.

%%code 3%%

- 플랫폼 표마다 패키지 기준 경로인 `sources`와 선택 사항인 `entry`를 적습니다. 웹 모듈은 그 목록에 있는 진입점이 꼭 있어야 합니다. 빠진 플랫폼을 허용하려면 확장 단계에 `optional = true`를 적으세요. 건너뛴 ID는 계획에 나옵니다. 꼭 필요한데 지원하지 않는 타깃, 겹친 ID, 부딪히는 진입점, 잘못된 경로, 서로 다른 의존성 버전은 네이티브 링크 전에 실패합니다.
- Rust에서 JVM 클래스를 이름으로 호출하는 Android 확장은 `keep_classes = ["org.example.CameraBridge", "org.example.Camera$Listener"]`를 선언할 수 있습니다. 되도록 정확한 JVM 이름을 쓰세요. `org.example.camera.**`처럼 패키지 아래를 통째로 적는 것은 생성된 바인딩에 필요할 때만 씁니다. 확장이 켜져 있으면 RNKit이 그 클래스와 멤버를 남깁니다.
- Android 패키지는 매니페스트의 application에 항목을 추가할 수 있습니다. `services = [{ name = "org.example.Messages", action = "org.example.EVENT" }]`는 앱 자신만 시작할 수 있는 서비스를 선언하고, `meta_data` 표에는 평범한 값을 적습니다. `providers = [{ name = "org.example.Files", authority = "example.files" }]`는 앱이 내준 주소로만 다른 앱이 닿을 수 있는 콘텐츠 프로바이더를 선언합니다. authority는 앱의 것에 점과 적은 이름을 붙인 것이므로, 이 패키지를 쓰는 앱 두 개가 한 기기에 있어도 됩니다. 앱 Cargo.toml의 `android.meta_data`에 적은 값이 패키지의 값보다 우선합니다.
- `artifacts`에는 Android의 고정된 Maven 좌표와 Windows의 NuGet 패키지/버전 쌍을 적습니다. [Android 라이브러리 바인딩](../../platforms/android/rnkit-android-libraries/Cargo.toml)은 켜진 Cargo 기능에 따라 Maven 입력을 고릅니다. Swift 패키지는 Apple `frameworks`를 적을 수 있습니다. 빌드가 더 복잡하면 네이티브 SDK 어댑터를 확장 소스나 고칠 수 있는 호스트에 두세요.
- 권한은 앱이 [Cargo.toml](../guide/permissions.md)이나 호스트 매니페스트에 적습니다. 허가를 묻는 일과 실행 중의 권한 처리는 앱이 맡습니다.
- `rnkit dev`는 고른 로컬 확장의 매니페스트와 선언한 네이티브 소스를 지켜보며, 앱 폴더 밖의 파일도 됩니다. 다른 로컬 패키지 입력에는 `--watch`를 쓰세요. 빌드 보고서는 배포할 웹사이트 밖의 `target/rnkit/<target>/<profile>/extensions.json`에 있습니다. 생성된 호스트 입력은 이 빌드의 것이며, 고칠 수 있는 프로젝트 파일을 바꾸지 않습니다.

| 타깃 | 진입점과 정리 규칙 |
| --- | --- |
| iOS, macOS | Swift 타입의 main-actor 정적 `install`이 루트 UIView나 NSView를 받아 main-actor 정리 클로저를 반환합니다 |
| Android | Kotlin object나 정적 Java `install(Activity)`가 실행 액티비티마다 `AutoCloseable`을 반환합니다 |
| Windows | 정적 `Install(Window)`가 그 WinUI 창의 `IDisposable`을 반환합니다 |
| 웹 | 내보낸 `install(root)`가 정리 함수를 반환합니다. 뒤로/앞으로 캐시에 남은 페이지는 등록을 유지합니다 |

호스트는 타입이 있는 진입점을 바로 호출하고, 평소처럼 끝날 때 켜진 등록을 역순으로 풉니다. 프로세스가 갑자기 끝나면 정리 콜백이 호출된다는 보장이 없습니다. 확장 코드는 앱과 같은 권한으로 실행됩니다. 낯선 패키지를 빌드하기 전에 네이티브 코드와 의존성을 살펴보세요.
