<!-- english: 8f861a645ebc -->
# 목록

행을 추가하고, 빼고, 크기를 바꿔도 읽던 자리를 유지하는 긴 목록입니다.

[기록 예제](../../examples/counter/src/lib.rs)는 메시지 100,000개의 목록을 상태에 묶은 입력란 옆에 둡니다. 목록은 레코드와 고유한 `u64` 키의 색인을 소유합니다. 플랫폼은 행이 필요해질 때마다 요청합니다. String이나 정적 문자열 슬라이스를 반환하면 재사용하는 네이티브 라벨에 바로 쓰고, View를 반환하면 조작할 수 있는 컨트롤 트리가 됩니다. 렌더러는 여러 번 호출될 수 있으며, 만드는 동안 목록 데이터를 바꾸면 안 됩니다.

%%code 1%%

들어오는 메시지에는 `.follow_end(Follow::WhenAtEnd)`를 쓰세요. 사용자가 글을 보냈을 때는 `handle.append_with_follow([message], Follow::Always)?`를 호출하면 대화 중간을 보고 있었어도 새 글이 보입니다. 네이티브 어댑터는 삽입 하나와 이동할 위치를 함께 받습니다. 그다음 평범한 `append`는 다시 목록의 원래 규칙을 따릅니다. 기본값인 `Follow::Never`는 지금 위치를 유지합니다.

뷰포트의 기본 크기는 300 × 192 논리 단위입니다. 처음 크기는 `.min_width()`와 `.min_height()`로 정합니다. 행은 48에서 시작합니다. `.key(...)`와 `.render(...)` 사이에 `.row_height(76)`을 넣으면 처음 있던 레코드와 나중에 넣는 레코드의 처음 높이가 바뀝니다. 나중에 측정한 높이는 `set_height(key, height)`로 적용합니다. 핸들은 약한 참조입니다. 처음부터 키가 겹친 경우를 오류로 처리하려면 `try_render`를 쓰세요.

| 할 일 | 목록 핸들 |
| --- | --- |
| 페이지 불러오기 | `prepend(items)`, `append(items)` |
| 내가 보낸 것을 한 번의 업데이트로 보여 주기 | `append_with_follow(items, Follow::Always)` |
| 키 옆에 넣기 | `insert_before(key, items)`, `insert_after(key, items)` |
| 있는 레코드 고치기 | 같은 키로 `replace(key, item)` |
| 측정한 높이를 유지한 채 순서 바꾸기 | `move_before(key, target)`, `move_after(key, target)` |
| 레코드 빼기, 목록 비우기 | `remove(key)`는 항목을 반환하고 `clear()`는 모두 버립니다 |
| 이동하기 | `scroll_to_start()`, `scroll_to_key(key)`, `scroll_to_end()` |

## 당겨서 새로 고침

