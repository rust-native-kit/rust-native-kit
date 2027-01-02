<!-- english: 579bc3a85992 -->
# App starten und bearbeiten

Wähle ein Gerät, lass die App beim Bearbeiten laufen und sieh, was sich beim Speichern direkt ändern lässt.

%%code 1%%

Alle Befehle funktionieren in jedem Ordner innerhalb der App.

`dev --locked` kann [Screens neu laden](hot-reload.md), ohne den nativen Prozess zu beenden. Fehlende Abhängigkeiten der Screens holt der Befehl in den Versionen, die das Lockfile der App festlegt. Willst du offline arbeiten, führ `cargo fetch --locked` aus, solange du noch online bist. Für einen lokalen HTTP-Dienst liefert `rust_native::dev::local_server(8080)` im normalen Android-Emulator `http://10.0.2.2:8080` und auf den anderen Hosts `http://127.0.0.1:8080`. Ein echtes Telefon braucht eine Serveradresse, die es selbst erreichen kann.

## Tasten, während `rnkit dev` läuft

Beim Speichern wird die App neu geladen. Den Rest erledigen diese Tasten.

| Taste | Was sie tut |
| --- | --- |
| `r` | Baut den Quellcode neu und lädt die App neu, der Zustand bleibt |
| `R` | Baut die native App neu und startet sie mit frischem Zustand |
| `d` | Öffnet die [DevTools](../devtools.md) für diese App |
| `h` | Zeigt die Tasten an |
| `q` | Beendet die Sitzung |

Löst der neue Code beim Start eine Panic aus, behält die App den letzten funktionierenden Screen. Behebe den Fehler und speichere noch einmal.

## Ausgaben der App

`println!`, `eprintln!`, `dbg!` und Panic-Meldungen erscheinen auf jeder Plattform im selben Terminal, gekennzeichnet mit `app |`. Im Web kommen `console.log` und Browserfehler dazu.

%%code 2%%

Auf einem echten iPhone braucht die Ausgabe die Live-Verbindung, die `rnkit dev` über USB oder WLAN öffnet. Ein Release-Build gibt dort nichts aus.

## Ein Gerät wählen

`rnkit devices` listet Telefone, Simulatoren und Emulatoren auf, die bereit sind. Emulatoren ohne Fenster sind gekennzeichnet. Ein Gerät gehört immer nur einer Sitzung. Eine neue übernimmt es, und die ältere beendet sich von selbst.

In einem interaktiven Terminal listen `rnkit dev ios` und `rnkit run ios` gekoppelte iPhones und iPads und verfügbare Simulatoren auf. Tipp ein Modell, eine OS-Version oder den Anfang einer ID ein, um zu filtern, und wähl mit der Eingabetaste aus. Ein echtes Gerät muss mit Xcode gekoppelt sein und braucht den Entwicklermodus und ein Apple-Development-Zertifikat. Alle drei prüft `rnkit doctor ios`. Gibt es für die App kein Signaturprofil, bietet die CLI an, über Xcode eines anzulegen. Dabei werden App und Gerät bei deinem Apple-Account registriert. Hast du mehrere Teams, setz `team` unter [`[package.metadata.rnkit.ios]`](settings.md). Signiert wird eine temporäre Kopie. Der iOS-Gerätedienst unterstützt USB und drahtlose Geräte, die mit Xcode gekoppelt sind.

Für Android wählst du ein autorisiertes adb-Gerät, einen laufenden Emulator oder ein installiertes AVD. Ein gestopptes AVD startet die CLI bei der Auswahl selbst. Drahtlose Geräte müssen schon gekoppelt und für adb sichtbar sein. Die IDs für die Auswahl zeigen `rnkit devices ios` und `rnkit devices android`. Für den Betrieb ohne Rückfragen gibst du `--device ID` an. Eine laufende Sitzung bleibt an ihr Gerät gebunden. UI-Tests benutzen gestartete Simulatoren und autorisierte adb-Geräte.

`rnkit test` führt die Cargo-Tests im Workspace der App aus. Mit einem expliziten Ziel kommt danach ein Host-Build dazu. Gibst du den Namen eines [UI-Szenarios](../testing.md) an, wird die gebaute App gestartet und ihr Verhalten geprüft. Das Szenario `open_details` einer neuen App öffnet den Detail-Screen und geht zurück, gesteuert über die Accessibility-Schnittstelle des Hosts oder den Browsertreiber.

