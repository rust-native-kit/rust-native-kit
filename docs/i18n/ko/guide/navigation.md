<!-- english: aec823f59458 -->
# 내비게이션

스택, 탭, 링크, 별도의 창을 다룹니다.

## 탭 바를 덮을지 남길지

상세 화면은 모든 플랫폼에서 탭 바와 헤더를 덮습니다. 탭 바를 화면에 남기려면 셸 라우팅을 켜세요. 앱 전체에 켤 수도, 상세 화면 하나에만 켤 수도 있습니다.

%%code 1%%

탭 바를 덮은 상세 화면 위에 연 상세 화면도 언제나 탭 바를 덮습니다. iPad에서는 위쪽에 있는 탭 바가 그대로 남습니다.

## 툴바 동작

이름이 있는 아이콘에는 `toolbar_button(asset, label)`을 씁니다. 누르는 영역은 기본 44포인트입니다. iOS 어댑터는 시스템 버튼을 만들고 UIKit이 지원하면 유리 효과를 씁니다. 다른 호스트는 넘겨받은 템플릿 이미지를 씁니다. `back_button`은 iOS에서 뒤로 가기 화살표를 쓰고, 화면에 있는 동안 Android 시스템의 뒤로 가기를 처리합니다. 이미 쓰고 있는 내비게이터에 붙이세요.

%%code 2%%

`toolbar_action("Save")`는 툴바의 주요 동작을 글자로 보여 줍니다. iOS에서는 강조된 시스템 버튼이고, 시스템에 유리 효과가 있으면 유리로 나옵니다. 다른 호스트는 채운 버튼을 그립니다. 배경색은 `.tint(color)`로 정합니다.

%%code 3%%

iOS에서 시스템 심볼을 먼저 쓰려면 `.ios_symbol("gearshape")`, 아이콘에 색을 입히려면 `.foreground(color)`를 씁니다. `bar_material(active, background)`는 스크롤되는 헤더에 쓸, 입력을 받지 않는 레이어입니다. iOS에서는 얇은 머티리얼을, 다른 호스트에서는 넘겨준 색을 씁니다. 페이지 구조, 드로어, 화면을 띄우는 방식은 앱에서 고르세요.

## 전환

따로 고르지 않으면 플랫폼마다 자기 전환이 나옵니다.

| 플랫폼 | 상세 화면을 열 때 |
| --- | --- |
| iOS | 옆에서 밀려 들어오고, 가장자리를 쓸어 돌아갑니다 |
| Android | 기기가 액티비티를 바꿀 때 쓰는 애니메이션 |
| Windows | 살짝 올라오면서 나타납니다 |
| macOS, 웹 | 다음 페이지가 바로 나옵니다 |

모든 곳에서 같은 움직임을 쓰려면 하나를 고르세요. 돌아갈 때는 거꾸로 재생됩니다.

%%code 4%%

`slide`, `slide_up`, `fade`, `zoom`, `none`, `platform`이 준비돼 있습니다. `enter`에는 새 페이지가 어디서 시작하는지, `exit`에는 아래 페이지가 어디로 가는지 적습니다. 위치는 페이지에 대한 비율이라 `offset(0.0, 1.0)`은 높이 하나만큼 아래입니다. iOS에서 가장자리를 쓸면 고른 전환이 손가락을 따라 거꾸로 움직입니다.

## 직접 만든 뒤로 가기 버튼

`rust_native::system_back`을 쓰면 지금 페이지에 보이는 버튼의 핸들러가 Android 시스템의 뒤로 가기도 처리합니다. 버튼의 스타일과 접근성 이름은 그대로입니다.

%%code 5%%

입력란 때문에 키보드가 열려 있다면, 키보드가 보일 때의 첫 뒤로 가기와 닫힌 뒤의 다음 뒤로 가기를 모두 테스트하세요. 뒤로 가기 한 번에 페이지 두 개가 닫히면 안 됩니다. [화면 전환 확인](../transition-testing)을 보세요.

## 스택, 탭, 링크

[챕터 예제](../../examples/counter/src/chapters.rs)는 메뉴 핸들 하나를 평범한 버튼들이 함께 씁니다. 직접 만든 사이드바나 키보드 명령으로 탭을 골라도 됩니다.

%%code 6%%

