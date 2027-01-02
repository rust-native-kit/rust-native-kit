<!-- english: 7b23fe194374 -->
# Themes und Fenstergröße

Wiederverwendbare Stile, helle und dunkle Farben und Layouts, die dem Fenster folgen.

Ein Stil ist eine Rust-Funktion. Die Regeln für Button-Zustände gelten pro Feld, mit absteigendem Vorrang: deaktiviert, gedrückt, Hover, Fokus. Lässt du ein Feld weg, gilt der nächste passende Wert und danach der Grundstil. Ein später gesetzter Grundwert überschreibt den Standard, ohne die Regeln zu entfernen. Hover gibt es nur mit Eingabegeräten, die es unterstützen. Ein deaktivierter Button sieht blass aus. Gibst du selbst `.disabled(...)` oder `.opacity(...)` an, gilt dein Aussehen.

%%code 1%%

`environment()` bezieht sich auf das aktuelle Fenster. In der Closure einer Eigenschaft liest du `width()`, `height()`, `size()`, `width_class()`, `safe_area()`, `scale()`, `text_scale()`, `appearance()`, `right_to_left()`, `reduce_motion()`, `active()` oder `locale()`. Die Breitenklassen sind Compact unter 600 logischen Einheiten, Medium unter 840 und Expanded ab 840. Liest eine Bindung nur die Klasse, überspringt sie Größenänderungen innerhalb dieser Klasse. Gemeint sind Schwellen für das Fenster, unabhängig von der Gerätefamilie und der Breite einzelner Steuerelemente.

Für faltbare Android-Displays schaltest du `rust-native-kit/android-folds` ein. Mit `window.fold()` oder `window.folds()` liest du den aktuellen Faltzustand und die Geometrie des Scharniers, getrennt von Fenstergröße und Safe-Area-Insets. Ein normales Display oder ein Host ohne Anbieter meldet keine Faltstellen. Siehe das [Beispiel für faltbare Displays mit Emulatorprüfung](../../scripts/folds/README.md).

## Wenn die App nicht mehr vorn ist

`active()` sagt, ob die App vorn ist, also gerade benutzt werden kann. Lies es in einem Effekt, um Arbeit anzuhalten und wieder aufzunehmen.

%%code 2%%

| Plattform | `active()` ist false, wenn |
| --- | --- |
| iOS | eine andere App oder der Home-Bildschirm die App verdeckt, der Bildschirm gesperrt wird oder der App-Umschalter oder ein System-Sheet offen ist |
| Android | die Activity pausiert: eine andere App oder Activity ist vorn, oder der Bildschirm ist aus |
| macOS | eine andere App vorn ist |
| Windows | ein Fenster eines anderen Programms vorn ist |
| Web | die Seite in einem Tab im Hintergrund oder in einem minimierten Fenster ist |

## Die Sprache des Nutzers

`locale()` ist die erste Sprache, die für das Gerät oder den Browser eingestellt ist.

%%code 3%%

`locale().tag()` ist die vollständige Kennung, zum Beispiel `ko-KR` oder `zh-Hant-TW`. `language()` ist `ko` und `region()` ist `Some("KR")`. Solange der Host keine andere Sprache meldet, ist es Englisch.

## Farben, die dem Fenster folgen

Farb-Tokens ohne weitere Angabe folgen dem Fenster. Mit `Theme::preference(state(|| None))` überschreibst du das Erscheinungsbild für eine Gruppe von Steuerelementen, die `theme.bind(ACCENT)` benutzen. Löschst du die Vorgabe, folgen sie wieder dem aktuellen System. Für Vorschauen ist `Theme::fixed(appearance)` praktisch. Siehe [tints](../../examples/counter/src/tints.rs) und [adaptive](../../examples/counter/src/adaptive.rs).

Native Beobachter starten beim ersten Gebrauch und werden mit eingebetteten Zeilen geteilt. Eigene Befehls-Hosts können über `Connections::open_in` oder `reconnect_in` eine `WindowSource` liefern. Ein gelöster Baum behält seine letzten Maße. Vor der ersten Meldung gelten Größe null, heller Modus und Skalierung eins. Systemsignale, die ein Host nicht beobachten kann, behalten ihren Standard.
