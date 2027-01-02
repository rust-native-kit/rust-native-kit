<!-- english: 038210911216 -->
# Projekt anlegen

Was `rnkit init` anlegt, welche Build-Werkzeuge jede Plattform braucht und was in den Startvorlagen steckt.

Installiere die CLI mit `cargo install rnkit`. Neue Apps benutzen dann die veröffentlichten Crates derselben Version. Hast du die CLI mit `./scripts/install.sh` aus einem Checkout gebaut, verweisen neue Apps stattdessen mit lokalen Pfaden auf diesen Checkout. Der Ordner muss also erhalten bleiben. Mit `--registry` oder `--kit-path PATH` bestimmst du selbst, was gilt. Wie du exakte Cargo-Versionen mit lokal gepackten Crates ausprobierst, steht in der [Release-Probe](../release.md).

%%code 1%%

Führst du `rnkit init my-app` in einem interaktiven Terminal aus, wählst du die Plattformen mit Pfeiltasten, Leertaste und Eingabetaste. `--targets` überspringt die Auswahl, und `--id com.example.reader` setzt die [Kennung für die Stores](settings.md#identifier-and-version). Die Standard-App hat die Tabs Home und Docs. Im aktuellen Ordner legst du mit `rnkit init . --name reader --targets web` los. Jede App bekommt eine [AGENTS.md und eine Verbindung für KI-Assistenten](ai.md); mit `--no-ai` lässt du beides weg. Vor dem Schreiben prüft init, ob es Konflikte gibt. Wurde die CLI anderswo gebaut, nimm `--kit-path <checkout>`. SDK und App müssen relativ zueinander am selben Ort bleiben, sonst passt du die lokalen Pfade der Workspace-Abhängigkeiten in Cargo.toml an.

Die CLI, die erzeugte README und die Anleitung für Assistenten schlagen das erste gewählte Ziel vor, wenn es zum Betriebssystem des Rechners passt. Sonst nehmen sie den lokalen Desktop und danach ein anderes gewähltes Ziel, das hier unterstützt wird. Die Werkzeuge prüft `rnkit doctor <platform>`.

Beginne mit den Plattformen, die du brauchst. Weitere ergänzt du später im App-Ordner mit `rnkit target add ios,android`. Vorhandene Hosts, Quelldateien und eigene Profileinstellungen bleiben dabei erhalten. Würde eine neue Datei mit einer vorhandenen kollidieren, bricht der Befehl ab, bevor er die Hosts installiert. Um neue Abhängigkeiten aufzulösen, führ vor dem Einsatz von `--locked` einmal `rnkit check --target ios` mit der passenden Toolchain oder `cargo generate-lockfile` aus. Sieh dir das entstandene Lockfile an.

Die neue App hat ihren eigenen Cargo-Workspace. Jeder [native Einstiegspunkt](../../tools/rnkit-build/templates/hosts) bindet dasselbe App-Crate ein. Fang am besten beim [Home-Screen](../../tools/rnkit-build/templates/app/src/screens/home/mod.rs) an. Der erzeugte [App-Einstieg](../../tools/rnkit-build/templates/app/src/app.rs) verbindet die Tabs mit ihren Routen.

`rnkit doctor` zeigt dir in jedem Ordner, was die einzelnen Plattformen brauchen. In einer App prüft es außerdem deren Einstellungen und Host-Dateien. Android SDK, JDK und Gradle findet es dort, wo Android Studio, Homebrew und der Gradle-Wrapper sie ablegen; `ANDROID_HOME` und `JAVA_HOME` sind also optional. Fehlt das Binärverzeichnis von Cargo im PATH des Benutzers, ergänzen es die Installationsskripte. Steht Cargo schon im PATH, geht auch `cargo install --locked --path tools/rnkit`.

| Plattform | Entwickeln | Release bauen |
| --- | --- | --- |
| iOS | `rnkit dev ios` | `rnkit build ios` |
| Android | `rnkit dev android` | `rnkit build android` |
| macOS | `rnkit dev macos` | `rnkit build macos` |
| Windows | `rnkit dev windows` | `rnkit build windows` |
| Web | `rnkit dev web` | `rnkit build web` |

Mit `--debug` baust du ein nicht optimiertes Artefakt. Ein Build installiert nie eine App. Das alte `rnkit build --target PLATFORM` baut weiterhin standardmäßig im Debug-Modus und für den iOS-Simulator.

Gibt es nur eine Plattform, wählt `rnkit build` sie automatisch. Bei mehreren nimmst du `--target` oder die Auswahl im Terminal. Außerhalb der App gibst du `--manifest-path <app>/Cargo.toml` an. Bevor du `--locked` benutzt, führ einmal `cargo generate-lockfile` oder `cargo test` aus und committe Cargo.lock. Das Flag prüft nur das Lockfile von Cargo, native Werkzeuge lösen ihre Abhängigkeiten selbst auf. Befehle mit der Plattform als Argument, etwa `rnkit build ios`, erzeugen Release-Builds. Zum Debuggen nimmst du `--debug`. Die alte Form mit `--target` bleibt beim Debug-Standard. Am Ende gibt der Build den Pfad des Artefakts unter `target/rnkit` aus. Installieren und Starten bleibt dir überlassen.

| Ziel | Build-Werkzeuge der Vorlage | Ausgabe |
| --- | --- | --- |
| macos | Mac mit Xcode und der nativen Rust-Toolchain | AppKit-.app mit lokaler Ad-hoc-Signatur |
| ios | Mac mit Xcode und `aarch64-apple-ios` | Unsignierte .app für Geräte. Für einen Simulator-Build nimmst du `--simulator` mit `aarch64-apple-ios-sim` |
| android | `aarch64-linux-android`, JDK 17, SDK 36, NDK 27.1.12297006, Gradle 9.4.1 | Standardmäßig ein ARM64-APK ab API 28. [Andere ABIs wählen](../release.md#android-cpu-targets). Ein AAB bekommst du mit `--release --android-bundle`. Release-Ausgaben sind standardmäßig unsigniert |
| windows | Windows x64 mit MSVC, Windows SDK, .NET 8 Desktop und `x86_64-pc-windows-msvc` | WinUI-App.exe mit Begleitdateien. `--release --windows-msix` erzeugt ein [unsigniertes MSIX](../release.md#windows-packages), `--release --windows-portable` ein ZIP mit den Laufzeitumgebungen |
| web | `wasm32-unknown-unknown` und wasm-pack | Das ausgegebene Verzeichnis lieferst du über HTTP aus |

Für Android setzt du `ANDROID_HOME` und bei Bedarf `ANDROID_NDK_HOME`. Der Build benutzt das Programm aus `GRADLE`, einen Wrapper im Host oder Gradle aus dem PATH. Die Vorlage deklariert ihre MainActivity im Manifest und registriert sie in Rust mit `components!`. Unter iOS bearbeitest du den Swift-Delegate in App.swift. Unter macOS ruft der Rust-Einstieg AppKit über `macos::run_with_window` auf.

Die CLI baut den Workspace-Aufbau, den `init` anlegt. Bestehende native Projekte, auch der Zähler weiter unten, behalten ihre eigenen Host-Befehle.

## Was du am Anfang hast

Die neue App hat die zwei Tabs Home und Docs und einen Detail-Screen, den Home öffnet. Sie passt sich an den hellen und dunklen Modus an.

| Datei | Inhalt |
| --- | --- |
| `src/app.rs` | Der Wurzel-Screen, der die App zusammensetzt |
| `src/screens/home/mod.rs` | Der `#[screen]`-Einstieg für Home |
| `src/screens/details/mod.rs` | Der Detail-Screen und seine Zurück-Aktion |
| `src/screens/docs/mod.rs` | Der Tab Docs |
| `src/screens/docs/link.rs` | Die `#[component]` für einen Link zur Dokumentation |
| `src/router/tabs.rs` | Die Tabs mit Titeln und Icons |
| `src/router/routes.rs` | Die Adressen, zum Beispiel `/home/details` |
| `src/components/` | Was mehrere Screens gemeinsam benutzen |
| `src/theme.rs` | Farben für den hellen und dunklen Modus |
| `tests/ui.rs` | Der Test `open_details`, der die laufende App bedient |

### Eine Funktion hinzufügen

Jeder Screen gehört nach `src/screens/<name>/mod.rs`. Eine Komponente, die nur dort vorkommt, legst du in eine Datei daneben. So deklariert `screens/docs/mod.rs` mit `mod link;` den Link aus `screens/docs/link.rs`. Steuerelemente, die mehrere Screens benutzen, kommen nach `src/components/`.

Die gemeinsame `page` gibt jedem Screen 20 Einheiten horizontales Padding. Ihr Inhalt benutzt `.fill_width().max_width(480)`. Die native Eltern-View misst ihn beim ersten Frame und bei jeder Größenänderung, auch während Hot Reload.

Die folgenden Module ergänzt du, wenn eine Funktion gemeinsamen Zustand oder native Arbeit braucht. Deklarier sie in `src/lib.rs` mit `mod models;` und `mod api;`.

| Bei Bedarf | Beispiel |
| --- | --- |
| `src/models/inbox.rs`, exportiert von `src/models/mod.rs` | Definiere `#[model] struct Inbox` und ein `impl Inbox` mit einer Methode `mark_read`. Ein Button kann dann `model::<Inbox>().mark_read(id)` aufrufen. |
| `src/api.rs` | Hier stehen die `#[api]`-Funktionen. Für einen gemeinsamen nativen Client nimmst du `Service`, und mit `Callback::forward` beobachtest du seine Änderungen. |

Mehr dazu unter [Modellmethoden und geordnetes Speichern](../guide/state.md#model-methods-and-ordered-saves) und [native Dienste](../guide/api-functions.md#open-a-native-service). Die Dateiorte sind nur eine Konvention. In bestehenden Projekten mit anderer Modulstruktur funktionieren dieselben Makros.

Zur App gehört eine `AGENTS.md` für [KI-Assistenten](ai.md). Änderst du die Ziele, bringt `rnkit ai` die Befehle darin auf den neuesten Stand.
