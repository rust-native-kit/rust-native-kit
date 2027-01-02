<!-- english: 89e3434de2fc -->
# 접근성

보조 기술과 테스트에 필요한 이름, 역할, 식별자를 다룹니다.

[읽을 책 목록](../../examples/counter/src/reading.rs)은 네이티브 입력란과 버튼을 씁니다. 보이는 버튼 글자는 짧게 두고, 접근성 이름으로 어느 책인지 알려 줄 수 있습니다.

%%code 1%%

이름과 힌트에는 글자를 그대로 넣거나 반응형 클로저를 넣습니다. 음성으로 조작할 수 있도록 보이는 글자를 이름에도 넣으세요. 제목에는 1에서 6까지 단계를 줍니다. 테스트 식별자는 번역하지 않고 바뀌지 않으며 사용자 데이터가 없는 것으로 정하세요. 읽어 주는 이름과는 별개입니다. 고정된 설명은 상태를 구독하지 않고, 읽어 주는 이름이 바뀌어도 있던 컨트롤을 다시 씁니다. Rust 테스트에서는 `renderer.with_test_id("save-book")`으로 찾아 컨트롤의 `accessibility()`를 살펴보세요.

| 호스트 | 네이티브 동작 |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility)과 [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | 이름, 힌트 또는 도움말, 식별자. UIKit은 header 특성을, AppKit은 macOS 26 이상에서 heading 역할을 줍니다. |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | 네이티브 노드는 클래스와 동작을 유지합니다. 편집기는 값을 유지하고, 읽어 주는 힌트를 이름으로 씁니다. 키트의 컨트롤은 테스트 ID를 노드의 리소스 이름으로, 힌트를 툴팁 글로 내놓습니다. 직접 넣은 뷰는 자기 delegate를 유지하며 이 필드들도 스스로 맡습니다. |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | 자동화 이름, 도움말, ID, 제목 단계. |
| [웹](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | 네이티브 컨트롤은 ARIA 이름과 설명을 씁니다. 제목에는 단계가 있고, 테스트는 `data-testid`를 씁니다. 평범한 글의 읽는 이름이 달라야 하면 호스트가 [보이지 않는 글](https://www.w3.org/WAI/WCAG22/Techniques/css/C7)을 넣고, 눈에 보이는 쪽만 접근성 트리에서 숨깁니다. |

UIKit은 평범한 라벨과 스타일을 준 라벨, 버튼 제목, 입력란, 여러 줄 입력란, 네이티브 글자 행에서 글자 크기 설정(Dynamic Type)을 따라갑니다. 크기, 줄 수, 행 높이를 직접 정했다면 내용이 그 안에 맞춰지니 큰 글자가 들어갈 자리를 남기세요. iOS 예제는 컨트롤이 화면에 있는 채로 글자 크기를 바꿔 테스트합니다.

힌트를 언제 읽을지는 호스트와 보조 기술이 정합니다. 동작에는 네이티브 버튼을 쓰세요. 평범한 묶음에 이름을 붙인다고 키보드로 쓸 수 있는 컨트롤이 되지는 않습니다. 앱을 테스트할 때 타깃마다 글자 크기, 포커스 순서, 스크린 리더가 읽는 내용을 확인하세요.
