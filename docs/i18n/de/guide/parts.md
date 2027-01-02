<!-- english: 49a28eed3454 -->
# Eigene Bausteine

Ein Button in deinem Look, eine Reihe Sterne, eine Karte: Schreib sie einmal als Funktion und leg sie in ein Paket, sobald mehr als eine App sie braucht.

Das Kit bringt die Views mit, die jede App braucht. Alles andere baust du daraus selbst, und es benutzt sich genau wie eine View des Kits. [Das Bewertungs-Beispiel](../../examples/rating/src/lib.rs) ist ein vollständiges Paket mit einem Baustein: einer Reihe Sterne.

%%code 1%%

## Ein Baustein ist eine Funktion

In einer App ist ein Baustein eine Funktion, die eine View zurückgibt. Hat er eigenen Zustand, kennzeichne ihn mit `#[component]`.

%%code 2%%

| Was der Baustein braucht | Wie er es bekommt |
| --- | --- |
| Einen Wert, den auch der Baustein ändert, etwa die Zahl der Sterne | `State<T>`: App und Baustein lesen und setzen denselben Wert |
| Einen Wert, den nur die App ändert | einen einfachen Wert, oder `impl Fn() -> T`, wenn er Zustand folgen soll |
| Ein Event, etwa einen Klick | `impl Fn(...) + 'static`, vom Baustein aufgerufen |
| Optionen, die die meisten Apps nicht anfassen | Methoden an einem Struct, das die Funktion zurückgibt, jede mit einem Standard |

Für Optionen gibst du ein Struct zurück und implementierst dafür `View`. Das Struct merkt sich, was die App gewählt hat, und `into_node` baut die Views.

%%code 3%%

`row! {}.children(...)` nimmt beliebig viele Views aus einem Iterator. Gib einem Button ohne Text ein `.label(...)` für Screenreader.

## In ein Paket legen

Ein Paket mit Bausteinen ist eine ganz normale Rust-Bibliothek.

%%code 4%%

%%code 5%%

- Gib `rust-native-kit` mit seiner Linie an, `"0.2"`. Das Patch-Release wählt die App. Pflegst du noch eine App mit 0.1, halte dafür ein kompatibles Release des gemeinsamen Pakets bereit.
- Ein Bild des Pakets sprichst du mit `asset!("assets/star.png")` an. Das zeigt auf den Ordner des Pakets, gleiche Pfade in einer App führen also nie zu Konflikten. Siehe [Bilder in einem Paket](images.md#images-inside-a-package).
- Eine Schrift des Pakets sprichst du mit ihrer Familie an, wie eine Schrift der App. Siehe [Schriften in einem Paket](fonts.md#fonts-inside-a-package).

## In einer App benutzen

%%code 6%%

Mehr ist nicht nötig: keine Registrierung und keine Änderung am nativen Projekt. Arbeitest du neben einer App am Paket, lass `rnkit dev` auch dessen Ordner beobachten:

%%code 7%%

Änderungen an den Screens der App werden direkt neu geladen. Bei einer Änderung im Paket wird die App neu gebaut und frisch gestartet.

## Testen

Für den Test eines Bausteins brauchst du kein Gerät. `rnkit-test` liefert einen Renderer, der die Views im Arbeitsspeicher hält.

%%code 8%%

Führ `cargo test` aus. [Der Test des Beispiels](../../examples/rating/tests/rating.rs) ist die ganze Datei.

## Ein Baustein aus einer Plattformklasse

Gibt es im Kit keine passende View, etwa für eine Karte oder einen Videoplayer, kann ein Baustein selbst eine View-Klasse der Plattform einsetzen. Das ist eine Funktion mit einem Modul pro Plattform, siehe [Plattform-APIs](../native/index.md). Gib den anderen Plattformen etwas zum Anzeigen:

%%code 9%%

Zwei Dinge solltest du vorher wissen:

- Soll ein Plattformobjekt auch bei Hot Reload funktionieren, nimm [`#[native_view]`](../native/index.md#hot-reload-for-a-platform-view). Die App liefert die Factory, der Screen schickt die Werte, die sie anzeigt.
- Braucht ein Baustein eigenen Quellcode in Swift, Kotlin, C# oder JavaScript, bringt er ihn im selben Paket mit, siehe [Native Pakete](../tools/packages.md).

## Veröffentlichen

%%code 10%%

Ein Paket mit Bausteinen veröffentlichst du wie jede Rust-Bibliothek. `assets/` muss dabei sein: Cargo nimmt den Ordner auf, sofern `include` oder `exclude` in Cargo.toml ihn nicht ausschließt. Bricht eine Änderung die Apps, die das Paket benutzen, erhöh die erste Zahl deiner Version, die nicht null ist.
