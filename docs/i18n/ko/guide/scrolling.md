<!-- english: 15ccfff3ecf4 -->
# 스크롤

플랫폼의 스크롤 뷰와 그 위치, 제스처를 다룹니다.

이미 만든 폼, 카드, 툴바에는 `scroll_view(content)`를 씁니다. 자식은 하나이고, 크기 재기와 제스처와 관성은 플랫폼이 맡습니다. 뷰포트는 기본으로 300 × 192 논리 단위이고, 세로 방향이며, 스크롤 막대가 켜져 있습니다. 크기는 `.viewport(width, height)`에 양수로 정하세요. 항목이 많다면 스크롤과 행 재사용이 이미 들어 있는 [목록](lists.md)을 쓰세요.

%%code 1%%

- `.on_scroll`은 바뀐 `offset`과 `max_offset`을 범위 안의 정수 단위로 알려 줍니다. `progress()`는 0부터 1 사이의 비율이고, 움직일 거리가 없으면 0입니다. `.on_reach_start`와 `.on_reach_end`는 끝에 들어설 때마다 한 번 호출됩니다. 0에서 시작하거나 움직일 거리가 없는 것만으로는 페이지를 불러오지 않습니다. 네이티브 스크롤 알림은 요청할 때만 켜지며, 끝 콜백을 써도 켜집니다.
- 뷰를 움직이려면 먼저 화면이나 컴포넌트 안에서 `.handle()`을 호출합니다. 여러 번 호출해도 같은 핸들입니다. 바로 이동하려면 `scroll_to(offset)`, `scroll_to_start()`, `scroll_to_end()`를 쓰세요. 한 배치에서는 마지막에 정한 곳으로, 내용을 쓴 다음에 이동합니다. 소유자가 버려지면 핸들은 더 동작하지 않습니다.
- iOS와 Android에서 세로 `scroll_to_end()`는 키보드 때문에 뷰포트 높이가 바뀌어도 마지막 항목을 보이게 둡니다. 다른 곳으로 스크롤하거나 다른 위치를 요청하면 풀립니다. 새 메시지가 오면 내용을 업데이트한 뒤 끝으로 다시 요청하세요. 보통의 스크롤 뷰는 맨 위에서 시작합니다. [모바일 레이아웃 확인](../../scripts/layout/README.md#keep-the-end-of-a-conversation-visible-on-a-phone)을 보세요.
- [실행해 볼 수 있는 예제](../../examples/counter/src/scroll.rs)는 세로로 스크롤되는 내용 안에 가로 툴바를 넣었습니다. 마지막 날로 이동하고, 위에 얹힌 저장 버튼을 눌러 색과 모양을 바꿔 보세요. Android는 Activity를 바꿀 때 두 위치를 모두 저장합니다. 같은 방향으로 겹친 스크롤의 제스처는 플랫폼마다 다릅니다.
- `cargo run --locked -p counter --example macos -- --scroll`을 실행하거나, 카운터 사이트에서 `#scroll`을 열거나, iOS 카운터를 `-scroll`로 띄우세요. 설치된 Android 디버그 APK에는 `python3 examples/counter/hosts/android/check.py emulator-5554 --scroll`을 씁니다. Windows에서는 `--scroll --check`와 `--rust --scroll --check`를 모두 실행하세요.

iOS와 Android에서 스크롤 뷰 안의 버튼은 누르는 즉시 눌린 모습이 되고, 손가락이 스크롤을 시작하면 풀립니다. iOS에서 `delays_content_touches(true)`는 UIKit의 짧은 기다림을 되살리고, `can_cancel_content_touches(false)`는 이미 터치를 따라가는 컨트롤을 스크롤 뷰가 취소하지 못하게 합니다. 빠르게 튕기면 한 컨트롤 안에서 시작하고 끝날 수 있습니다. 이때 뜻하지 않게 버튼이 눌리지 않도록, 손을 뗀 것을 넘기기 전에 네이티브 팬 인식기가 먼저 판단합니다.

## 안쪽 뷰에서 요청하기

행에서는 자기를 감싼 스크롤 뷰의 핸들을 모를 때가 있습니다. 다음 수정자는 가장 가까운 스크롤 뷰에 요청합니다. 높이를 정한 시트에 딸려 오는 스크롤 뷰도 됩니다.

%%code 2%%

| 수정자 | 효과 |
| --- | --- |
| `.reveal(when)` | `when`이 참이 될 때마다 뷰가 보일 만큼만 스크롤합니다. 뷰의 자리가 정해질 때까지 기다리므로 방금 추가한 행에도 됩니다. |
| `.hold_scroll(when)` | `when`이 참인 동안 이미 손가락이 닿아 있어도 내용을 멈춰 둡니다. 손가락으로 끌고 다니는 행에 쓰세요. |
| `.scroll_to_start_on(value)` | `value`가 바뀔 때마다 처음으로 돌아갑니다. 내용 자리에 다른 페이지가 들어올 때 쓰세요. |

감싼 스크롤 뷰가 없으면 아무 일도 하지 않습니다. Mac과 Windows에는 붙잡을 손가락이 없어 `.hold_scroll`이 아무 일도 하지 않습니다.

## 당겨서 새로 고침

`.refresh(refreshing, load)`를 쓰면 내용을 아래로 당길 수 있습니다. 당기면 `load`가 실행되고, `refreshing`이 참인 동안 플랫폼이 자기 방식으로 진행 중임을 보여 줍니다.

%%code 3%%

| 플랫폼 | 사용자에게 보이는 것 |
| --- | --- |
| iOS | 시스템의 새로 고침 컨트롤 |
| Android | 스크롤 뷰를 감싼 AndroidX의 당겨서 새로 고침 레이아웃 |
| macOS, Windows, 웹 | 없음. 이런 제스처가 없어 `load`가 실행되지 않습니다. 버튼을 마련하세요. |

세로 `scroll_view`와 [`list`](lists.md#pull-to-load-again)에 있습니다.

## 스크롤 어댑터의 변경

네이티브 호스트를 버전이 맞는 Rust 라이브러리와 함께 다시 빌드하세요. 직접 만든 렌더러는 `Renderer::scroll_to`를 구현하고 `Kind::Scroll`을 처리합니다. Android와 Windows의 명령 전송은 생성 opcode 12를 씁니다. 쓰지 않던 gap 필드의 비트 0–4에 가로 방향, 막대, 관찰, Android 중첩 스크롤, Windows 연쇄가 들어갑니다. 비트 5–6은 Android의 오버스크롤을 기본, 항상, 내용이 스크롤될 때, 안 함으로 나타냅니다. opcode 13은 리틀 엔디언 i64 위치를 담고 -1은 끝을 뜻합니다. 관찰한 움직임은 `Connections::scrolled`로 보내고, 교체할 수 있는 호스트를 다시 연결하기 전에는 관찰하지 않는 영역까지 `save_scroll`을 호출하세요. 위치는 모든 자식을 붙인 뒤에 되살립니다. 저수준 컨트롤에서 `Attributes::foreground`를 직접 쓴다면 이제 `Some(Prop::Fixed(color))`나 동적 속성을 넘깁니다.
