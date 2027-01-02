<!-- english: 8253f896debc -->
# 컨트롤

내장 컨트롤, 아이콘이 있는 버튼, 그 모양을 다룹니다.

## 스타일을 주기 전의 모습

컨트롤은 시키지 않은 것은 그리지 않습니다. `button("Save")`와 `text_field()`는 모든 플랫폼에서 17 단위의 평범한 글자입니다. 시스템마다 덧붙이는 상자, 밑줄, 여백, 색이 없습니다. 입력은 여전히 시스템의 진짜 컨트롤이 처리합니다.

%%code 1%%

배경, 테두리, 그라데이션, 그림자가 있는 버튼에는 제목 양옆으로 16, 위아래로 10 단위의 여백이 생깁니다. `.padding(...)`으로 바꾸고 `.padding(0)`으로 없앱니다. 크기를 정확히 정한 쪽에는 생기지 않습니다.

스위치, 슬라이더, 진행 막대는 모양이 있어야 보입니다. 모든 플랫폼이 같은 모양을 중립적인 회색으로 씁니다. 색은 `.tint(...)`로 바꿉니다.

iOS는 스위치의 비율을 고정해 두어서, 44 × 24보다 조금 좁거나 낮을 수 있습니다.

## 네이티브 선택과 피커

%%code 2%%

