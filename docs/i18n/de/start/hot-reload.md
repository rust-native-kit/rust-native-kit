<!-- english: 960e968f74cb -->
# Hot Reload

Lass die App offen, während du an einem Screen arbeitest. Nach jedem Speichern sagt dir das Terminal, ob eine Eigenschaft gepatcht, der Code des Screens ersetzt oder die native App neu gestartet wurde.

%%code 1%%

Lass den Befehl laufen und bearbeite einen beliebigen Screen in `src`. Das funktioniert in Simulatoren, Emulatoren und auf echten Telefonen.

## Probier es aus

Starte die App und öffne einen Screen. Ändere dann eine Farbe, einen Text oder eine Größe und speichere:

%%code 2%%

Drück vor dem Speichern ein paarmal auf den Button. Der Zählerstand ist danach noch da.

## Was nach dem Speichern passiert

| Du hast geändert | Was passiert | Zustand |
| --- | --- | --- |
| Eine unterstützte literale Farbe, einen Text, eine Größe oder ein Padding in einem Screen oder einer Komponente | Die Eigenschaft ändert sich direkt, ohne Kompilieren | Bleibt |
| Einen Handler oder den Rumpf eines Screens oder einer Komponente | In der offenen App ersetzt der neue Rust-Code den alten | Kompatibler Zustand kann wiederhergestellt werden. Für eine eigene Auswahl nimmst du einen benannten Schlüssel |
| Ein [reines Testmodul](/guide/api-functions#what-a-save-does) im üblichen Rust-Aufbau | Der Watcher überspringt die Änderung | Bleibt |
| Eine `#[api]`-Funktion oder [möglicherweise gemeinsam genutzten Code](/guide/api-functions#what-a-save-does) | Die native App wird neu gebaut und gestartet | Kompatible `dev::state`-Werte können wiederhergestellt werden |
| Eine Abhängigkeit, ein Bild, `Cargo.toml` oder das native Projekt | Die native App wird neu gebaut und gestartet | Kompatible `dev::state`-Werte können wiederhergestellt werden |

Bei einem Compilerfehler läuft die App unverändert weiter. Löst der neue Code beim Start eine Panic aus, behält die App den letzten funktionierenden Screen. Behebe den Fehler und speichere noch einmal.

Ändert sich nur eine Eigenschaft, steht `Patched` im Terminal. Wird der Code des Screens ersetzt, steht dort `Hot reloaded`. Der Prozess läuft in beiden Fällen weiter. Nach `Hot reloaded` können der Aufbau des Screens und `on_appear` allerdings erneut laufen. Soll eine Startanimation nur einmal zu sehen sein, merk dir das mit einem Flag im Wurzel-Screen und prüf es vor dem Start der Animation.

Meldet das Terminal `Using native dev`, steht der Grund in derselben Meldung. Passen die Versionen nicht zusammen, lösen Änderungen am Screen womöglich immer einen nativen Build aus. Vergleiche dann `rnkit --version` in einem neuen Terminal mit `rust-native-kit` im `Cargo.lock` der App. 0.2 und 0.3 benutzen zum Beispiel verschiedene Inspektionsprotokolle. Verbindet sich beim Start ein vorbereiteter Gast, stellt der Host seinen eigenen ersten Screen zurück. So laufen native Startaufgaben und Abonnements nur einmal. Scheitert die Entwicklungsverbindung, kann der Host immer noch den eingebauten Screen zeigen. Über Besitz und Abbruch liest du unter [Netzwerk](../guide/networking.md) mehr. Bei einer Pfad-Abhängigkeit baust du die CLI aus demselben Checkout des Kits. Nach einem Wechsel der CLI-Version musst du `rnkit dev` neu starten, denn eine offene Sitzung läuft noch mit dem Programm, das sie gestartet hat.

Die Rümpfe einfacher inhärenter Methoden eines eindeutigen `#[model]` lassen sich neu laden, solange nur die UI sie benutzt. Watcher und API-Schlüsselgenerator verfolgen dafür die Bezeichner durch alle Quelldateien der App. Ruft nativer Code eine Methode auf, auch über eine andere Methode, bleibt sie Teil des Hosts. Signaturen, Felddeklarationen, Methoden mit Attributen und Trait-Implementierungen können weiterhin einen nativen Rebuild erfordern.

Steht im Log `Native rebuild required by impl` oder der Name einer Hilfsfunktion, sieh dir die genannte Datei und Zeile an. Ein Paket mit `#[api]` oder `#[native_view]` kann gewöhnlichen Rust-Code mit dem nativen Host teilen. Leg Builder, die nur zur UI gehören, deshalb in `#[component]`-Funktionen, die `impl View` zurückgeben. Eine Liste kann zum Beispiel ein Modell als Argument nehmen und die Zeilen bauen, während das Modell Daten und Methoden behält. Das Verschieben kann einen nativen Rebuild kosten. Spätere Änderungen in dieser Komponente lassen sich dann im selben Prozess neu laden.

Hot Reload funktioniert auch mit `rnkit dev macos --locked`. Die VM benutzt für ihren erzeugten Wrapper ein privates Lockfile. Vor dem Kompilieren gleicht die CLI Versionen, Quellen und Prüfsummen der Pakete mit dem Lockfile der App ab. Die VM löst sie offline auf. Klappt das nicht, führt sie für die App `cargo fetch --locked --target wasm32-unknown-unknown` aus und versucht es noch einmal offline. Das Lockfile des Projekts bleibt unverändert. Fehlt eine Toolchain oder wird eine Abhängigkeit nicht unterstützt, kann trotzdem ein nativer Build nötig sein.

Aus `Compiling` allein kannst du nicht ablesen, ob die App neu gestartet wurde. Achte auf `process retained` oder einen neuen `native launch`. Mehr dazu in der [Watcher-Diagnose](../devtools.md#understand-a-native-rebuild).

## Einen Wert sicher behalten

Beim Neuladen in der laufenden App behält `state` Zahlen, `bool`, `char`, `String` und eine `Option` davon. Eine Antwort, die du mit `state(|| None::<String>)` ausgewählt hast, bleibt also ausgewählt, wenn du den Senden-Button bearbeitest. Hast du sie gelöscht, bleibt sie gelöscht, auch wenn der Initialisierer `Some` liefert. Der Aufruf muss unter den eingehängten Views eindeutig sein und Quellposition, Pfad des Initialisierers und Typ behalten.

Nimm `transient_state(|| false)` für eine laufende Anfrage und `transient_state(String::new)` für vertrauliche Eingaben. Diese Werte landen nicht in den Snapshots der VM. Für Modellfelder erreichst du dasselbe mit `#[model(transient)]`. Wechselt die VM, setzt RNKit laufende Arbeit, Fehler und Revision einer `TaskQueue` gemeinsam zurück. Beim Patchen einer Eigenschaft bleiben VM und Tasks bestehen.

Für Zustand, der im Quelltext die Zeile wechseln kann, nimmst du einen benannten Wert.

%%code 3%%

Bei einem automatischen Neustart gibt der laufende Screen kleine `dev::state`-Werte an den nächsten Build weiter. Der Schlüssel muss eindeutig sein, Typ und Version müssen gleich bleiben. Ändert sich die Bedeutung, erhöhst du die `1`. Benutz das nur für unkritische Daten. Benannte Werte brauchen `Display` und `FromStr`. Die automatische Wiederherstellung von `Option` gibt es nur beim Neuladen in der laufenden App. Die [Grenzen beim Neustart](run.md) liegen bei 8 KiB pro Wert und 64 KiB insgesamt. Gewöhnlicher `state` beginnt nach einem Neustart von vorn. Mit `R` setzt du beides zurück.

## Was neu geladener Code benutzen kann

Nach dem Speichern läuft der Code deiner Screens in der offenen App. Er kann die Views des Kits benutzen, dazu Zustand, Navigation, `device` sowie `task`, `sleep`, `resource` und `async_action`. In einer Dev-Sitzung laufen `compute` und ein `#[worker]` sofort auf dem UI-Thread; in der fertigen App übernimmt ein anderer Thread diese Arbeit.

`SystemTime::now()` fragt die App nach der aktuellen Zeit. `Instant::now()` benutzt eine monotone Uhr, damit Timer weiterlaufen, wenn jemand die Gerätezeit ändert. Ein Beispiel mit `chrono::Local` findest du unter [Ortszeit](/guide/api-functions#show-the-device-s-local-time).

Bibliotheken, die Sockets oder Dateien öffnen, und Datenbanken laufen dort nicht. Leg solchen Code in eine Funktion mit [`#[api]`](/guide/api-functions). Sie bleibt so in der App, wie sie gebaut wurde. Deine Screens rufen sie auf und lassen sich trotzdem neu laden. Änderst du die Funktion selbst, wird die App neu gebaut, und `rnkit dev` sagt dir das.

Auch ein Steuerelement der Plattform, etwa ein AppKit-Schalter, kann über [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view) bei Hot Reload mitmachen. Screen und Handler werden dann direkt neu geladen. Änderungen an der registrierten Factory bauen die App neu. Nicht registrierte Plattform-Closures können weiterhin einen nativen Build erfordern.

## Tasten

| Taste | Was sie tut |
| --- | --- |
| `r` | Baut den Quellcode neu und lädt die App neu, der Zustand bleibt |
| `R` | Baut die native App neu und startet sie frisch |
| `d` | Öffnet die [DevTools](../devtools.md) |
| `q` | Beendet die Sitzung |

## Wie es funktioniert

`rnkit dev` kompiliert deine Screens zu WebAssembly und führt sie in der bereits offenen App aus. Die Steuerelemente auf dem Bildschirm bleiben nativ. `rnkit run` und `rnkit build` kompilieren alles zu Maschinencode und lassen den Code zum Neuladen weg.

Eine Dev-Sitzung ist deshalb langsamer als die fertige App. Miss die Geschwindigkeit mit `rnkit run ios --release`.

Einzelheiten zu Geräten, Logs und Grenzen stehen unter [App starten und bearbeiten](run.md). Derselbe Interpreter kann auch [Updates in eine veröffentlichte App](../ota.md) bringen.