- 오버레이 안에서는 `pages.fill()`, 높이가 정해진 열에서는 `pages.fill_width().grow(1)`을 씁니다. 루트의 스택, 오버레이, 스크롤 뷰는 기본으로 페이지를 채웁니다. 컨테이너를 내용에 맞는 크기로 가운데에 두려면 `.intrinsic()`을 쓰세요. 라벨이나 버튼 하나는 자연스러운 크기 그대로입니다. [크기가 바뀌는 페이지 예제](../../scripts/layout/README.md#fill-the-active-page-after-a-resize)를 보세요.
- 스택 하나면 `navigation_stack(home())`, 서로 독립된 스택이 여러 개면 `tabs().tab(key, screen).initial(key)`를 씁니다. 탭을 선언한 뒤에 `.handle()`을 호출하세요. 핸들은 복사할 수 있고, `.selected()`와 `.is_selected(key)`는 반응형입니다.
- 페이지가 바뀔 때는 기본으로 애니메이션이 나옵니다. 모두 끄려면 `navigation_stack`, `tabs`, `tab_scaffold`에 `.animated(false)`를 쓰세요. 시스템에서 동작 줄이기를 켰을 때도 움직임을 건너뜁니다.
- iOS의 탭 구조는 UIKit 내비게이션 컨트롤러를 씁니다. 안에 끼워 넣은 iOS 스택은 자기 범위 안에서만 Core Animation 전환을 씁니다. Android는 지금 Activity 안에서 네이티브 슬라이드와 페이드를 씁니다. 처음 올릴 때, 기록을 되살릴 때, 호스트를 다시 연결할 때는 전환을 재생하지 않습니다. 호스트의 동작 줄이기 설정을 우선합니다.
- 탭은 처음 고를 때 만들어집니다. 숨은 화면은 상태, 네이티브 컨트롤, 스크롤 위치, 기록을 유지하지만 버튼을 누르거나, 제스처를 끝내거나, 이동할 수는 없습니다. 수명은 없어질 때 끝납니다. 탭을 바꾸는 것만으로 백그라운드 작업이 취소되지는 않습니다.
- `nav.push(screen)`, `nav.replace(screen)`, `nav.reset(screen)`은 지금 탭에 적용됩니다. 탭의 첫 화면에서 뒤로 가도 이전 탭이 골라지지 않습니다. 안쪽 스택이라면 바깥의 상세 화면으로 돌아갈 수 있습니다. 동작에서 요청을 반환하거나, `.send()`를 호출하거나, 타입이 있는 결과를 기다리세요. `nav.finish(value)`는 값을 반환하고 `nav.back()`은 취소합니다. 이미 버려진 소유자에게는 콜백이 쓸 수 없습니다.
- `.dismissible(false)`는 시스템이 상세 화면을 닫지 못하게 합니다. 그래도 직접 `.back()`을 호출할 수는 있습니다. 시스템 콜백은 원래의 상세 화면에만 묶여 있어 다른 화면을 닫지 못합니다. 뒤로 가기를 OS가 처리해야 하면 `Runtime::system_back()`이 false를 반환합니다.
- UIKit은 상세 화면에서 앞쪽 가장자리를 쓰는 대화형 제스처를 지원합니다. AppKit, WinUI, DOM은 창이나 마운트 안에서 Escape를 처리합니다. WinUI는 Go Back과 게임패드 B도 받습니다. Android는 API 33 이상에서 시스템 디스패처에 등록합니다.
- Android 14 이상에서는 시스템의 뒤로 가기 제스처로 양쪽 가장자리에서 유지 중인 페이지를 미리 볼 수 있습니다. 이전 페이지의 크기를 이미 알면 네이티브 오버레이로 보여 줍니다. 딥 링크로 만든 페이지는 아직 크기를 모를 수 있고, 그때는 나가는 내용만 움직입니다. 취소하면 쓰던 글, 포커스, 라우트가 그대로 남습니다. 키를 눌렀거나 애니메이션을 껐으면 바로 이동합니다. 제스처 내비게이션과 애니메이션을 켠 에뮬레이터에서 디버그 APK로 `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`를 실행하세요.
- 예전 플랫폼 콜백을 쓰는 직접 만든 Activity는 `android::system_back(env, key)`로 넘기고, false가 나오면 상위 클래스를 호출하면 됩니다.
- Rust가 소유한 호스트는 macOS에서 `--chapters`, iOS에서 `-chapters`, Windows에서 `--rust --chapters`, Android에서 `--es screen chapters`, 웹에서 `#chapters`로 실행합니다. 화면 띄우기 훅에는 Rust가 소유한 네이티브 뷰가 필요합니다.
- 웹의 탭은 소유자가 `.browser_history(...)`나 더 낮은 단계의 `web::bind_history`를 호출하지 않으면 URL과 브라우저 기록을 건드리지 않습니다. [연결된 페이지 데모](../../examples/counter/src/links.rs)는 같은 스택과 화면 타입을 씁니다.

### 링크로 화면 열기

공개할 탭의 첫 화면에는 겹치지 않는 앱 경로를 주고, 나머지는 `.tab(...)`으로 비공개로 둡니다. 상세 화면은 사용자가 볼 권한이 있는지까지 확인해 하나하나 찾아 주세요.

%%code 7%%

- 동작에서, 또는 그룹이 올라온 뒤에 `menu.open_path(path)`를 호출합니다. 참이면 요청을 받아들였다는 뜻입니다. 확정된 경로는 이펙트에서 `menu.visit()`으로 지켜봅니다. 바깥의 기록이나 처음 들어온 링크에는 `menu.restore_path(path)`를 쓰세요. 소유자가 닫혔거나, 전환이 막혔거나, 모르는 경로면 false입니다.
- 디코딩한 절대 앱 경로를 4,096바이트까지 넘길 수 있습니다. 인코딩된 구분자는 거절합니다. 디코딩한 경로에는 빈 마디, 점 마디, 공백, 제어 문자, 역슬래시, 퍼센트 기호, 쿼리, 프래그먼트가 있으면 안 됩니다. 네이티브와 웹 헬퍼는 같은 경로 디코더를 씁니다.
- 새 네이티브 앱에서는 `[package.metadata.rnkit.app]` 아래에 `schemes = ["notes"]`를 추가합니다. 탭을 가진 화면을 만들 때 `menu.bind_url("notes", "open")`을 호출하면 `notes://open/diary/42`를 받습니다. 링크는 받은 창에만 적용됩니다. 스킴을 등록하고, 찾아 주는 코드에서 사용자의 권한을 확인하세요. 스킴만으로 권한이 생기지는 않습니다.
- 직접 처리하려면 `on_open_url`을 씁니다. `link_path(url, "notes", "open")`은 스킴과 ASCII 호스트 전체를 확인하고, 포트와 인증 정보가 있으면 거절하고, 절대 경로 하나를 디코딩합니다. [호스트 예제와 테스트](../../scripts/links/README.md)는 앱이 꺼져 있을 때와 켜져 있을 때, 겹친 링크, 거절된 경로, 유지된 탭, 뒤로 가기를 다룹니다.
- 새로 만든 프로젝트에서는 [iOS 씬](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts), [AppKit delegate](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)), [Android 액티비티](https://developer.android.com/guide/components/activities/tasks-and-back-stack)가 들어온 주소를 넘겨줍니다. Android는 `singleTop`이라 맨 위 액티비티가 새 인텐트를 받을 수 있습니다. Windows는 [프로토콜 활성화](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation)와 실행 파일 인자 하나로 넘긴 URL을 지원하고, 이미 실행 중이면 [넘겨진 활성화](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance)를 받습니다. 패키지가 아닌 앱은 프로토콜을 등록할 설치 프로그램이 필요합니다. 기존 호스트 코드는 앱에서 직접 관리하니, 업그레이드할 때 새 프로젝트에서 해당 핸들러를 옮겨 합치세요.
- `.page(parent_path, parent()).page(path, detail())`을 이어 쓰면 링크로 바로 들어와도 단계마다 돌아갈 곳이 생깁니다. 이미 있는 앞부분은 뷰와 입력을 유지합니다. 지금 보이는 경로를 다시 열어도 겹쳐 쌓이지 않습니다. 평소의 이동에는 같은 찾기 코드와 함께 `nav.push(entry()).path("/diary/42")`를 쓰세요. 경로를 등록하지 않은 페이지는 URL을 건드리지 않습니다.
- `.browser_history(...)`는 탭과 링크를 선언한 뒤, 문서마다 공개 그룹 하나에만 둡니다. 웹 개발 VM과 릴리스 사이트에 모두 연결됩니다. 네이티브 플랫폼의 뒤로 가기는 평소와 같습니다. 이미 `web::bind_history`를 쓰는 웹 앱이라면 둘 중 하나만 쓰세요.
- `BrowserHistory::SingleEntry`는 그룹 전체를 지금의 브라우저 기록 하나에 둡니다. 상세 화면에서도 브라우저의 뒤로 가기를 누르면 앱을 떠날 수 있습니다. 앱 안의 뒤로 가기는 자기 스택을 따릅니다. `BrowserHistory::Details`는 새 상세 화면을 [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState)로 기록합니다. 탭을 바꾸면 [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState)를 쓰므로, 앞의 브라우저 기록으로 가면 다른 탭이 다시 열릴 수 있습니다. [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event)로 되살릴 때는 기록을 만들지 않습니다.
- `BrowserAddress::Fragment`는 하위 폴더를 포함해 정적 호스팅에서 됩니다. 카운터 데모에서 `/?history=single#/diary/42`를 열어 보세요. `BrowserAddress::Path`를 쓰면 공개 라우트에는 `index.html`을, 에셋은 원래 경로에서 내려 주도록 서버를 설정해야 합니다. 라우팅 시작 템플릿은 Cargo.toml의 `[package.metadata.rnkit.web]` 아래에 `base_path = "/"`를 둡니다. 그러면 생성된 HTML에 `<base>`가 하나 들어가 깊은 경로의 링크에서도 같은 Wasm과 이미지를 불러옵니다. `/notes/`에 정적으로 배포한다면 `base_path = "/notes/"`와 함께 프래그먼트 주소를 쓰세요. 이 설정은 에셋의 위치만 정하고 라우트 이름 앞에 붙지는 않습니다. 로컬 CLI 미리보기는 확장자 없는 문서 경로도 처리하니 `/diary/42?history=details&address=path`를 열어 보세요. 새로 고치면 화면을 다시 만듭니다. 저장하지 않은 데이터는 따로 저장하세요.

### 독립된 창

입력 콜백에서 `open_window(screen)`을 호출합니다. 창마다 모델 저장소, 내비게이션, 입력, 정리가 따로입니다. 어떤 객체를 함께 쓰려면 새 화면에 직접 넘기세요. 나중에 새 창에 포커스를 주거나 닫아야 할 때만 약한 핸들을 보관합니다.

%%code 8%%

- `.on_press(|| open_window(notes()))`는 동작을 실행하고 결과를 버립니다. 실패했을 때 할 일을 정하려면 `.send()`를 쓰세요. 바깥의 콜백이라면 화면을 만들 때 `navigation()`을 잡아 두고 UI 스레드에서 `nav.open_window(notes()).send()`를 호출합니다. 버려졌거나, 숨었거나, 전환 중인 곳에서 호출하면 `WindowError::Inactive`를 받습니다. 재사용된 셀은 자기가 속한 화면이 살아 있는지도 확인합니다.
- `WindowHandle::is_open()`은 호스트가 알려 주는 네이티브 닫힘을 따릅니다. `focus()`와 `close()`는 호스트가 요청을 받아들였는지 반환합니다. 닫힌 핸들을 다른 창에 다시 쓸 수는 없습니다. 크기는 논리 단위의 희망 값이며 창 관리자가 조정할 수 있습니다.
- [데스크톱 창](../start/settings.md#desktop-launch-size)에는 `.min_size(w, h)`, `.max_size(w, h)`, `.resizable(false)`를 이어 씁니다. 창마다 규칙이 따로입니다. 크기가 0이거나 앞뒤가 맞지 않으면 `InvalidOptions`를 반환합니다. 브라우저에는 처음 크기만 요청할 수 있습니다. 브라우저 팝업이나 크기만 지원하는 Windows 호스트에 크기 조절 제한을 넘기면 `Unsupported`를 반환합니다.
- 단독 AppKit 앱과 새 WinUI 프로젝트는 독립된 창을 지원합니다. 처음 창이 먼저 닫혀도 됩니다. Windows 호스트를 업그레이드할 때는 `Program.cs`와 `entry.rs`를 함께 고치세요. 직접 만든 호스트는 화면을 올리기 전에 `Runtime::set_window_opener`로 팩토리를 설치하고, 네이티브 닫힘 알림이 올 때까지 `WindowLease`를 들고 있어야 합니다.
- 브라우저 호스트는 입력 이벤트에서 [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open)을 씁니다. 팝업이 막히면 `Denied`를 반환합니다. 자식 창은 원래 모듈을 함께 쓰고 그 수명과 함께 끝납니다. 브라우저 기록은 기본 문서만 묶을 수 있습니다. 완전히 독립된 앱 세션이 필요하면 별도 문서에서 공개 링크로 이동하세요.
- 씬이 하나인 생성된 UIKit 호스트와 액티비티가 하나인 Android 호스트는 `Unsupported`를 반환합니다. 대신 무엇을 보여 줄지는 앱이 정합니다. [여러 창 예제와 플랫폼 테스트](../../scripts/multiwindow/README.md)를 보세요.
