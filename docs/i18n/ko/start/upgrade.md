<!-- english: 241de859a852 -->
# 0.4로 업그레이드

Rust Native Kit 0.4는 앱의 네이티브 프로젝트를 최신으로 맞춰 주고, API가 어디까지 [호환되는지](./stability)도 정했습니다. 0.3에서는 선택해서 쓰는 [네트워크 클라이언트와 쿼리](../guide/networking), 검사 프로토콜 3이 들어왔습니다. 앱, CLI, DevTools, 공유 UI 크레이트는 앞 번호가 같은 릴리스를 써야 합니다. 기존 0.3 프로젝트는 다시 빌드할 준비가 될 때까지 고정해 둔 도구를 계속 써도 됩니다. 화면 형식은 그대로 7입니다.

## crates.io 앱 업그레이드

지금의 매니페스트와 lockfile을 버전 관리에 저장하고, CLI를 바꾸기 전에 이 앱의 `rnkit dev` 세션을 멈추세요. 그런 다음 앱의 워크스페이스 매니페스트가 있는 폴더에서 다음 명령을 실행합니다.

%%code 1%%

`rnkit upgrade`는 앱과 함께, 앱이 경로로 쓰는 같은 Git 저장소의 크레이트와 그 워크스페이스도 옮깁니다. `"0.3"` 같은 요구 버전은 `"0.4"`가 되고, `">=0.3, <0.5"` 같은 범위는 그대로 둡니다. `rnkit upgrade --check`는 바꿀 파일만 나열하고 아무것도 쓰지 않습니다.

이 명령은 최신 릴리스를 따라갑니다. 0.4.0을 정확히 재현하려면 `cargo install rnkit --version '=0.4.0' --locked`로 그 CLI를 설치하세요. 그리고 기존 `[workspace.dependencies]` 표에서 앱이 이미 쓰고 있는 다음 패키지들의 버전을 바꿉니다. `canvas` 같은 기능 설정은 그대로 두세요.

%%code 2%%

직접 고쳤다면 `cargo update --workspace`를 실행하고, 두 Cargo 파일에서 바뀐 곳을 살펴보세요. `"0.2"`나 `"0.3"`을 요구하는 공유 [UI 패키지](../guide/parts)도 0.4와 맞는 릴리스가 있어야 합니다. Rust UI 타입이 두 버전으로 들어왔는지는 `cargo tree -d`로 찾습니다. `rnkit context --json`에서 `lock.status`가 `matching`인지 확인하고, 출시하는 타깃을 모두 빌드하세요. 그리고 `rnkit dev` 세션을 새로 시작합니다.

`scripts/install.sh`로 빌드한 CLI도 이런 앱을 업그레이드합니다. CLI가 릴리스보다 오래됐으면 crates.io의 것으로 바뀝니다.

## 네이티브 프로젝트

`hosts`의 파일은 앱에서 직접 관리합니다. `rnkit upgrade`는 그 파일을 만든 뒤로 키트에서 바뀐 것을 합치고, 직접 고친 것은 남깁니다. 다른 병합과 똑같이 커밋하기 전에 결과를 살펴보세요. 키트와 앱이 같은 줄을 고쳤다면 파일은 그대로 두고 아직 빠진 것을 출력합니다. 같은 코드 옆에 직접 단 주석은 충돌로 치지 않고 남깁니다.

`rnkit upgrade --check`와 `rnkit doctor`는 뒤처진 파일을 나열할 뿐 아무것도 쓰지 않습니다. 이전 CLI에서 0.4로 업그레이드하면 이 단계 전에 끝나므로 `rnkit upgrade`를 한 번 더 실행하세요.

## 로컬 경로를 쓰는 앱

