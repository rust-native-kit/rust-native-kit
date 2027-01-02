<!-- english: aec823f59458 -->
# Navigation

Stacks, Tabs, Links und eigene Fenster.

## Tab-Leiste verdecken oder behalten

Ein Detail verdeckt auf jeder Plattform Tab-Leiste und Kopfzeile. Soll die Tab-Leiste sichtbar bleiben, schaltest du das Shell-Routing ein, für die ganze App oder für ein einzelnes Detail.

%%code 1%%

Über einem verdeckenden Detail verdeckt auch jedes weitere. Auf dem iPad bleibt die Tab-Leiste stehen, sie sitzt dort oben.

## Aktionen in der Toolbar

`toolbar_button(asset, label)` ist ein beschriftetes Icon mit einer Aktionsfläche von standardmäßig 44 Punkten. Der iOS-Adapter erzeugt einen System-Button, mit Glaseffekt, wo UIKit ihn unterstützt. Die anderen Hosts nehmen dein Vorlagenbild. `back_button` zeigt unter iOS den Zurück-Pfeil und reagiert unter Android auf die Zurück-Aktion des Systems, solange er eingehängt ist. Verbinde ihn mit deinem vorhandenen Navigator.

%%code 2%%

`toolbar_action("Save")` ist die Hauptaktion der Leiste als Text. Unter iOS ist das ein hervorgehobener System-Button, mit Glaseffekt, wo das System ihn hat. Die anderen Hosts zeichnen einen gefüllten Button. Die Farbe seiner Fläche setzt du mit `.tint(color)`.

%%code 3%%

Mit `.ios_symbol("gearshape")` bevorzugst du unter iOS ein Systemsymbol, mit `.foreground(color)` färbst du ein Icon. `bar_material(active, background)` ist eine nicht interaktive Ebene für eine scrollende Kopfzeile. Unter iOS besteht sie aus dünnem Material, auf anderen Hosts aus deiner Farbe. Seitenstruktur, Drawer und Präsentation bestimmst du in der App.

## Übergänge

Wählst du nichts aus, spielt jede Plattform ihren eigenen Übergang.

| Plattform | Ein Detail öffnen |
| --- | --- |
| iOS | Schiebt von der Seite herein, zurück geht es mit dem Wischen vom Rand |
| Android | Die Animation, die das Gerät zwischen zwei Activities spielt |
| Windows | Schiebt ein Stück nach oben und blendet dabei ein |
| macOS, Web | Zeigt die nächste Seite sofort |

Wählst du einen Übergang, sieht die Bewegung überall gleich aus. Beim Zurückgehen läuft sie rückwärts.

%%code 4%%

Fertig gibt es `slide`, `slide_up`, `fade`, `zoom`, `none` und `platform`. In `enter` beschreibst du, wo die neue Seite beginnt, in `exit`, wo die darunter landet. Offsets sind Bruchteile der Seite, `offset(0.0, 1.0)` ist also eine volle Höhe weiter unten. Unter iOS läuft der gewählte Übergang beim Wischen vom Rand rückwärts unter dem Finger mit.

## Ein eigener Zurück-Button

Mit `rust_native::system_back` leitest du die Zurück-Aktion des Android-Systems an denselben Handler wie einen sichtbaren Button auf der aktiven Seite. Der Button behält sein eigenes Aussehen und sein Label für Screenreader.

%%code 5%%

Hat ein Eingabefeld die Tastatur offen, teste die erste Zurück-Aktion bei sichtbarer Tastatur und die nächste, wenn sie geschlossen ist. Ein einzelnes Zurück darf nie zwei Seiten auf einmal schließen. Siehe [Prüfungen für Screen-Übergänge](../transition-testing).

## Stacks, Tabs und Links

Das [Kapitel-Beispiel](../../examples/counter/src/chapters.rs) teilt ein Menü-Handle zwischen gewöhnlichen Buttons. Einen Tab kann auch eine eigene Seitenleiste oder ein Tastaturbefehl auswählen.

%%code 6%%

