<!-- english: 97c9ed744c7d -->
# Layout

Zeilen, Spalten, Größen, Abstände, Ebenen und Inhalt, der kommt und geht.

Die ersten beiden Zeilen benutzen das normale Aussehen der System-Buttons. Die dritte gibt demselben nativen Button eine Füllfarbe, eine Titelfarbe und einen Eckenradius. Um Eingabe und Fokus kümmert sich weiterhin die Plattform. Das Beispiel benutzt überall dieselben Constraints. Die tatsächlich gezeichnete Fläche eines Standard-Steuerelements kann kleiner sein als sein Layout-Rechteck.

Abstände zwischen Geschwistern setzt du mit `.gap()`, den gleichmäßigen Innenabstand eines Stacks mit `.padding()` und Untergrenzen mit `.min_width()` oder `.min_height()`. Längen sind ganze logische Einheiten (pt, dp, DIP oder CSS px). Text misst und platziert der jeweilige Host. Gibst du keine Größe an, gilt die intrinsische Größe des Hosts, und mobile Buttons behalten ihre Mindestfläche für Berührungen. Stacks zentrieren ihre Kinder standardmäßig auf der Querachse. Für übrigen Platz auf der Hauptachse gibst du den Kindern Gewichte.

## Grenzen von Fenster und Seite

Eine Wurzel aus Zeile, Spalte, Overlay oder Scroll-View bekommt vom Host den verfügbaren Platz des Fensters oder der Seite. Feste Maße und ein explizites `.viewport(width, height)` beim Scrollen haben Vorrang. Mit `.intrinsic()` bleibt ein Wurzel-Container so groß wie sein Inhalt. Verschachtelte Stacks und einzelne Steuerelemente behalten ihre normale Größe.

%%code 1%%

Der Inhalt eines Bildschirms hält von selbst Abstand zu Uhr, Home-Anzeige und Aussparungen, und der Hintergrund reicht bis an die Ränder. Der Inhalt oben hält auf jeder Seite mindestens 16 logische Einheiten Abstand, und ein unterer Inset von 34 Punkten ergibt 34 Punkte Padding. Setz `.edge_to_edge()` an den äußeren Container, um den ganzen Bildschirm zu füllen, etwa mit einer Karte oder einem Foto. In einem `stack!` reichen die Ebenen mit `.fill()` bis an die Ränder, und der Inhalt jeder Ebene bleibt in der Safe Area.

Willst du die Ränder selbst bestimmen, setz `.safe_area()` an eine Zeile, Spalte oder ein Overlay, oder wähl einzelne Kanten mit `.safe_top()`, `.safe_bottom()` und `.safe_horizontal()`. Ein Bildschirm, der mit einer davon beginnt oder `environment().safe_area()` liest, bekommt kein automatisches Padding. Auf jedem Weg durch den View-Baum darf eine Kante nur einmal vorkommen. Eingebettete Hosts und native Präsentationen reservieren den Platz manchmal schon selbst. Android vor API 30 passt Fenster weiterhin selbst an die Systemleisten an.

