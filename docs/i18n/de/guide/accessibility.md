<!-- english: 89e3434de2fc -->
# Barrierefreiheit

Namen, Rollen und Kennungen für Bedienungshilfen und Tests.

Die [Leseliste](../../examples/counter/src/reading.rs) benutzt native Textfelder und Buttons. Der sichtbare Button darf kurz bleiben, während sein Name für Screenreader das Buch nennt.

%%code 1%%

Namen und Hinweise nehmen Literale und reaktive Closures. Der sichtbare Text sollte im Namen vorkommen, damit die Spracheingabe funktioniert. Eine Überschrift bekommt eine Ebene von 1 bis 6. Test-IDs sollten stabil sein, nicht übersetzt werden und keine Nutzerdaten enthalten. Sie sind unabhängig vom vorgelesenen Namen. Eine feste Beschreibung braucht kein Abonnement, und eine geänderte benutzt das eingehängte Steuerelement weiter. In Rust-Tests nimmst du `renderer.with_test_id("save-book")` und siehst dir `accessibility()` des Steuerelements an.

| Host | Natives Verhalten |
| --- | --- |
| [UIKit](https://developer.apple.com/documentation/uikit/uiaccessibility) und [AppKit](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol) | Label, Hinweis oder Hilfe und Kennung. UIKit setzt das Merkmal für Überschriften, AppKit ab macOS 26 die entsprechende Rolle. |
| [Android](https://developer.android.com/guide/topics/ui/accessibility/principles) | Der native Knoten behält Klasse und Aktionen. Eingabefelder behalten ihren Wert und benutzen den vorgelesenen Hinweis als Namen. Steuerelemente des Kits geben die Test-ID als Ressourcennamen des Knotens und den Hinweis als Tooltip-Text aus. Eine eigene View behält ihren Delegate und bestimmt diese Felder selbst. |
| [WinUI](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.automation.automationproperties) | Automation-Name, Hilfetext, ID und Überschriftenebene. |
| [Web](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-label) | Native Steuerelemente benutzen ARIA-Namen und -Beschreibungen. Überschriften haben Ebenen, Tests benutzen `data-testid`. Soll reiner Text anders vorgelesen werden, liefert der Host [visuell verborgenen Text](https://www.w3.org/WAI/WCAG22/Techniques/css/C7) und blendet nur die sichtbare Kopie aus dem Accessibility-Baum aus. |

UIKit folgt Dynamic Type bei einfachen und gestalteten Labels, Button-Titeln, Textfeldern, Textbereichen und nativen Textzeilen. Eine explizite Größe, Zeilengrenze oder Zeilenhöhe schränkt den Inhalt trotzdem ein. Lass also Platz für größere Schrift. Das iOS-Beispiel testet, was passiert, wenn sich die Schriftgröße bei eingehängten Steuerelementen ändert.

Wann Hinweise vorgelesen werden, entscheiden Host und Bedienungshilfe. Für eine Aktion nimmst du einen nativen Button. Gibst du einer beliebigen Gruppe einen Namen, wird sie dadurch noch nicht per Tastatur bedienbar. Prüf auf jeder Plattform Textskalierung, Fokusreihenfolge und Screenreader-Ausgabe, wenn du deine App testest.