Für einen [visuellen Regressionstest](../testing.md#compare-rendered-pixels) ergänzt du nach einer stabilen Assertion `app.element("note.title").expect_snapshot("title")` und wählst mit `--snapshots` ein Profil. Der erste Lauf speichert Bilder zur Durchsicht und meldet fehlende Referenzen. Weitere Läufe vergleichen die Pixel mit den geprüften Bildern. Das [Layout-Beispiel](../../scripts/layout/README.md) enthält sowohl Abstandsprüfungen als auch Vergleiche von Ausschnitten.

`rnkit dev` beobachtet Quellcode, Ressourcen, Manifest und Lockfile der App und den gewählten Host. Eine lokale Abhängigkeit nimmst du mit `--watch PATH` dazu. Um eine direkte Änderung auszuprobieren, blätterst du im Reader zweimal weiter und änderst dann in `src/screens/reader.rs` nur den Titel in `button("Next page")`. Die Assertions der Tests lässt du dabei, wie sie sind. Der Button sollte seine Identität behalten und der Reader auf Seite 3 bleiben.

- In `#[screen]` und `#[component]` lassen sich direkt ändern: literale Beschriftungen bei `text`, `button` und `.label(...)`, RGB-Farbe, Radius, Elevation, Schriftgröße von Labels sowie einheitliche Abstände und Paddings von Zeilen und Spalten. Das gilt für direkte Konstruktoren und die eingebauten Container-Makros. Kommt der Wert aus einer Closure oder Konstante, bleibt er unter der Kontrolle von Rust.
- `Patched` schickt typisierte Eigenschaftsänderungen an den eingehängten Gast. `Updated` ersetzt den Gast, nachdem eine Aktion, eine Hilfsfunktion oder die View-Struktur neu kompiliert wurde. Der laufende Host bleibt in beiden Fällen bestehen. Änderungen an nativem Host, Abhängigkeiten und Assets können einen vollständigen Rebuild auslösen. Nach einem Compilerfehler geht es weiter, sobald du ihn behoben und gespeichert hast.
- Jede Eigenschaftsänderung enthält eine Build-ID, Quellkoordinaten, ursprüngliche Werte, typisierte Ersatzwerte und eine aufsteigende Sequenznummer. Ein neuer Browser-Tab bekommt den aktuellen Gast und dessen letzten Snapshot. Der native Timer der CLI umfasst das Kompilieren und die Empfangsbestätigung des Hosts. Im Browser ist das Veröffentlichen schon abgeschlossen, bevor er die Änderung anwendet. Keiner der beiden Timer misst, wann ein Frame auf dem Display ankommt.
- Kleine, unkritische Werte nimmst du mit `let page = rust_native::dev::state("reader.page", 1, || 1_u32);` mit. Sobald der neue Build gelungen ist, liest die alte App den Wert aus. Die neue stellt ihn einmal wieder her, wenn Schlüssel, Rust-Typ und Version passen. Nimm für jede eingehängte Instanz einen stabilen, eindeutigen Schlüssel, und erhöh die Version, wenn sich die Bedeutung ändert. Der Wert muss `Display` und `FromStr` verlustfrei durchlaufen. Doppelte, fehlende, nicht lesbare und inkompatible Einträge beginnen mit dem Initialisierer. Erlaubt sind 160 Byte für einen Schlüssel, 8 KiB für einen Wert und 64 KiB für die gesamte kodierte Übergabe. Zugangsdaten und persönliche Daten gehören nie hinein. Native Hosts benutzen temporäre Dateien oder App-Caches, im Web hat jeder Tab seinen eigenen Session Storage.
- Beim Speichern werden die geänderten Rust-Dateien und alle noch offenen Änderungen erneut geprüft. Der native Host bestätigt einen Patch mit der Zahl der geänderten eingehängten Slots, auch beim Zurücknehmen. Diese Bestätigung kommt vor dem Compositor des Systems.
- Nur der Entwicklungsbefehl schaltet das Feature `live` ein. Die Release-Einstiegspunkte enthalten keine Live-Registrierung. `rnkit run` und `rnkit build` benutzen den normalen Host ohne Watcher. Die nativen Quelldateien gehören weiterhin der App.

Um den erzeugten Web-Reader lokal zu testen, installierst du Playwright wie im [Browser-Workflow](../../.github/workflows/ci.yml) und führst im Wurzelverzeichnis des Kits `NODE_PATH="$PWD/target/browser-tests/node_modules" RNKIT_CHECK_BROWSER=1 sh tools/rnkit/check-build.sh web` aus.

## Strukturelle Änderungen ausprobieren

Installiere das Rust-Target `wasm32-unknown-unknown`. Starte `rnkit dev ios`, `rnkit dev android`, `rnkit dev macos`, `rnkit dev windows` oder `rnkit dev web`. Sobald `VM ready` erscheint, kannst du einen Callback bearbeiten, einen Button hinzufügen oder das Layout umbauen. Braucht die App einen anderen Host, meldet die CLI den Rückfall auf einen nativen Build. Wie du ein Telefon auswählst, steht in der [Geräteanleitung](../sdk.md#choose-a-development-device).

Kompatible Gastwechsel können den gewählten Tab, die Detailroute, unterstützte Screen-Argumente und eindeutig identifizierte Scrollpositionen behalten. Nativer Fokus, beliebige Objekte, typisierte Ergebnisrouten und nicht eindeutige Scroll-Views können zurückgesetzt werden. Teste auf der Zielplattform, ob der Zustand so übergeben wird, wie du es willst.

Die Brücke unterstützt gestaltete Inhalte, Buttons mit Inhalt, gepackte Bilder, Fenstermaße, Textbearbeitung, Pegel, Scrollen, Navigation und einen Teil der Listenoperationen. Näheres unter [Identität des Zustands, Build-Anforderungen und Grenzen](../../vm/README.md#local-macos-preview).

## In die App hineinsehen

Drück `d`, um die [DevTools](../devtools.md) zu öffnen. Klick im laufenden Screen eine View an, und du siehst ihre Größe, Farben, ihren Zustand und die Codezeile.

In einer Shell listet `rnkit look` auf, was die App zeigt, und `rnkit press "Save"` drückt einen Button. Ein [KI-Assistent](ai.md) benutzt dieselben Werkzeuge.