| | iOS | macOS | Android | Windows | 웹 |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | 시스템 심볼을 쓰는 `UIButton` | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | 시스템 심볼을 쓰는 `UIButton` | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | `UIMenu`가 달린 `UIButton` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`, `time_picker` | `UIDatePicker` | `NSDatePicker` | 시스템 대화상자를 여는 `Button` | `DatePicker`, `TimePicker` | `input` |

시스템마다 자기 컨트롤을 쓰므로 모양이 다릅니다. 직접 만든 상자로 보이게 하려면 select나 피커에 `.border`, `.radius`, `.background`, `.padding`을 추가하세요. `.tint(...)`는 시스템이 허락하는 곳에서 켜진 부분의 색을 바꿉니다. macOS의 체크박스는 시스템 강조 색을 그대로 씁니다.

## 그리드

페이지의 작은 부분에는 키 없는 그리드를 씁니다. 키가 있는 그리드는 뷰포트가 따로 있고 요청받은 행만 만듭니다. [두 예제](../../examples/counter/src/grid.rs)는 같은 셀 렌더러를 씁니다.

%%code 3%%

- 셀의 크기는 그리드가 정합니다. 네이티브 컨트롤의 최소 터치 크기보다 큰 셀을 쓰세요. 호스트마다 행의 크기를 계산하고, 덜 찬 마지막 행은 읽는 방향의 시작 쪽에 맞춥니다.
- 키가 있는 그리드는 모음 전체의 데이터와 키 색인을 저장합니다. 핸들로 추가하고, 바꾸고, 특정 키로 스크롤합니다. 잘못된 크기나 겹친 키를 패닉 없이 처리하려면 `try_render`를 쓰세요.
- `width`, `height`, `size`, `dimensions`는 고정 크기를 요청합니다. 뒤에 `min_width`나 `min_height`를 쓰면 그 축은 최솟값만 두고 네이티브가 재는 방식으로 돌아갑니다. 단위는 논리 pt, dp, DIP, CSS px입니다.

%%code 4%%

- `spinner()`는 플랫폼의 활동 표시기입니다. `UIActivityIndicatorView`, 도는 `NSProgressIndicator`, Android의 무한 `ProgressBar`, WinUI의 `ProgressRing`, 브라우저의 CSS 고리입니다. 화면에 있는 동안 계속 돌아가니 무언가 불러올 때만 `when`으로 보여 주세요. `.large()`는 두 크기 가운데 큰 쪽, `.tint(color)`는 색, `.label("Loading messages")`는 스크린 리더가 읽을 말입니다. AppKit의 고리는 시스템 색으로만 그려집니다.
- `switch`, `slider`, `progress`에 넘긴 문자열은 접근성 이름입니다. 눈에 보이는 설명은 따로 넣으세요. 숫자 값은 정수 눈금입니다. 변경 핸들러를 묶으면 상태에 쓰는 일은 핸들러가 맡습니다. 상태를 그대로 두면 변경을 거절하고 컨트롤을 되돌립니다. 상태를 묶지 않은 조작 가능한 컨트롤에는 `initial`을 쓰세요.
- `text_area`는 `text_field`와 같은 방식으로 편집합니다. 기본 스크롤 뷰포트는 240 × 112입니다. AppKit은 NSScrollView 안의 NSTextView, UIKit은 UITextView, Android는 EditText, WinUI는 TextBox, 웹은 textarea를 씁니다. WinUI에서 Rust로 오는 글자의 줄바꿈은 LF입니다.
- 데스크톱에서는 카운터를 `--grid`, `--gallery`, `--levels`, `--notes`로 실행합니다. iOS에서는 대시 하나, Android에서는 화면 이름, 브라우저에서는 URL 프래그먼트를 씁니다. 가상 그리드를 쓰려면 Android와 Windows에서 Rust 컨트롤 경로가 필요합니다.
- 호스트는 라이브러리와 함께 다시 빌드하세요. [명령 형식](../../crates/rnkit-renderer/src/commands.rs)은 id 앞의 태그 15와 확장 opcode를 씁니다. 코드 16–18은 값 컨트롤 세 가지를 만들고, 19는 값을 정하고, 20은 여러 줄 편집기를 만듭니다.

## 아이콘과 다른 내용이 든 버튼

`button`은 제목, 아이콘, 또는 안에 컨트롤이 없는 뷰라면 무엇이든 받습니다.

%%code 5%%

- `icon`은 모양만 쓰는 이미지입니다. `.size(...)`를 정하지 않으면 가로세로 24 단위입니다.
- 버튼의 `foreground`는 안의 모든 글자와 아이콘에 색을 입힙니다. 자기 `foreground`가 있는 것은 그 색을 유지합니다. `pressed`, `hovered`, `focused`, `disabled`의 색도 같습니다.
- 안의 글자가 스크린 리더에 읽히는 버튼 이름이 됩니다. 글자가 없는 버튼에는 `.label("Save")`로 이름을 주세요.
- 제목이 있는 버튼은 플랫폼의 제목 버튼입니다. 안에 뷰를 넣으면 같은 네이티브 버튼에서 제목 자리에 그 내용이 들어갑니다.

카드 전체를 버튼 하나로 만들 수도 있습니다.

%%code 6%%

- `.on_press`는 키보드와 접근성 동작까지 포함해 네이티브에서 누른 것을 처리합니다. 스크롤하려고 손가락을 움직이면 눌림 상태만 풀리고 실행되지 않을 수 있습니다. 버튼을 끄려면 `.enabled(false)`나 `.enabled(move || can_open.get())`을 쓰세요.
- `.on_interaction`은 선택 사항입니다. 눌림, 호버, 포커스가 바뀔 때 `PressState`를 알려 줍니다. 누를 때 다른 것을 함께 움직이는 데 쓰고, 실제 동작은 `.on_press`에 두세요.
- 버튼 안에는 다른 버튼, 입력란, 스크롤 뷰를 넣을 수 없습니다. 컴포넌트를 사이에 두어도 화면에 올릴 때 패닉이 납니다. 즐겨찾기 버튼이 따로 있는 카드라면 둘을 `stack!`의 형제로 놓으세요.
- AppKit과 UIKit은 버튼의 하위 클래스를 씁니다. Android는 누르고 포커스할 수 있으며 접근성 클래스가 버튼인 FrameLayout을, WinUI는 Content를 바꾼 Button을, 브라우저는 자식이 inert인 `<button>`을 씁니다. 내용, 색, 이름은 [예제](../../examples/counter/src/press.rs)와 [런타임 테스트](../../crates/rust-native-kit/tests/button_content.rs)에서 다룹니다.

어댑터를 만든다면: `Kind::Pressable`은 내용이 든 버튼입니다. 생성 opcode는 14이고, gap의 비트 0이 상호작용 보고를 켭니다. 텍스트 명령은 접근성 이름만 바꾸고 자식은 그대로 둡니다.

## 직접 정하는 모양과 웹 스타일

그 속성을 지원하는 컨트롤의 `.background`, `.foreground`, `.radius`에는 값이나 상태를 읽는 클로저를 넘깁니다. 반지름은 직접 정한 배경에 적용됩니다. 칠하기는 바인딩 하나로 합쳐 기존 뷰를 업데이트하고, 결과가 같으면 건너뜁니다. 바뀌지 않는 스타일은 상태를 구독하지 않습니다. [칠하기 테스트](../../crates/rust-native-kit/tests/appearance.rs)를 보세요. 플랫폼 고유의 동작에는 플랫폼 옵션을 쓰세요. 직접 호스트라면 [with_native와 bind_native](../native/index.md)로 네이티브 객체도 다룰 수 있습니다.

`SizeExt`를 구현한 뷰에서 `.web(...)`은 실제 요소를 가리킵니다. 다른 타깃에서는 클로저의 타입만 검사하고 본문은 건너뜁니다. 고정 값이라면 `.class`로 클래스를 추가하고, `.attr`로 믿을 수 있는 문자열 속성을, `.css`로 인라인 CSS 속성을 정합니다. 조건에 따라 붙는 클래스 하나에는 `.class_if`, 문자열 속성에는 `.attr_by`, 상태를 따르는 인라인 스타일에는 `.css_by`를 씁니다. 묶은 값은 저마다 따로 업데이트됩니다. 인라인 속성 하나는 한 곳에서만 정하세요. 뒤에 네이티브 칠하기가 그 속성을 다시 쓸 수 있습니다.

%%code 7%%

칠한 배경, 글자 색, 반지름, 버튼 테두리에는 CSS 변수를 쓸 수 있습니다. Rust에서 정한 값은 변수가 없을 때 쓰입니다. 이 변수는 하위 요소로 상속되므로 대상 선택자에만 적용하거나, 변수를 `initial`로 되돌려 Rust 값을 쓰게 하세요.

%%code 8%%
