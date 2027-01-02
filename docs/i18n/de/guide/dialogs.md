<!-- english: e0705ac2bed7 -->
# Dialoge und Sheets

Modale Screens, die ein typisiertes Ergebnis liefern.

Das [Paletten-Beispiel](../../examples/counter/src/dialogs.rs) öffnet denselben Rust-Screen auf zwei Arten. `navigation()` gehört zu dem Screen, der es aufgerufen hat. Ein Kind kann mit `finish` einen eigenen Wert zurückgeben oder mit `back` abbrechen. Schließt sich die Auswahl, sind die Steuerelemente dahinter samt Zustand noch eingehängt.

%%code 1%%

- Nimm `modal(picker())` für einen Dialog und `sheet(picker())` für ein Sheet. Übergibst du den Screen direkt, gilt der Standard der Plattform. `.dismissible(false)` sperrt Tipps daneben, das Abbrechen durch das System und entsprechende Gesten. Ein Button darin darf weiterhin `back()` oder `finish(value)` aufrufen.
- Gib eine Anfrage aus einer Aktion zurück, ruf explizit `.send()` auf oder nimm in einem lokalen Future `nav.present(picker()).await`. Das Warten liefert `Result<Option<T>, NavigationError>`. Beim Abbrechen kommt `Ok(None)` zurück. Ist der Ausgangspunkt ungültig oder schon eine Anfrage offen, bekommst du `Err(NavigationError::Unavailable)`. Das Ergebnis darf nur eine Stelle abnehmen, `.on_result(...).await` kompiliert nicht.
- UIKit benutzt ein Page- oder Form-Sheet. AppKit hängt ein Panel an das Elternfenster. WinUI benutzt den ContentDialog des Fensters und behält bei verschachtelten Präsentationen den vorherigen Inhalt. Im Web regelt der Browser die Fokusgrenze mit einem nativen Dialog.
- Android benutzt standardmäßig einen Plattform-Dialog, der bei Sheets unten sitzt. Für ein natives, ziehbares Material-Sheet schaltest du das Kit-Feature `android-material` ein. RNKit ergänzt dann über die Android-Erweiterung `com.google.android.material:material:1.13.0`. Eigenständige Hosts müssen diese Abhängigkeit selbst aufnehmen. Verkleinerst du das APK, behalte das Material-Theme und die Klassen, auf die JNI verweist. Der Kotlin-Host zum Vergleich kann `bottomSheet` und `dragHandle` liefern. Siehe das [Debug-Beispiel](../../examples/counter/hosts/android/src/debug/java/dev/rnkit/CounterSheets.kt). Das Release-Beispiel benutzt die Version der Plattform.

## Größe und Fläche eines mobilen Sheets

Die Werte setzt du an der Platzierung, bevor du das Sheet zeigst. Dieses Beispiel öffnet unter iOS ein Sheet mit 320 Punkten, unter Android mit 320 dp. Auf kleinen Bildschirmen ist die Höhe auf 80 % des verfügbaren Platzes begrenzt. Höherer Inhalt kann scrollen.

%%code 2%%

| Option | Wirkung |
| --- | --- |
| `.height(320)` oder `.height(SheetHeight::Points(320))` | Fordert eine feste logische Höhe an, Titel und Griff eingeschlossen. |
| `.height(SheetHeight::Percent(60))` | Fordert 60 % der verfügbaren Höhe an. Prozentwerte werden auf 1–100 begrenzt. |
| `.height(SheetHeight::Content)` | Misst die Kinder, während sie sich ändern. |
| `.max_height(420)` | Deckelt jede angeforderte Größe. Ist nur ein Deckel gesetzt, wird zuerst der Inhalt gemessen. |
| `.max_width(420)` | Hält das Sheet in einem breiten Fenster so schmal, etwa auf einem quer gehaltenen Telefon oder einem Tablet. Es steht dann unten in der Mitte. Ohne die Angabe hört Android bei 560 dp auf, unter iOS entscheidet das System. |
| `.background(color)` | Färbt die native Fläche, auch hinter dem Griff. |
| `.radius(26)` | Fordert einen Eckenradius in logischen Einheiten an. Lass das unter iOS weg, damit die unteren Ecken weiter zum Gerät passen. |
| `.grabber(false)` | Verbirgt den Griff. Willst du auch das Wegziehen sperren, setz zusätzlich `.dismissible(false)`. |
| `.floating_grabber(tint)` | Hält bei einem mobilen Sheet mit Größenangabe einen gefärbten Griff über dem scrollenden Inhalt fest. |