로컬 경로를 쓰는 앱은 체크아웃을 따라갑니다. 경로나 체크아웃을 업데이트하고 그 CLI를 다시 빌드하세요. 0.1.7 이전에 만든 앱이라면 회전과 화면 끝까지 채우는 내용에 관한 [네이티브 호스트 변경](../guide/layout#window-and-page-bounds)도 살펴보세요.

## 0.3에서 옮기기

| 컴파일러 메시지 | 바꿀 것 |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | `_` 갈래를 넣습니다. 이후 릴리스에서 추가될 값을 위한 것입니다. `Permission`, `PermissionStatus`, `Connection`, `Haptic`, `Curve`, `ImageFit`, `SheetHeight`, `DrawerMode`, `SocketState`, `ListError`, `NavigationError`, `ComputeError`, `PointerKind`, `GestureSignal`, `VisitKind`에서 나올 수 있습니다. |
| `cannot create non-exhaustive struct` | `GestureEvent`, `ScrollMetrics`, `CrashReport`, `TransferProgress`, `ImageCacheStats`, `NetworkEvent`, `NetworkPage`는 통째로 비교하지 말고 필요한 필드만 비교합니다. |
| 직접 만든 호스트에서 `FieldCommand`, `Edit`, `SheetOptions`, `Font`의 `match`나 구조체 리터럴 | `FieldCommand::Tell`과 `Select`, `Edit::Selected`, `SheetOptions::max_width`, `Font::underline`과 `strikethrough`를 추가합니다. |
| 직접 만든 렌더러에서 `expected Kind::SecretField` | `Kind::TextField`처럼 그리고 글자를 가립니다. 생성 opcode는 37이고 `Command::Around`는 38입니다. |

네이티브 호스트는 화면과 함께 빌드해서 내보내세요. 0.3 호스트는 새 명령을 읽지 못합니다.

## 0.2에서 옮기기

네트워크는 필요할 때만 켭니다. 쓸 Cargo 기능을 고르고, 네이티브 클라이언트는 `src/api.rs`에 두고, 공유하는 데이터 캐시는 `#[model]`로 옮기세요. 기존 앱은 쓰던 통신 방식을 그대로 써도 됩니다. 새 API 함수가 등록되도록 네이티브 호스트를 다시 빌드하고, `rnkit ai`로 AI용 안내서를 새로 고치고, `rnkit dev`를 다시 시작하세요. 검사 프로토콜로 직접 통신하는 도구는 `network.since`와 새 `network` 응답을 처리해야 합니다.

0.3 이전에 만든 앱의 Rust 소스에 `rnkit_vm_guest`가 나온다면 다음 lint 설정이 필요할 수 있습니다. `[lints.rust]` 표가 이미 있으면 거기에 합치세요.

%%code 3%%

## 화면 코드

0.1에서 옮긴다면 0.2에서 바뀐 다음 내용도 확인하세요.

| 기존 코드나 증상 | 바꿀 것 |
| --- | --- |
| `keyed(key, build)` | [`switch_view(key, build)`](../guide/layout#conditional-content)를 씁니다. 예전 이름도 되지만 deprecated 경고가 나옵니다. 바뀌는 모습에 애니메이션을 주려면 [`.transition(...)`](../guide/animation#timing-and-view-replacement)을 추가하세요. |
| 슬라이드하는 동안 내용의 양옆이 잘림 | 전환에 페이지 전체를 주고, 여백은 각 페이지 안의 내용에 줍니다. |
| 입력란의 포커스를 풀려고 배경에 둔 탭 핸들러 | RNKit의 표준 화면에서는 지웁니다. 페이지와 시트에서 [포커스 이동과 키보드 레이아웃](../guide/text-input#the-keyboard-on-a-phone)을 확인하세요. |
| 푸터가 키보드 뒤에 남아야 함 | 가장 바깥 스택에 `.keyboard_overlay(|| true)`를 줍니다. 지원하는 모바일 호스트에서 루트가 키보드 위로 줄어들게 하려면 정하지 않습니다. |
| 스크롤되는 시트에서 목록 위에 손잡이가 필요함 | [크기를 정한 시트](../guide/dialogs#choose-the-mobile-sheet-size-and-surface)를 고르고 `.floating_grabber(tint)`를 호출합니다. 기존 `.grabber(bool)` 빌더도 계속 됩니다. |

직접 만든 렌더러라면 `SheetOptions::grabber`를 `Option<SheetGrabber>`로 바꾸고 `Hidden`, `System`, `Floating { tint }` 가운데 하나를 쓰세요. 곡선을 match할 때는 `Curve::Bezier`도 처리합니다. 새로 생긴 레이아웃 필드와 장식 필드는 알맞으면 `..Default::default()`로 채웁니다. 형제가 모두 있어야 하는 작업은 `Renderer::finish_updates`로 미루세요. 그리고 컴파일한 화면과 다시 불러온 화면에서 [전환을 끊어 보는 확인](../transition-testing)을 실행하세요.

## 스토어 빌드와 OTA

아직 배포 중인 앱마다 그때의 소스 리비전, CLI, lockfile, 스토어 빌드 기록을 보관하세요. 형식 6을 쓰는 스토어 빌드에는 형식 7 업데이트를 적용할 수 없습니다. 그 빌드를 고치려면 원래 도구로 수정본을 묶고 원래 기록과 맞는지 확인해야 합니다.

0.3.0이라면 네이티브 앱을 다시 빌드하고, 새 스토어 빌드를 기록한 뒤 출시하세요. 맞는 설치본에 배포하기 전에 [OTA 패키지를 그 기록과 비교](../ota#check-a-store-build)하세요.
