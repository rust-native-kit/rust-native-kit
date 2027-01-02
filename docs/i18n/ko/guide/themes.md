<!-- english: 62dfae3b0c02 -->
# 테마와 창 크기

다시 쓰는 스타일, 라이트 모드와 다크 모드의 색, 창을 따라가는 레이아웃을 다룹니다.

스타일은 Rust 함수입니다. 버튼의 상태별 규칙은 필드마다 꺼짐, 눌림, 호버, 포커스 순서로 우선합니다. 적지 않은 필드는 그다음으로 맞는 값을, 없으면 기본 스타일을 씁니다. 기본값은 뒤에서 다시 정할 수 있고 그래도 규칙은 남습니다. 호버는 호버할 수 있는 입력 장치가 있어야 합니다.

%%code 1%%

`environment()`는 지금 창의 정보를 줍니다. 속성 클로저에서 `width()`, `height()`, `size()`, `width_class()`, `safe_area()`, `scale()`, `text_scale()`, `appearance()`, `right_to_left()`, `reduce_motion()`, `active()`, `locale()`을 읽으세요. 너비 등급은 600 논리 단위 미만이 compact, 840 미만이 medium, 840부터 expanded입니다. 등급만 읽는 바인딩은 같은 등급 안에서 크기가 바뀌면 건너뜁니다. 기준은 창이며, 기기 종류나 컨트롤 하나의 너비와는 관계없습니다.

접히는 Android 화면에는 `rust-native-kit/android-folds`를 켜세요. `window.fold()`나 `window.folds()`로 지금 접힌 자세와 경첩의 위치를 창 크기, 안전 영역과 따로 읽습니다. 보통 화면이거나 정보를 주지 않는 호스트에서는 접힘이 없다고 나옵니다. [접히는 화면 예제와 에뮬레이터 확인](../../scripts/folds/README.md)을 보세요.

## 앱이 백그라운드로 갈 때

`active()`는 앱이 맨 앞에 있어 사용할 수 있는 상태인지 알려 줍니다. 이펙트에서 읽어 작업을 멈췄다가 다시 시작하세요.

%%code 2%%

| 플랫폼 | `active()`가 거짓일 때 |
| --- | --- |
| iOS | 다른 앱이나 홈 화면이 앱을 덮었을 때, 화면이 잠겼을 때, 앱 전환기나 시스템 시트가 열렸을 때 |
| Android | 액티비티가 멈췄을 때. 다른 앱이나 액티비티가 앞에 있거나 화면이 꺼졌습니다 |
| macOS | 다른 앱이 앞에 있을 때 |
| Windows | 다른 프로그램의 창이 앞에 있을 때 |
| 웹 | 페이지가 다른 탭 뒤에 있거나 창이 최소화됐을 때 |

## 사용자의 언어

`locale()`은 사용자가 기기나 브라우저에서 첫 번째로 고른 언어입니다.

%%code 3%%

`locale().tag()`는 `ko-KR`이나 `zh-Hant-TW` 같은 전체 이름입니다. `language()`는 `ko`, `region()`은 `Some("KR")`입니다. 호스트가 다른 언어를 알려 주기 전에는 영어입니다.

## 창을 따라가는 색

따로 지정하지 않은 색 토큰은 창을 따릅니다. `Theme::preference(state(|| None))`으로 컨트롤 묶음의 화면 모드를 바꾸고, 색은 `theme.bind(ACCENT)`로 묶습니다. 설정을 비우면 다시 시스템을 따라갑니다. `Theme::fixed(appearance)`는 미리보기에 좋습니다. [tints](../../examples/counter/src/tints.rs)와 [adaptive](../../examples/counter/src/adaptive.rs)를 보세요.

네이티브 관찰자는 처음 쓸 때 시작하고 안에 든 행들과 함께 씁니다. 직접 만든 명령 호스트는 `Connections::open_in`이나 `reconnect_in`으로 `WindowSource`를 넘길 수 있습니다. 떼어 낸 트리는 마지막 값을 유지합니다. 처음 값을 받기 전에는 크기 0, 라이트 모드, 배율 1입니다. 호스트가 알 수 없는 시스템 신호는 기본값으로 남습니다.
