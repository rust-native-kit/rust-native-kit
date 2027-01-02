<!-- english: 241de859a852 -->
# Umstieg auf 0.4

Rust Native Kit 0.4 hält die nativen Projekte einer App aktuell und legt fest, welche Teile der API [kompatibel bleiben](./stability). Mit 0.3 kamen optionale [Netzwerk-Clients und Queries](../guide/networking) und das Inspektionsprotokoll 3 dazu. App, CLI, DevTools und gemeinsame UI-Crates müssen aus derselben Release-Linie stammen. Ein Projekt mit 0.3 kann bei seinen festgelegten Werkzeugen bleiben, bis du es neu bauen willst. Das Screen-Format ist weiterhin 7.

## Eine App von crates.io umstellen

Sichere Manifest und Lockfile in der Versionsverwaltung. Beende alle `rnkit dev`-Sitzungen der App, bevor du die CLI wechselst. Führ diese Befehle in dem Ordner aus, in dem das Workspace-Manifest der App liegt.

%%code 1%%

`rnkit upgrade` stellt die App um und dazu die Crates desselben Git-Repositorys, die sie über Pfade benutzt, samt dem Workspace, zu dem sie gehören. Aus `"0.3"` wird `"0.4"`, ein Bereich wie `">=0.3, <0.5"` bleibt. `rnkit upgrade --check` listet die Dateien auf und schreibt nichts.

Der Befehl folgt dem neuesten Release. Willst du genau 0.4.0 nachstellen, installierst du die zugehörige CLI mit `cargo install rnkit --version '=0.4.0' --locked`. Ändere dann in der vorhandenen Tabelle `[workspace.dependencies]` die Version aller folgenden Pakete, die deine App schon benutzt. Features wie `canvas` lässt du stehen.

%%code 2%%

Nach einer Änderung von Hand führst du `cargo update --workspace` aus und siehst dir die Änderungen in beiden Cargo-Dateien an. Ein gemeinsames [UI-Paket](../guide/parts), das `"0.2"` oder `"0.3"` verlangt, braucht ebenfalls ein Release für 0.4. Ob ein Rust-UI-Typ in zwei Versionen vorkommt, zeigt `cargo tree -d`. Prüf in `rnkit context --json`, ob `lock.status` den Wert `matching` hat, und bau jedes Ziel, das du auslieferst. Starte danach eine neue `rnkit dev`-Sitzung.

Auch eine CLI aus `scripts/install.sh` kann so eine App umstellen. Ist sie älter als das Release, wird sie durch die von crates.io ersetzt.

## Native Projekte

Die Dateien in `hosts` gehören deiner App. `rnkit upgrade` übernimmt, was das Kit seit ihrer Erzeugung daran geändert hat, und behält deine eigenen Änderungen. Sieh dir das Ergebnis vor dem Commit an wie jeden anderen Merge. Wurden dieselben Zeilen von dir und vom Kit geändert, bleibt die Datei, wie sie ist, und der Befehl gibt aus, was ihr noch fehlt. Ein eigener Kommentar neben sonst gleichem Code bleibt erhalten und gilt nicht als Konflikt.

`rnkit upgrade --check` und `rnkit doctor` listen veraltete Dateien auf und schreiben nichts. Steigst du mit einer älteren CLI auf 0.4 um, endet das Upgrade vor diesem Schritt. Führ `rnkit upgrade` dann noch einmal aus.

## Apps mit lokalen Pfaden

