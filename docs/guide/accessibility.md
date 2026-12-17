# Accessibility

Names, roles and identifiers for assistive technology and tests.

[Reading list](../../examples/counter/src/reading.rs) uses native text fields and buttons.
The visible button can stay short while its accessible name identifies the book.

```rust
use rust_native::prelude::*;

#[screen]
fn reading() -> impl View {
    let title = state(String::new);
    col! {
        text("Reading list").heading(1),
        text_field().value(title).accessibility_label("Book title"),
        button("Save")
            .accessibility_label(move || title.with(|book| format!("Save {book}")))
            .accessibility_hint("Add to your reading list")
            .test_id("save-book")
            .enabled(move || title.with(|book| !book.trim().is_empty())),
    }
}
```

Names and hints accept literals and reactive closures. Keep the visible label
in the name for voice input. Give a heading a level from 1 to 6. Use a stable,
non-localized test identifier without user data. A test ID is separate from
the spoken name. A static description adds no state subscription. A change to a
spoken label reuses the mounted control. In Rust tests, use
`renderer.with_test_id("save-book")` and inspect the control's `accessibility()`.

| Host | Native behavior |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) and [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | Label, hint or help, and identifier. UIKit applies the header trait. AppKit applies the heading role on macOS 26 and later. |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | The native node keeps its class and actions. Editors keep the value and use the spoken hint for their name. Kit controls expose the test ID as the node's resource name and the hint as tooltip text. A user-provided view retains its own delegate and owns those fields. |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | Automation name, help text, ID and heading level. |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | Native controls use ARIA names and descriptions. Headings carry levels. Tests use `data-testid`. When plain text needs a different spoken name, the host supplies [visually hidden text](https://www.w3.org/WAI/WCAG22/Techniques/css/C7) and hides only the visual copy from the accessibility tree. |

UIKit tracks Dynamic Type on plain and styled labels, button titles, text
fields, text areas and native text rows. An explicit size, line limit or row
height still constrains the content. Leave room for larger type. The iOS
example tests switching the content size category with the controls mounted.

The host and assistive technology decide when to speak hints. Use a native
button or `pressable` for an action. Naming a generic group does not make it
a keyboard control. Check text scaling, focus order and screen reader output
on each target as part of app testing.