- Nimm `pages.fill()` in einem Overlay oder `pages.fill_width().grow(1)` in einer Spalte mit begrenzter Höhe. Wurzel-Stacks, Overlays und Scroll-Views füllen die Seite standardmäßig. Mit `.intrinsic()` zentrierst du einen Container in seiner passenden Größe. Ein einzelnes Label oder ein Button behält seine natürliche Größe. Siehe das [Beispiel mit veränderlichen Seiten](../../scripts/layout/README.md#fill-the-active-page-after-a-resize).
- Für einen einzelnen Stack nimmst du `navigation_stack(home())`, für unabhängige Stacks `tabs().tab(key, screen).initial(key)`. Deklarier die Tabs, bevor du `.handle()` aufrufst. Das Handle ist kopierbar, `.selected()` und `.is_selected(key)` sind reaktiv.
- Seitenwechsel sind standardmäßig animiert. `.animated(false)` an `navigation_stack`, `tabs` oder `tab_scaffold` schaltet alle Übergänge aus. Die Bewegung entfällt auch, wenn das System reduzierte Bewegung verlangt.
- Das Tab-Scaffold unter iOS benutzt Navigation Controller von UIKit. Eingebettete iOS-Stacks benutzen einen Core-Animation-Übergang, der auf ihre eigenen Grenzen beschränkt ist. Android benutzt native Schiebe- und Blendübergänge innerhalb der aktuellen Activity. Beim ersten Einhängen, beim Wiederherstellen des Verlaufs und beim erneuten Verbinden eines Hosts werden keine Übergänge wiederholt. Die Einstellung des Hosts für reduzierte Bewegung hat Vorrang.
- Ein Tab wird gebaut, wenn man ihn zum ersten Mal auswählt. Ein verborgener Screen behält Zustand, native Steuerelemente, Scrollposition und Verlauf, kann aber keine Buttons auslösen, Gesten abschließen oder navigieren. Seine Lebensdauer endet erst beim Entfernen. Ein Tab-Wechsel allein bricht also keine Hintergrund-Tasks ab.
- `nav.push(screen)`, `nav.replace(screen)` und `nav.reset(screen)` gelten für den aktuellen Tab. Zurück an der Wurzel eines Tabs wählt nie den vorherigen Tab aus. In einem verschachtelten Stack kann es zum umgebenden Detail zurückführen. Gib Anfragen aus einer Aktion zurück, ruf `.send()` auf oder warte mit await auf ein typisiertes Ergebnis. `nav.finish(value)` liefert einen Wert, `nav.back()` bricht ab. In einen Besitzer, den es nicht mehr gibt, kann ein Callback nicht schreiben.
- `.dismissible(false)` verhindert, dass das System ein Detail schließt. Eine explizite Aktion darf weiterhin `.back()` aufrufen. Ein System-Callback gehört zu seinem ursprünglichen Detail und kann kein anderes schließen. `Runtime::system_back()` liefert false, wenn sich das OS um Zurück kümmern soll.
- UIKit unterstützt an einem Detail die interaktive Geste vom führenden Rand. AppKit, WinUI und das DOM reagieren innerhalb ihres Fensters oder Mounts auf Escape, WinUI zusätzlich auf Go Back und B am Gamepad. Android registriert sich ab API 33 beim Dispatcher des Systems.
- Ab Android 14 kann die Zurück-Geste des Systems von beiden Rändern aus die erhaltene Seite aufdecken. Hat die vorherige Seite schon eine Größe, benutzt die Vorschau ein natives Overlay. Ein Deep Link kann eine noch nicht gemessene Seite erzeugen, dann schiebt sich nur der ausgehende Inhalt weg. Brichst du ab, bleiben Entwurf, Fokus und Route. Ein Tastendruck oder abgeschaltete Animation führt den Wechsel direkt aus. Teste das mit dem Debug-APK auf einem Emulator mit Gestennavigation und eingeschalteten Animationen: `python3 examples/counter/hosts/android/check.py emulator-5554 --predictive`.
- Benutzt eine eigene Activity noch den früheren Plattform-Callback, kann sie ihn an `android::system_back(env, key)` weitergeben und bei false die Oberklasse aufrufen.
- Den von Rust verwalteten Host startest du unter macOS mit `--chapters`, unter iOS mit `-chapters`, unter Windows mit `--rust --chapters`, unter Android mit `--es screen chapters` und im Web mit `#chapters`. Präsentations-Hooks brauchen native Views, die Rust verwaltet.
- Tabs im Web lassen URL und Browserverlauf in Ruhe, außer ihr Besitzer ruft `.browser_history(...)` oder das tiefer liegende `web::bind_history` auf. Die [Demo mit verlinkten Seiten](../../examples/counter/src/links.rs) benutzt dieselben erhaltenen Stacks und Screen-Typen.

### Einen verlinkten Screen öffnen

Öffentliche Tab-Wurzeln bekommen eindeutige Pfade in der App. Andere bleiben mit `.tab(...)` privat. Löse jedes Detail explizit auf, und prüf dabei, ob der Nutzer es sehen darf.

%%code 7%%

- Ruf `menu.open_path(path)` aus einer Aktion oder nach dem Einhängen der Gruppe auf. True bedeutet, dass die Anfrage angenommen wurde. Den tatsächlich erreichten Pfad beobachtest du mit `menu.visit()` in einem Effekt. Bei externem Verlauf oder einem Startlink nimmst du `menu.restore_path(path)`. Bei einem geschlossenen Besitzer, einem blockierten Übergang oder einem unbekannten Pfad kommt false zurück.
- Übergib einen dekodierten absoluten Pfad der App mit höchstens 4.096 Byte. Kodierte Trennzeichen werden abgelehnt. Leere Segmente, Punkt-Segmente, Leerraum, Steuerzeichen, Backslashes, Prozentzeichen, Queries und Fragmente sind im dekodierten Pfad ungültig. Native und Web-Helfer benutzen denselben Dekodierer.
- In einer neuen nativen App ergänzt du `schemes = ["notes"]` unter `[package.metadata.rnkit.app]`. Ruf beim Aufbau des besitzenden Screens `menu.bind_url("notes", "open")` auf, dann wird `notes://open/diary/42` angenommen. Jeder Link gilt für das Fenster, das ihn empfängt. Registrier das Schema und prüf den Zugriff des Nutzers im Resolver, denn ein Schema allein erteilt keine Berechtigung.
- Für eigene Behandlung gibt es `on_open_url`. `link_path(url, "notes", "open")` prüft das vollständige Schema und den ASCII-Host, lehnt Ports und Zugangsdaten ab und dekodiert einen absoluten Pfad. Kaltstart, laufende Apps, doppelte Links, abgelehnte Pfade, erhaltene Tabs und Zurück decken das [Host-Beispiel und seine Tests](../../scripts/links/README.md) ab.
- In neu erzeugten Projekten geben die [iOS-Szene](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/urlcontexts), der [AppKit-Delegate](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:)) und die [Android-Activity](https://developer.android.com/guide/components/activities/tasks-and-back-stack) eingehende Adressen weiter. Android benutzt `singleTop`, damit die oberste Activity einen weiteren Intent empfangen kann. Windows unterstützt die [Protokollaktivierung](https://learn.microsoft.com/en-us/windows/apps/develop/launch/handle-uri-activation) und eine URL als einzelnes Argument des Programms. Eine laufende Instanz bekommt die [umgeleitete Aktivierung](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/applifecycle/applifecycle-single-instance). Nicht paketierte Apps brauchen trotzdem einen Installer, der das Protokoll registriert. Vorhandener Host-Code gehört dir. Übernimm beim Umstieg die passenden Handler aus einem frischen Projekt.
- Mit `.page(parent_path, parent()).page(path, detail())` hat ein Einstieg von außen auf jeder Ebene ein Ziel für Zurück. Vorhandene Anfangsstücke behalten ihre Views und Eingaben. Öffnest du den sichtbaren Pfad noch einmal, entsteht kein Duplikat. Für normale Navigation nimmst du `nav.push(entry()).path("/diary/42")` mit demselben Resolver. Seiten ohne registrierten Pfad ändern die URL nicht.
- Setz `.browser_history(...)` nach den Tab- und Link-Deklarationen an eine einzige öffentliche Gruppe pro Dokument. Das verbindet die Entwicklungs-VM im Web genauso wie die veröffentlichte Website. Native Plattformen behalten ihr übliches Zurück. In einer bestehenden Web-App mit `web::bind_history` benutzt du nur eine der beiden APIs.
- Bei `BrowserHistory::SingleEntry` bleibt die ganze Gruppe im aktuellen Browsereintrag. Zurück im Browser kann dann auch aus einem Detail heraus die App verlassen, Zurück in der App folgt ihrem eigenen Stack. `BrowserHistory::Details` zeichnet neue Details mit [pushState](https://developer.mozilla.org/en-US/docs/Web/API/History/pushState) auf. Tab-Wechsel benutzen [replaceState](https://developer.mozilla.org/en-US/docs/Web/API/History/replaceState), ein früherer Eintrag kann also trotzdem einen anderen Tab öffnen. Beim Wiederherstellen über [popstate](https://developer.mozilla.org/en-US/docs/Web/API/Window/popstate_event) entstehen keine neuen Einträge.
- `BrowserAddress::Fragment` funktioniert mit statischem Hosting, auch in einem Unterverzeichnis. Probier in der Zähler-Demo `/?history=single#/diary/42` aus. Bei `BrowserAddress::Path` muss der Server für öffentliche Routen `index.html` liefern und Assets unter ihren ursprünglichen Pfaden. Die Routing-Vorlage setzt `base_path = "/"` unter `[package.metadata.rnkit.web]` in Cargo.toml. Daraus entsteht ein einzelnes `<base>` im erzeugten HTML, damit verschachtelte Links dasselbe Wasm und dieselben Bilder laden. Liegt eine statische Website unter `/notes/`, nimmst du Fragment-Adressen mit `base_path = "/notes/"`. Die Einstellung sagt nur, wo Assets liegen; Routennamen bekommen kein Präfix. Die lokale Vorschau der CLI versteht Dokumentpfade ohne Endung. Probier dort `/diary/42?history=details&address=path`. Neuladen baut den Screen wieder auf. Ungespeicherte Daten sicherst du selbst.

### Unabhängige Fenster

Ruf `open_window(screen)` in einem Eingabe-Callback auf. Ein Fenster hat seine eigenen Modelle, seine eigene Navigation und Eingabe und wird für sich abgebaut. Willst du ein bestimmtes Objekt teilen, übergib es dem Ziel explizit. Das schwache Handle behältst du nur, wenn du das neue Fenster später fokussieren oder schließen willst.

%%code 8%%

- Das kürzere `.on_press(|| open_window(notes()))` führt die Aktion aus und verwirft ihr Ergebnis. Willst du auf einen Fehler reagieren, nimm `.send()`. Für einen externen Callback hältst du beim Aufbau `navigation()` fest und rufst auf dem UI-Thread `nav.open_window(notes()).send()` auf. Ist die Quelle entfernt, verborgen oder gerade im Übergang, bekommt sie `WindowError::Inactive`. Eine wiederverwendete Zelle prüft außerdem, ob ihr Screen noch lebt.
- `WindowHandle::is_open()` folgt der nativen Meldung des Hosts, dass das Fenster geschlossen wurde. `focus()` und `close()` sagen, ob der Host die Anfrage angenommen hat. Ein geschlossenes Handle lässt sich nicht für ein anderes Fenster wiederverwenden. Die Größe ist ein Wunsch in logischen Einheiten, den Fenstermanager anpassen können.
- Bei einem [Desktop-Fenster](../start/settings.md#desktop-launch-size) hängst du `.min_size(w, h)`, `.max_size(w, h)` oder `.resizable(false)` an. Jedes Fenster beginnt mit seinen eigenen Regeln. Null oder widersprüchliche Maße ergeben `InvalidOptions`. Der Browser kann eine Anfangsgröße anfordern. Grenzen für das Ändern der Größe führen bei einem Browser-Popup oder einem Windows-Host, der nur Größen kennt, zu `Unsupported`.
- Unabhängige Fenster unterstützen die eigenständige AppKit-App und neue WinUI-Projekte. Das erste Fenster darf zuerst geschlossen werden. Aktualisierst du einen Windows-Host, ändere `Program.cs` und `entry.rs` zusammen. Ein eigener Host kann vor dem Einhängen mit `Runtime::set_window_opener` eine Factory installieren. Sie hält ein `WindowLease`, bis das Schließen nativ gemeldet wird.
- Der Browser-Host ruft im Eingabe-Event [window.open](https://developer.mozilla.org/en-US/docs/Web/API/Window/open) auf. Ein blockiertes Popup ergibt `Denied`. Untergeordnete Fenster teilen das ursprüngliche Modul und enden mit ihm. Den Browserverlauf kann nur das Hauptdokument binden. Für eine weitere, unabhängige Sitzung der App navigierst du in einem eigenen Dokument zu einem öffentlichen Link.
- Die erzeugten Hosts für UIKit mit einer Szene und Android mit einer Activity liefern `Unsupported`. Wie der Ersatz aussieht, entscheidet die App. Siehe das [Mehrfenster-Beispiel mit Plattformtests](../../scripts/multiwindow/README.md).