`.refresh(refreshing, load)`를 쓰면 [스크롤 뷰](scrolling.md#pull-to-load-again)처럼 목록을 아래로 당길 수 있습니다. 당기면 `load`가 실행되고, `refreshing`이 참인 동안 플랫폼이 자기 방식으로 진행 중임을 보여 줍니다.

%%code 2%%

iOS와 Android에 있는 제스처입니다. 데스크톱과 브라우저에는 없으므로 `load`를 호출하지 않습니다.

## 섹션

목록에는 높이가 서로 다른 여러 종류의 행을 넣을 수 있습니다. 섹션 제목을 행과 같은 데이터에 넣고, 종류마다 다르게 그리세요.

%%code 3%%

키는 제목까지 포함해 목록 전체에서 겹치면 안 됩니다. `.into_node()`는 두 종류의 행을 한 타입으로 맞춥니다. 제목은 행과 함께 스크롤되며 목록 위에 고정되지 않습니다.

목록 어댑터를 직접 만든다면: 이제 `Change::Append.follow`에 `Follow`가 들어 있습니다. 행을 적용하는 같은 업데이트에서 `Never`, `WhenAtEnd`, `Always`를 처리하세요. `WhenAtEnd`는 삽입하기 전의 뷰포트 위치를 기준으로 합니다.

넣은 항목은 이터레이터의 순서를 유지합니다. 기준 키가 없거나 새 키가 겹치면 작업 전체가 실패합니다. 레코드를 지금 자리로 옮기면 네이티브 업데이트를 보내지 않습니다. 양 끝에 넣는 것은 그에 맞는 페이지 작업과 같습니다.

기본으로 맨 위에 보이는 레코드와 그 안의 위치가 그대로 유지됩니다. 그 레코드를 옮기면 따라가고, 빼면 다음 레코드가 맨 위에 옵니다. 다만 목록의 양 끝을 넘지는 않습니다. 대신 스크롤 위치를 고정하려면 `.preserve_scroll_position(false)`를 쓰세요. 끝에 추가할 때 따라가는 것은, 따로 켰고 이미 끝을 보고 있었을 때뿐입니다. 네이티브가 셀을 재사용하면 지역 상태가 사라질 수 있으니, 오래 가야 하는 수정은 모델에 두세요. [수정 시나리오](../../scripts/layout/README.md#edit-rows-in-place)를 보세요.

| 타깃 | 어댑터 | 예제나 확인 실행 |
| --- | --- | --- |
| macOS | NSScrollView 안의 NSCollectionView | `cargo run --locked -p counter-native --example appkit_history` |
| iOS와 iPadOS | UICollectionView | 들어 있는 Xcode 앱을 `-history`로 띄웁니다. 시뮬레이터 테스트 `uikit_input`도 기록 화면을 다룹니다. |
| Android | LinearLayoutManager를 쓰는 AndroidX RecyclerView | CounterActivity를 `--es screen history`로 시작하거나, 디버그 APK에서 `python3 examples/counter/hosts/android/check.py emulator-5554 --history`를 실행합니다. |
| Windows | ScrollViewer 안의 WinUI ItemsRepeater | 대화형 데스크톱에서 WinUI 예제를 `--history --check`로 실행합니다. |
| 웹 | 재사용하는 DOM 창이 있는 브라우저 스크롤 컨테이너 | [기록 화면](http://127.0.0.1:4173/#history)을 엽니다. 브라우저 테스트는 글자 조합과 반복해서 정리하는 경우를 확인합니다. |

Apple 빌드는 Cargo가 Swift 컬렉션 어댑터를 컴파일합니다. Android 예제에는 키트의 Kotlin 어댑터와 RecyclerView가 두 변형 모두에 들어 있습니다. Windows는 Rust가 만든 화면을 올리기 전에 디스패처에 C# 반복자 팩토리를 설치합니다. 이 목록들은 네이티브 뷰 경로를 씁니다. 다른 방식인 압축 명령 호스트로는 Rust 행 클로저를 보낼 수 없습니다.

공통 동작은 `cargo test --locked -p rnkit-list`로, Rust의 데이터 작업은 `cargo run --locked --release -p rnkit-list --example measure`로 확인합니다. macOS에서 `RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history`는 핸들로 라벨에 동기로 쓰는 시간과 AppKit을 직접 호출하는 시간을 비교합니다. 나중에 그리는 시간은 둘 다 빠져 있습니다. Grow 동작은 높이가 늦게 바뀌는 상황을 흉내 냅니다. 내려받기와 디코딩 확인은 [네트워크 이미지](images.md#network-images)에 있습니다. 기기의 프레임 시간은 따로 측정해야 합니다.

## 조작할 수 있는 행

[카드 예제](../../examples/counter/src/lib.rs)는 라벨 두 개와 버튼 하나로 다시 쓸 수 있는 컴포넌트를 만듭니다. 행이 스택을 바로 반환해도 됩니다.

%%code 4%%

- 놓기, 스크롤, 재사용은 플랫폼이 맡습니다. 호스트는 요청받은 셀마다 독립된 컴포넌트 트리를 올립니다. 플랫폼이 뷰포트 밖의 셀을 캐시에 남겨 둘 수도 있습니다.
- 행이 풀리면 지역 `state`와 `updater()`도 끝납니다. 오래 가야 하는 선택은 항목의 바뀌지 않는 키로 화면에 저장하세요. `model_by`로 만든 것은 루트가 살아 있는 동안 계속 남으니 긴 피드에서는 신중히 쓰세요. 마지막 사용자와 함께 사라져도 되는 공유 값에는 `scoped_model_by`를 씁니다.
- 자주 바뀌는 필드에는 반응형 속성을 쓰세요. 있던 컨트롤만 업데이트합니다. `handle.replace(key, value)`는 화면에 만들어진 항목이면 내용을 다시 만듭니다. 레코드를 넣을 때도 OS가 보이는 행을 다시 요청할 수 있습니다. 행 높이는 직접 정하는 값이므로 내용의 크기가 바뀌면 `set_height`를 호출하세요.
- 예제는 `RNKIT_CARDS=1 cargo run --locked -p counter-native --example appkit_history`, iOS 실행 인자 `-cards`, Android `--es screen cards`, WinUI `--cards --check`, 또는 [웹 예제](http://127.0.0.1:4173/#cards)로 실행합니다. Android 디버그 테스트는 `--cards`를 받습니다.
- 수명, 상태, 정리는 `cargo test --locked -p rust-native-kit --test rows`로 확인합니다. macOS에서 `RNKIT_CARDS=1 RNKIT_MEASURE=1 cargo run --locked --release -p counter-native --example appkit_history`는 라벨에 바로 쓰기, 상태 업데이트, 행 전체 바꾸기의 시간을 측정합니다. UI 스레드에서 동기로 드는 비용이며, 레이아웃과 표시는 배치 사이에 일어납니다.

## 이미지, 페이지, 내비게이션이 있는 대화

[Inbox](../../tools/rnkit-build/templates/conversation/src/screens/inbox.rs)는 기본 대화, 보관함 탭, 타입이 있는 메시지 상세를 Rust 화면 하나로 만듭니다. 행 100,000개와 쓰던 글 하나로 시작합니다. 늦게 오는 요청이 앞에 메시지 100개를 넣고 첫 번째 미리보기 이미지의 출처를 바꿉니다. 그동안 입력란은 네이티브 객체, 커서, 조합 중인 글자를 유지해야 합니다. 상세에서 돌아오거나 탭을 바꿔도 쓰던 글과 보이는 위치가 같아야 합니다. 글을 올리면 메시지가 하나 추가되고 끝으로 따라갑니다.

로컬 이미지가 필요하니 앱을 실행하는 컴퓨터에서 `python3 examples/counter/photos.py`를 실행하세요. 예제는 메시지를 메모리에만 두며 바깥의 채팅 서비스를 쓰지 않습니다.

| 플랫폼 | 예제나 확인을 실행하는 방법 |
| --- | --- |
| macOS | `RNKIT_PHOTOS=1 cargo run --locked -p counter-native --example appkit_inbox` 또는 `sh examples/counter/hosts/macos/bundle.sh run --inbox` |
| iOS와 iPadOS | 실행 인자 `-inbox`를 씁니다. 실제 UI 동작은 `testInbox`로 확인합니다. 별도의 시뮬레이터 테스트 `uikit_input`은 조합 중인 범위를 직접 다룹니다. |
| Android | 디버그 APK에서 `adb -s emulator-5554 reverse tcp:18637 tcp:18637`을 실행한 다음 `python3 examples/counter/hosts/android/check.py emulator-5554 --inbox`를 실행합니다. |
| Windows | 로그인한 데스크톱 세션에서 `Counter.exe --inbox --rust --check`를 실행합니다. |
| 웹 | 예제 서버에서 `/#inbox`를 엽니다. Chromium 테스트는 자기 이미지 응답을 쓰고, 새 사진이 나타난 뒤에 이전 사진을 놓아 줍니다. |

생성된 호스트, 플랫폼 공통 시나리오, 최적화한 Android APK에는 [독립 대화 예제](../../scripts/inbox/README.md)를 쓰세요.

Android 확인은 액티비티 두 개를 실행합니다. 평범한 액티비티는 시스템 입력을 받습니다. 디버그 테스트는 실제 편집기 연결에 테스트 입력 하나만 넣어, 시스템 키보드가 같은 범위를 동시에 확정하지 못하게 합니다. Windows 확인은 포커스와 선택 영역을 다루며 Windows IME는 흉내 내지 않습니다.