Apps mit lokalen Pfaden folgen dem Checkout. Aktualisiere die Pfade oder den Checkout und bau dessen CLI neu. Wurde die App vor 0.1.7 erzeugt, sieh dir die [Änderungen am nativen Host](../guide/layout#window-and-page-bounds) für Drehung und Edge-to-Edge-Inhalte an.

## Umstieg von 0.3

| Compilermeldung | Was du änderst |
| --- | --- |
| `non-exhaustive patterns: _ not covered` | Ergänze einen `_`-Zweig. Er ist für Werte späterer Releases da. Das kann bei `Permission`, `PermissionStatus`, `Connection`, `Haptic`, `Curve`, `ImageFit`, `SheetHeight`, `DrawerMode`, `SocketState`, `ListError`, `NavigationError`, `ComputeError`, `PointerKind`, `GestureSignal` und `VisitKind` vorkommen. |
| `cannot create non-exhaustive struct` | Vergleiche die Felder, die du brauchst, statt ein ganzes `GestureEvent`, `ScrollMetrics`, `CrashReport`, `TransferProgress`, `ImageCacheStats`, `NetworkEvent` oder `NetworkPage`. |
| `match` oder ein Struct-Literal von `FieldCommand`, `Edit`, `SheetOptions` oder `Font` in einem eigenen Host | Ergänze `FieldCommand::Tell` und `Select`, `Edit::Selected`, `SheetOptions::max_width` sowie `Font::underline` und `strikethrough`. |
| `expected Kind::SecretField` in einem eigenen Renderer | Zeichne es wie `Kind::TextField` und verbirg die Zeichen. Der Opcode zum Erzeugen ist 37. `Command::Around` ist 38. |

Bau den nativen Host zusammen mit den Screens und liefere beide gemeinsam aus. Ein Host mit 0.3 versteht die neuen Befehle nicht.

## Umstieg von 0.2

Die Netzwerkfunktionen sind optional. Wähl die Cargo-Features, die du brauchst, und lass native Clients in `src/api.rs`. Gemeinsame Daten-Caches ziehen nach `#[model]` um. Bestehende Apps können ihren eigenen Transport behalten. Bau den nativen Host neu, damit neue API-Funktionen registriert werden, aktualisiere die lokale Anleitung für Assistenten mit `rnkit ai` und starte `rnkit dev` neu. Werkzeuge, die direkt das Inspektorprotokoll sprechen, sollten `network.since` und die neue Antwort `network` verarbeiten.

Kommt in einer App, die vor 0.3 erzeugt wurde, `rnkit_vm_guest` im Rust-Quellcode vor, braucht sie eventuell die folgende Lint-Einstellung. Gibt es schon eine Tabelle `[lints.rust]`, nimm sie dort auf.

%%code 3%%

## Code der Screens

Kommst du von 0.1, prüf auch diese Änderungen aus 0.2.

| Vorhandener Code oder Symptom | Was du änderst |
| --- | --- |
| `keyed(key, build)` | Nimm [`switch_view(key, build)`](../guide/layout#conditional-content). Der alte Name funktioniert noch, mit einer Warnung. Mit [`.transition(...)`](../guide/animation#timing-and-view-replacement) animierst du den Wechsel. |
| Inhalt wird beim Hineinschieben an den Seiten abgeschnitten | Gib dem Übergang die ganze Seite. Das Padding gehört an den Inhalt innerhalb jeder Seite. |
| Ein Tap-Handler auf dem Hintergrund, nur um einem Feld den Fokus zu nehmen | Auf normalen RNKit-Flächen kannst du ihn entfernen. Prüf [Fokuswechsel und Tastaturlayout](../guide/text-input#the-keyboard-on-a-phone) auf der Seite und in Sheets. |
| Eine Fußzeile soll hinter der Tastatur bleiben | Setz `.keyboard_overlay(|| true)` am äußersten Stack. Lass es weg, wenn sich die Wurzel auf unterstützten mobilen Hosts über der Tastatur verkleinern soll. |
| Ein scrollendes Sheet braucht einen Griff über der Liste | Wähl ein [Sheet mit fester Größe](../guide/dialogs#choose-the-mobile-sheet-size-and-surface) und ruf `.floating_grabber(tint)` auf. Den bisherigen Builder `.grabber(bool)` gibt es weiterhin. |

In einem eigenen Renderer stellst du `SheetOptions::grabber` auf `Option<SheetGrabber>` um und benutzt `Hidden`, `System` oder `Floating { tint }`. Beim Abgleich von Kurven behandelst du auch `Curve::Bezier`. Neue Layout- und Dekorationsfelder füllst du, wo es passt, mit `..Default::default()`. Arbeit, die alle Geschwister braucht, verschiebst du nach `Renderer::finish_updates`. Führ die [Unterbrechungstests](../transition-testing) mit einem kompilierten und einem neu geladenen Screen aus.

## Store-Builds und OTA

Bewahr zu jeder App, die noch im Umlauf ist, den alten Quellstand, die CLI, das Lockfile und den Eintrag des Store-Builds auf. Ein Store-Build mit Format 6 kann kein Update mit Format 7 anwenden. Um ihn zu reparieren, packst du den Fix mit den ursprünglichen Werkzeugen und prüfst ihn gegen den ursprünglichen Eintrag.

Für 0.3.0 baust du die native App neu, zeichnest den neuen Store-Build auf und lieferst ihn aus. Prüf das [OTA-Paket gegen diesen Eintrag](../ota#check-a-store-build), bevor du es an passende Installationen verteilst.