Die Bildschirmtastatur folgt einer eigenen Regel, unabhängig von den Safe Areas. Soll die Seite beim Tippen ihre volle Höhe behalten, setz [`.keyboard_overlay(|| true)`](text-input.md#the-keyboard-on-a-phone) an den Wurzel-Stack.

Ändert sich die Fenstergröße, misst und platziert der Host dieselben Views neu. Für einen vertikalen Scrollbereich mit Fußzeile nimmst du `scroll_view(col! { body, view().grow(1), footer }.fill())`. Die Spalte füllt einen kurzen Ausschnitt und scrollt, sobald der Inhalt mehr Platz braucht. Abstände änderst du mit einer reaktiven Eigenschaft; `switch_view` ist für Änderungen an der Struktur da. Nimmst du die Fenstermaße als Schlüssel eines Formulars, gehen bei jeder Größenänderung seine nativen Felder verloren.

### Gleiche Seitenbreite nach dem Neuladen

Die [Seite der Vorlage](../../tools/rnkit-build/templates/app/src/components/page.rs) hat auf jeder Seite 20 Einheiten Padding. Darin sorgt `.fill_width().max_width(480)` dafür, dass die Eltern-View die Breite schon beim ersten Layout-Durchgang festlegt. Ein Button mit `.fill_width().height(52)` folgt der Seite, wenn das Fenster größer oder kleiner wird. Das klappt auch in einem schmaleren Bereich.

Der erste Aufruf von `environment().width()` kann null liefern, solange der Host seine Größe noch nicht gemeldet hat. Ein festes `.width(...)`, das du in dem Moment berechnest, behält den Anfangswert. Dasselbe gilt für `.bind_width(...)` und `.bind_dimensions(...)`, wenn `rust_native::LIVE_SIZING` false ist, also auch für Screen-Code in der Entwicklungs- oder Update-VM. Direkte Builds für macOS, WinUI und den Browser unterstützen Größen, die sich laufend anpassen. Für eine Seite, die sich auf allen Hosts mitbewegt, nimm natives Füllen, Padding und Maximalgrößen.

### Ältere Projekte aktualisieren

In Projekten, die vor 0.1.7 erzeugt wurden, übernimmst du die [Konfiguration der Android-Activity](../../tools/rnkit-build/templates/hosts/android/src/main/AndroidManifest.xml), damit die Activity das Drehen übersteht. Ist der [Wurzel-Hintergrund unter iOS](../../tools/rnkit-build/templates/hosts/ios/App.swift) schon gesetzt, lass ihn so. Ein eigener [Web-Host](../../tools/rnkit-build/templates/hosts/web/index.html) braucht eine begrenzte Wurzel und `viewport-fit=cover`, damit Inhalt bis an den Rand reicht.

## Kinder

Mit `.fill()`, `.fill_width()` und `.fill_height()` streckst du eine View innerhalb einer begrenzten Eltern-View. Eine Ebene füllt den Platz innerhalb des Paddings der Eltern-View und ihrer eigenen Insets. In einer Spalte nimmst du `.fill_width()`, in einer Zeile `.fill_height()`. Mit `.grow(1)` teilst du die Hauptachse mit den Geschwistern. Eine später gesetzte Breite, Höhe oder Mindestgröße hebt das Füllen auf dieser Achse auf. Ein vorher gesetztes Minimum bleibt dagegen erhalten, wenn du Füllen ergänzt. Siehe [Füllen und feste Grenzen](../../scripts/layout/README.md#fill-and-fixed-bounds).

Die [Farbauswahl](../../examples/counter/src/swatches.rs) richtet eine Zeile mit `.align(Align::End)` unten aus. In einer Spalte folgen Start und End der Leserichtung. `.padding_x(8)`, `.padding_y(12)` und `.padding_edges(start, top, end, bottom)` funktionieren bei Stacks und Overlays. Für jede Kante gilt die letzte Zuweisung. Gemessen wird das Padding innerhalb des Rahmens.

Die [Lesevorschau](../../examples/counter/src/spacing.rs) ändert Abstände, gleichmäßiges Padding und Schriftgröße und behält dabei ihr natives Textfeld. Eine feste Länge braucht kein Abonnement. Ändert sich der Zustand, geht nur das betroffene Layout oder der betroffene Stil an den Host.

Alle drei Container nehmen festes oder reaktives Padding an. Binde mit `.padding(edge)` denselben Wert an alle Kanten, ändere mit `.padding_x(edge)` eine Achse, oder misch Werte mit `.padding_edges(edge, 6, move || edge.get() + 4, 10)`. Jede spätere Einstellung ersetzt die frühere an den betroffenen Kanten. Siehe das [Beispiel mit laufend angepassten Insets](../../scripts/layout/insets.rs).

%%code 2%%

`view()` erzeugt einen vertikalen Container. Die [Tests zum Aussehen](../../crates/rust-native-kit/tests/appearance.rs) prüfen dieses Muster mit einem reaktiven Hintergrund. Farbänderungen aktualisieren die vorhandene Fläche. Endet ein Batch wieder bei der ursprünglichen Farbe, wird nichts neu gezeichnet.

%%code 3%%

Der Browsertest prüft drei Viewport-Größen und Wurzelschriften von 16, 20 und 32 CSS-Pixeln. Unter macOS führt er außerdem den folgenden AppKit-Messbefehl aus und vergleicht bei der Standardschriftgröße alle 13 Ausrichtungsrechtecke. Für Mitte und Breite der Labels gilt eine Toleranz von einer halben Einheit. Zeilenhöhen, die von der Schrift abhängen, müssen in ihre Zeilen passen. Der Vergleich benutzt logische Rechtecke und misst keine Frame-Zeiten.

%%code 4%%

## Zeilen und Spalten mit Gewichten

%%code 5%%

Gib der Zeile eine begrenzte Breite oder der Spalte eine begrenzte Höhe. Elemente ohne Gewicht behalten ihre intrinsische oder explizite Größe. `spacer()` nimmt einen Anteil. Setz `.grow(weight)` als Letztes an ein direktes Kind einer Zeile oder Spalte. Null bedeutet kein Gewicht. Im zweiten Beispiel werden die übrigen 258 Einheiten in 86 und 172 geteilt. Ist der Platz knapp, können ein Minimum und native Constraints die Aufteilung verschieben. Für eine proportionale Verteilung gibst du auf der Hauptachse keine Länge an. Größen-Modifier an einer `#[component]` gelten für ihr Wurzel-Steuerelement und fügen keine Eltern-View ein.

Nativ stecken dahinter proportionale Auto-Layout-Constraints, Gewichte von Android LinearLayout, Spuren von WinUI Grid und CSS Flex. Einfache WinUI-Stacks benutzen weiterhin StackPanel. Starte das [Beispiel](../../examples/counter/src/shares.rs) mit `--shares` oder öffne im Web `#shares`. Der Adapter muss dazu passen: Bit 6 der Layout-Flags legt ein Gewicht in das Margins-Wort, Bit 7 kennzeichnet den Eltern-Stack.

## Bedingter Inhalt

%%code 6%%

Mit `when(condition, build)` zeigst oder verbirgst du eine View. Ohne `otherwise` bleibt die leere Region stehen, samt Abstand zu den Geschwistern.

Enthält die Region einen scrollenden Bereich, braucht sie eine Größe auf **beiden Achsen**. Dafür sorgen eine feste oder gebundene Länge, Füllen oder ein gewichteter Anteil der Eltern-View. Ein Minimum allein lässt den Inhalt weiter wachsen. Den so entstandenen Viewport gibt RNKit an den aktiven Zweig von `when` oder `switch_view` weiter; explizite Längen der Kinder und `.intrinsic()` bleiben erhalten. In diesem Beispiel bekommt nur der Scrollbereich die übrige Höhe.

%%code 7%%

Die gebundene Breite oben lässt den reservierten Platz auf Hosts mit laufender Größenanpassung verschwinden. Liest ein Host nur die Anfangsbreite, gehört die wechselnde Struktur in eine Region mit Schlüssel. Für große Datenmengen nimmst du `list`, das sichtbare Zeilen wiederverwendet.

Mit `switch_view` zeigst du die View zu einem Wert, etwa zur gewählten Seite oder zur ID eines Datensatzes.

%%code 8%%

Die Region ruft den Builder einmal mit dem aktuellen Wert auf. Bleibt der Wert gleich, behält sie dasselbe Kind, samt Eingabefeldern und lokalem Zustand. Ändert er sich, räumt sie das Kind weg und baut ein neues. Gemeinsamer Zustand wie der Entwurf oben gehört deshalb außerhalb des Builders. Beim Zurückwechseln entsteht frischer lokaler Zustand. Sollen mehrere Screens am Leben bleiben, nimm `tabs()`.

Die Runtime wertet die Selektoren der Eltern vor denen der Kinder und vor Schreibzugriffen aus. Kehrt ein Batch zum selben Schlüssel zurück, bleiben die Steuerelemente unberührt. Werte, die sich ohne Austausch ändern sollen, liest du in den Closures der Eigenschaften. Siehe [Regionen](../../examples/counter/src/regions.rs). Den Rust-Anteil allein misst `cargo run --release -p counter --example region_cost`.

## Überlappende Kinder

%%code 9%%

`stack!` legt das erste Kind nach hinten. Der native Container richtet sich in jeder Richtung nach dem größten Kind plus Padding, im Rahmen von Mindestgröße und verfügbarem Platz. Ohne Angabe wird zentriert. Eine gemeinsame Position setzt du mit `.align()`, für ein einzelnes Kind überschreibst du sie mit `.at()`. Komponenten geben die Platzierung an ihr erstes natives Steuerelement weiter, ohne einen Wrapper einzufügen. Für Fluss und Abstände nimmst du `row!` oder `col!`.

| Start | Mitte | Ende |
|---|---|---|
| TopStart | Top | TopEnd |
| Start | Center | End |
| BottomStart | Bottom | BottomEnd |

Start und Ende folgen der Leserichtung. Es gibt genau diese neun Positionen. Messen und Hit-Testing übernimmt die Plattform. Ein Kind kann trotzdem plattformtypisches Verhalten zeigen, etwa als deaktiviertes Steuerelement, mit eigener z-Position oder als native View, die Eingaben abfängt.

## Genaue Positionen in einem Stack

%%code 10%%

- Größe, Farbe und Event-Handler kommen vor den Ebenen-Modifiern. Das Ergebnis geht direkt in `stack!` oder in `.child()` an einem Overlay.
- `.inset().start(8).top(6).end(8).bottom(4)` reserviert Platz um ein Kind. Weggelassene Kanten sind null. Die ganzen logischen Längen zählen zur gemessenen Größe der Eltern-View. Für jede Kante gilt die letzte Zuweisung.
- `.offset(dx, dy)` verschiebt nach dem Ausrichten zusätzlich. Positives x geht nach rechts, positives y nach unten. Mehrere Offsets addieren sich. `.offset_by(move || (dx.get(), dy.get()))` bindet die Verschiebung an Zustand.
- `.position(x, y)` setzt die linke obere Ecke des Kindes an die linke obere Ecke des Inhaltsbereichs und addiert die Verschiebung. Der Ursprung enthält das Padding der Eltern-View und die Insets des Kindes. Auch in Layouts von rechts nach links bleibt er links. Beim Messen zählt weiterhin die unverschobene Größe des nativen Steuerelements, die Bewegung selbst ändert daran nichts. Plane genug Platz für den ganzen Bewegungsbereich ein. Was außerhalb der Eltern-View abgeschnitten wird oder Treffer annimmt, hängt vom Host ab.
- `.position_by(move || point.get())` nimmt eine Closure, die einen `Point` oder ein Koordinatenpaar liefert. Beide Achsen ändern sich gemeinsam. Koordinaten sind endliche `f32` mit Vorzeichen in logischen Einheiten; der Host darf sie auf sein Pixelraster runden. Nicht endliche Werte und Überläufe lösen beim Aufbau eine Panic aus. Gleiche Punkte werden nicht an den Host geschrieben.
- Das [Beispiel](../../examples/counter/src/overlay.rs) bewegt auf jeder Plattform einen Button, wenn man ihn auslöst. Im Browser zeigt er außerdem natives Pointer Capture an einem Steuerelement, das auch per Tastatur funktioniert. Eine eigene Fläche für alle Plattformen ist unter [Gesten](gestures.md) beschrieben. AppKit aktualisiert vorhandene Positions-Constraints, UIKit benutzt eine View-Transformation, Android und WinUI setzen eine Translation, der Browser benutzt CSS `translate`.

Das [Beispiel mit Überlappung](../../examples/counter/src/overlay.rs) legt zwei kleine Steuerelemente über einen großen Zurücksetzen-Button. Starte es mit AppKit über `cargo run --locked -p counter --example macos -- --layers`, häng `#layers` an die Web-URL des Zählers oder starte den iOS-Zähler mit `-layers`. Unter Android prüft `python3 examples/counter/hosts/android/check.py emulator-5554 --layers` mit installiertem Debug-APK alle drei Wege. Unter Windows startest du den Zähler mit `--layers --check` und noch einmal mit `--rust --layers --check`.

Für Adapter-Autoren: `Kind::Overlay` benutzt den Erzeugungs-Opcode 10. Für den Transport nimmst du `Command::wire_tag()`. Das obere Halbbyte ist 0 außerhalb eines Overlays, 1–9 bei logischer Ausrichtung, 10 für links oben oder 15 für ein Kind mit Insets. Code 15 fügt nach dem vorhandenen Layout-Wort und vor dem Platzhalter des Feldes das Ausrichtungsbyte und vier u16-Längen in Little Endian ein (Start, oben, Ende, unten). Opcode 11 schreibt x und y als f32 in Little Endian. Eigene Renderer müssen `set_translation` implementieren. Mit `..Default::default()` in `Layout`-Literalen bekommen `placement` und `insets` ihre Standardwerte. Bau die Befehls-Hosts für Android und Windows zusammen mit der Rust-Bibliothek neu. Die JNI-Methode zum Erzeugen ohne Batch nimmt ebenfalls ein Insets-Wort.

## Lange Titel und Bilder

Das [Profil](../../examples/counter/src/profile.rs) hält in einer Zeile von 268 Einheiten einen Avatar mit 40 und eine Aktion mit 64 Einheiten. Mit zwei Abständen von je 10 bleiben 144 Einheiten für den Titel. Der Text, den der Host darin zeichnet, kann schmaler sein. Der vollständige String bleibt am ursprünglichen Label.

%%code 11%%

Text bricht so oft um wie nötig. Mit `.lines(1)` bleibt er auf einer Zeile, mit `.ellipsis()` endet er mit Auslassungspunkten. Für vorhersehbare Umbrüche gibst du eine explizite Breite oder einen Anteil einer begrenzten Zeile an. Ein neuer `TextStyle` beginnt mit 17 logischen Einheiten, zentriert und in normaler Stärke. `.text_style(move || ...)` ändert mehrere Eigenschaften mit einem einzigen nativen Schreibzugriff. Schriftmaße, Skalierung und verfügbare Stärken hängen vom Host ab.

Text nimmt `.background`, `.padding`, `.radius` und `.border` direkt an, wie in `text("New").padding(6).radius(8).background(ACCENT)`. Auch eine durchscheinende Farbe geht: `.background(Color::WHITE.opacity(0.6))`.

Mit `.vertical_align(Align::Start)`, `Align::Center` oder `Align::End` platzierst du den Zeilenblock in einem hohen Label. So steht der Text bei `text("Title").dimensions(192, 64).vertical_align(Align::End)` unten. Davon unabhängig bestimmt `.text_align(TextAlign::Start)`, wo jede Zeile beginnt. Änderst du die Zeilengrenze, bleibt die explizite Höhe der Box. Ein laufend gebundener `TextStyle` kann beide Achsen ändern, ohne das Label neu einzuhängen. Messen und Zeichnen der Glyphen bleibt Sache des Hosts.

Das [Cover](../../examples/counter/src/covers.rs) fasst zwei gestaltete Labels zu einer barrierefreien Aktion zusammen. Container unterstützen einen linearen Verlauf mit zwei Farben, einen nach innen gezeichneten Rahmen und Elevation. Mit einem Rahmen von 2 und einem Padding von 16 beginnt der Inhalt 18 Einheiten innerhalb der Außenkante. Ein Schatten vergrößert weder das Layout noch die klickbare Fläche. Wie er gezeichnet und abgeschnitten wird, hängt von der Plattform ab.

%%code 12%%

Eine Verlaufs-Closure kann `None` liefern, dann wird der Hintergrund sichtbar. Solange ein Verlauf die Füllung verdeckt, wird die Closure des Hintergrunds nicht ausgewertet. Das Beispiel wechselt mit denselben Steuerelementen hin und her. Öffne im Web-Beispiel `#profile` oder `#covers`, um beide auszuprobieren.

## Eine Gruppe in ihrer Eltern-View begrenzen

Ein Formular, das schmalen Platz ausnutzt, auf einem breiten Desktop aber nicht weiterwächst, bekommt `.fill_width().max_width(380)`. Maximalmaße deckeln die vorgeschlagene Größe. Widersprechen sich beide, gewinnt ein explizites Minimum. `.aspect_ratio(3, 2)` beschreibt das Verhältnis von Breite zu Höhe. Leg eine Achse fest, wenn die andere ihr folgen soll. Sind beide fest, haben sie Vorrang.

%%code 13%%

`fit_box` benutzt das Rechteck, das die Eltern-View zuweist. Es skaliert den ganzen Entwurf gleichmäßig um die Mitte, samt Offsets und Text. Gib ihm einen begrenzten Bereich, etwa ein Overlay oder einen wachsenden Platz. Für sichtbare Bewegung, bei der die Layout-Box unverändert bleiben soll, nimmst du `.scale()`.

`.hit_test(false)` lässt Zeigereingaben durch den ganzen dekorativen Teilbaum hindurch. Der Hintergrund eines modalen Dialogs muss interaktiv bleiben, wenn er den Screen darunter sperren soll. Die vier Radien laufen im Uhrzeigersinn ab links oben. Die Argumente des Schattens sind Farbe, Unschärfe, horizontaler und vertikaler Versatz; positive Werte gehen nach rechts und unten. Kontinuierliche Ecken benutzen die Kurve des Hosts, wo es sie gibt, sonst normale Rundungen. Form und Beschneidung von Schatten hängen vom Compositor des Hosts ab. Beschneide möglichst nicht dieselbe Ebene, die einen äußeren Schatten zeichnet.

Für diese Optionen brauchst du die eingebauten nativen Renderer oder die VM-Brücke in Version 7. Der alte kompakte `encode`-Strom überträgt die zusätzlichen Layoutfelder, die einzelnen Eckenradien und eigene Schatten nicht.