Soll eine Liste unter einem festen Griff durchscrollen, nimm `.floating_grabber(Color::rgb(28, 27, 26))` statt `.grabber(true)`. Setz `.background(...)` auf die Farbe der Liste und wähl für den Griff genug Kontrast. Ein Sheet mit Größenangabe bringt die vertikale Scroll-View und den Platz für den Griff schon mit. Gib ihm die Zeilen direkt. Mit einer weiteren Scroll-View streiten sich sonst zwei Container um dieselbe Geste.

Unten laufen die Zeilen hinter der Systemleiste weiter, und die letzte hält darüber an. Ändert der Inhalt seine Höhe, zieht ein Sheet, das seinen Inhalt misst, mit.

Unter iOS geht der obere Rand mit einer maskierten Unschärfe in den Hintergrund des Sheets über. Ein Titel bekommt eine eigene Kopfzeile. Android folgt Material: Der gefärbte Griff hat eine eigene deckende Zeile, und der Inhalt scrollt darunter. Ein Sheet ohne Größenangabe benutzt den normalen sichtbaren Griff. Es gilt der letzte Aufruf von `.grabber(...)` oder `.floating_grabber(...)`.

Mit `android-material` reicht das Sheet von Rand zu Rand. Es steigt in voller Höhe mit der Tastatur und wird erst kürzer, wenn es sonst die Statusleiste erreichen würde. Prozentwerte lassen die Tastatur außer Acht. Das Sheet schiebt sich ohne Überblenden hinein und hinaus, und die Abdunklung folgt seiner Position.

Ein einfaches `sheet(picker())` lässt jeder Plattform ihre Standardpräsentation. Eigene Höhen brauchen iOS 16 oder neuer, unter iOS 15 bleibt es bei den Systemgrößen Medium und Large. Der Plattform-Dialog von Android kann einen Griff zeigen, die Ziehgesten bringt Material mit. Desktop-Hosts behalten ihr natives modales Verhalten. Auf dem Desktop kann eine App auch ein Overlay im Fenster benutzen.

Bevor du Sheets mit Einstellungen oder Schriften in Eingabefeldern benutzt, bau den nativen Host neu. Für ein OTA-Update erhöhst du die verlangte Host-API der App und zielst auf den neuen Store-Build. Ältere Hosts verstehen die neuen Einstellungen nicht.

## Drawer

Binde Menü und Seite an einen gemeinsamen Boolean. Beide bleiben eingehängt, wenn sich das Menü schließt. Die Seite behält also Scrollposition und lokalen Zustand.

%%code 3%%

Auf dem Desktop sind die Standardcontainer `NSSplitViewController` von AppKit und `SplitView` von WinUI. Sie bestimmen die Breite des Bereichs, außer du setzt `.width(300)`. Unter iOS schiebt sich der Seiteninhalt weg und gibt das Menü frei. Ein Drawer über den ganzen Bildschirm zieht einfarbige Hintergründe unter die Systemleisten und hält Steuerelemente in der Safe Area. Unter Android schiebt sich das Menü über die Seite, und Zurück schließt es.

Mit `.mode(DrawerMode::Reveal)` oder `.mode(DrawerMode::Overlay)` legst du das Verhalten für alle Plattformen fest. Bei Reveal kann mit `.rail_width(64)` ein Streifen stehen bleiben, bei Overlay setzt du mit `.scrim(color)` die Farbe der Abdunklung. `.edge_width(24)` begrenzt das Wischen zum Öffnen, `.swipe_enabled(false)` schaltet das Ziehen ab. `.on_open_change(...)` meldet, wenn jemand den Drawer bedient. Schreibst du selbst in den gebundenen Zustand, wird es nicht aufgerufen.

Bevor du einen Drawer über OTA verteilst, bau den nativen Host neu und erhöh die verlangte Host-API der App.
