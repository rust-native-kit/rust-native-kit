<!-- english: 89e3434de2fc -->
# 无障碍

供辅助技术和测试使用的名称、角色和标识符。

[阅读清单](../../examples/counter/src/reading.rs)使用原生的输入框和按钮。可见的按钮文字可以很短，它的无障碍名称则说明是哪本书。

%%code 1%%

名称和提示可以是字面量，也可以是响应式闭包。为了支持语音输入，名称中要包含可见的文字。标题的级别为 1 到 6。测试标识符要稳定、不随语言变化，并且不包含用户数据。它与读出的名称是分开的。固定的说明不会增加状态订阅。读出的标签改变时，仍使用原来挂载的控件。在 Rust 测试中，使用 `renderer.with_test_id("save-book")`，再检查控件的 `accessibility()`。

| 宿主 | 原生行为 |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) 和 [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | 标签、提示或帮助，以及标识符。UIKit 应用标题特征，AppKit 在 macOS 26 及以上应用标题角色。 |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | 原生节点保留自己的类和操作。编辑器保留值，并以读出的提示作为名称。工具包的控件把测试 ID 作为节点的资源名称，把提示作为工具提示文字。用户提供的视图保留自己的 delegate，并自行管理这些字段。 |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | 自动化名称、帮助文字、ID 和标题级别。 |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | 原生控件使用 ARIA 名称和说明，标题带有级别，测试使用 `data-testid`。普通文字需要不同的读法时，宿主会提供[视觉上隐藏的文字](https://www.w3.org/WAI/WCAG22/Techniques/css/C7)，并只在无障碍树中隐藏可见的那一份。 |

普通标签、带样式的标签、按钮标题、输入框、多行文本框和原生文字行，在 UIKit 上都会跟随动态字体（Dynamic Type）。明确设置的大小、行数限制或行高仍会约束内容，所以请为更大的文字留出空间。iOS 示例会在控件挂载期间切换内容大小类别进行测试。

何时读出提示，由宿主和辅助技术决定。操作请使用原生按钮，给普通的分组起名并不会让它能用键盘操作。测试应用时，请在每个目标平台上检查文字缩放、焦点顺序和屏幕阅读器的输出。
