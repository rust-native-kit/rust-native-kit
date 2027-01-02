<!-- english: 8253f896debc -->
# Steuerelemente

Eingebaute Steuerelemente, Buttons mit Icons und ihr Aussehen.

## Wie ein Steuerelement ohne Gestaltung aussieht

Ein Steuerelement zeichnet nichts, was du nicht verlangt hast. `button("Save")` und `text_field()` sind auf jeder Plattform schlichter Text mit 17 Einheiten, ohne den Kasten, die Unterstreichung, das Padding oder die Farbe, die das jeweilige System ergänzen würde. Die Eingabe verarbeitet trotzdem das Steuerelement des Systems.

%%code 1%%

Ein Button mit Hintergrund, Rahmen, Verlauf oder Schatten bekommt 16 Einheiten Platz links und rechts vom Titel und 10 darüber und darunter. Ändern kannst du das mit `.padding(...)`, entfernen mit `.padding(0)`. Hat eine Seite eine genaue Größe, kommt dort nichts dazu.

Schalter, Slider und Fortschrittsbalken brauchen eine Form, damit man sie sieht. Sie ist auf allen Plattformen gleich, in neutralem Grau. Die Farbe änderst du mit `.tint(...)`.

iOS gibt die Proportionen seines Schalters vor. Dort kann er etwas schmaler oder niedriger als 44 × 24 sein.

## Native Auswahl und Picker

%%code 2%%

| | iOS | macOS | Android | Windows | Web |
| --- | --- | --- | --- | --- | --- |
| `checkbox` | `UIButton` mit dem Systemsymbol | `NSButton` | `CheckBox` | `CheckBox` | `input` |
| `radio` | `UIButton` mit dem Systemsymbol | `NSButton` | `RadioButton` | `RadioButton` | `input` |
| `select` | `UIButton` mit einem `UIMenu` | `NSPopUpButton` | `Spinner` | `ComboBox` | `select` |
| `date_picker`, `time_picker` | `UIDatePicker` | `NSDatePicker` | `Button` mit dem Systemdialog | `DatePicker`, `TimePicker` | `input` |

Das sind die Steuerelemente des jeweiligen Systems, ihre Form ist also unterschiedlich. Mit `.border`, `.radius`, `.background` und `.padding` bekommt ein Select oder Picker dein eigenes Aussehen. `.tint(...)` färbt den aktiven Teil, wo das System es zulässt. macOS bleibt bei Checkboxen bei seiner Akzentfarbe.

## Raster

Für einen kleinen Abschnitt einer Seite nimmst du ein Raster ohne Schlüssel. Ein Raster mit Schlüsseln hat seinen eigenen Viewport und baut nur angeforderte Zeilen. [Beide Beispiele](../../examples/counter/src/grid.rs) benutzen denselben Zellen-Renderer.

%%code 3%%

- Das Raster bestimmt die Maße der Zellen. Mach sie groß genug für die Mindestfläche, die das native Steuerelement für Berührungen braucht. Jeder Host misst die Zeilen und richtet eine unvollständige letzte Zeile am logischen Anfang aus.
- Raster mit Schlüsseln speichern Daten und einen Schlüsselindex für die ganze Sammlung. Über das Handle hängst du Elemente an, ersetzt sie oder scrollst zu einem Schlüssel. Mit `try_render` behandelst du ungültige Geometrie oder doppelte Schlüssel ohne Panic.
- `width`, `height`, `size` und `dimensions` fordern feste Maße an. Ein späteres `min_width` oder `min_height` stellt diese Achse wieder auf native Messung mit Untergrenze um. Die Einheiten sind logische pt, dp, DIP oder CSS px.

%%code 4%%

- `spinner()` ist die Ladeanzeige der Plattform: `UIActivityIndicatorView`, ein drehender `NSProgressIndicator`, unter Android eine unbestimmte `ProgressBar`, in WinUI ein `ProgressRing` und im Browser ein Ring aus CSS. Er dreht sich, solange er auf dem Bildschirm ist. Zeig ihn also mit `when`, während etwas lädt. `.large()` ist die größere der beiden Größen, `.tint(color)` die Farbe und `.label("Loading messages")` das, was ein Screenreader vorliest. AppKit zeichnet den Ring nur in der Systemfarbe.
- Die Strings für `switch`, `slider` und `progress` sind Labels für Screenreader. Sichtbare Beschriftungen ergänzt du selbst. Zahlenwerte sind ganzzahlige Stufen. Ein gebundener Änderungs-Handler übernimmt das Schreiben des Zustands. Lässt er ihn unverändert, ist die Eingabe abgelehnt, und das Steuerelement springt zurück. Interaktive Steuerelemente ohne Bindung bekommen ihren Startwert mit `initial`.
- `text_area` wird genauso bearbeitet wie `text_field`. Der scrollbare Viewport ist standardmäßig 240 × 112 groß. AppKit benutzt eine NSTextView in einer NSScrollView, UIKit eine UITextView, Android EditText, WinUI TextBox und das Web textarea. Text, den WinUI an Rust schickt, benutzt LF.
- Den Zähler startest du auf dem Desktop mit `--grid`, `--gallery`, `--levels` oder `--notes`. Unter iOS nimmst du einen einzelnen Bindestrich, unter Android den Namen des Screens und im Browser ein URL-Fragment. Virtuelle Raster brauchen unter Android und Windows den Weg über Rust-Steuerelemente.
- Bau die Hosts zusammen mit der Bibliothek neu. Das [Befehlsformat](../../crates/rnkit-renderer/src/commands.rs) benutzt Tag 15 vor der ID und einen erweiterten Opcode. Die Codes 16–18 erzeugen die drei Wert-Steuerelemente, 19 setzt den Wert, und 20 erzeugt das mehrzeilige Textfeld.

## Buttons mit Icons und anderem Inhalt

`button` nimmt einen Titel, ein Icon oder jede View, die kein eigenes Steuerelement enthält.

%%code 5%%

- `icon` ist ein Bild, bei dem nur die Form zählt. Ohne `.size(...)` ist es auf jeder Seite 24 Einheiten groß.
- Das `foreground` des Buttons färbt alle Texte und Icons darin. Hat ein Element ein eigenes `foreground`, behält es dieses. Dasselbe gilt für die Farben von `pressed`, `hovered`, `focused` und `disabled`.
- Screenreader lesen den Text im Button als dessen Namen vor. Einem Button ohne Text gibst du mit `.label("Save")` einen Namen.
- Ein Button mit Titel ist der normale Titel-Button der Plattform. Mit einer View darin ist es derselbe native Button, nur mit deinem Inhalt statt des Titels.

Auch eine ganze Karte kann ein Button sein:

%%code 6%%

- `.on_press` reagiert auf das native Auslösen, auch über Tastatur und Bedienungshilfen. Bewegt sich der Finger zum Scrollen, kann der gedrückte Zustand enden, ohne dass etwas ausgelöst wird. Deaktivieren kannst du den Button mit `.enabled(false)` oder `.enabled(move || can_open.get())`.
- `.on_interaction` ist optional und meldet einen `PressState`, wenn sich gedrückt, Hover oder Fokus ändert. Damit bewegst du beim Drücken etwas anderes mit. Die Aktion selbst bleibt in `.on_press`.
- Ein Button darf keinen anderen Button, kein Textfeld und keine Scroll-View enthalten. Sonst gibt es beim Einhängen eine Panic, auch über Komponentengrenzen hinweg. Für eine Karte mit eigenem Favoriten-Button legst du beide als Geschwister in `stack!`.
- AppKit und UIKit benutzen Unterklassen ihrer Buttons. Android benutzt ein klickbares, fokussierbares FrameLayout mit der Accessibility-Klasse eines Buttons, WinUI einen Button mit eigenem Content. Der Browser hängt ein `<button>` mit einem inaktiven Kind ein. Inhalt, Farben und Namen decken das [Beispiel](../../examples/counter/src/press.rs) und die [Laufzeittests](../../crates/rust-native-kit/tests/button_content.rs) ab.

Für Adapter-Autoren: `Kind::Pressable` ist ein Button mit Inhalt. Er benutzt den Erzeugungs-Opcode 14, und Bit 0 des Abstands schaltet Interaktionsmeldungen ein. Der Textbefehl aktualisiert den Namen für Screenreader und lässt das Kind unberührt.

## Eigenes Aussehen und Web-Stile

Gib `.background`, `.foreground` oder `.radius` einen Wert oder eine Closure, die Zustand liest, sofern das Steuerelement die Eigenschaft unterstützt. Der Radius wirkt auf einen explizit gesetzten Hintergrund. Eine gemeinsame Bindung aktualisiert die vorhandene Fläche und überspringt unveränderte Ergebnisse. Konstante Stile brauchen kein Abonnement. Siehe die [Tests zum Zeichnen](../../crates/rust-native-kit/tests/appearance.rs). Für plattformtypisches Verhalten nimmst du die Plattformoptionen. Direkte Hosts geben dir mit [with_native und bind_native](../native/index.md) auch das native Objekt.

Bei Views mit `SizeExt` spricht `.web(...)` das tatsächliche Element an. Auf anderen Zielen wird die Closure nur auf Typen geprüft, ihr Rumpf läuft nicht. Die statischen Aufrufe `.class`, `.attr` und `.css` hängen Klassen an, setzen ein vertrauenswürdiges String-Attribut oder eine Inline-CSS-Eigenschaft. Für eine einzelne bedingte Klasse gibt es `.class_if`, für ein String-Attribut `.attr_by` und für einen Inline-Stil, der Zustand folgt, `.css_by`. Gebundene Werte aktualisieren sich unabhängig voneinander. Jede Inline-Eigenschaft sollte nur von einer Stelle gesetzt werden, denn ein späteres natives Zeichnen kann sie erneut schreiben.

%%code 7%%

Gezeichnete Hintergründe, Vordergründe, Radien und Button-Rahmen nehmen CSS-Variablen an. Die Werte aus Rust sind der Rückfall. Diese Variablen vererben sich an Nachfahren. Begrenz sie auf den Zielselektor, oder setz eine Variable mit `initial` zurück, damit wieder der Rust-Wert gilt.

%%code 8%%
