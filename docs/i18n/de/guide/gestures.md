<!-- english: 30af491a8b3e -->
# Gesten

Tippen, langes Drücken, Ziehen, Pinch und wie sich das alles kombinieren lässt.

`view()`, Zeilen, Spalten, Overlays und das optionale Canvas unterstützen `GestureExt`. Für eine Hauptaktion nimmst du einen Button, der Fokus, Tastatur und Barrierefreiheit nativ mitbringt. Neben einem Tipp oder einem rohen Beobachter bleibt Scrollen möglich. Ziehen, Pinch, Wischen und Drehen beanspruchen dagegen ihre Fläche für sich. Native Eingabefelder gehören deshalb nicht auf eine Fläche, die solche Bewegungen abfängt.

%%code 1%%

- Das [Sternbeispiel](../../examples/counter/src/orbit.rs) benutzt auf allen Hosts denselben Gestenbaum. Nimm `--orbit` unter macOS, `-orbit` unter iOS, `screen=orbit` unter Android, `--rust --orbit` unter Windows und `#orbit` im Browser.
- Für einfache Aktionen gibt es `.on_tap`, `.on_double_tap`, `.on_long_press` und `.on_drag`. Die ersten drei nehmen Callbacks ohne Argumente. Ein zweiter Tipp hat Vorrang vor dem einzelnen, der noch aussteht. Ein kurzes Ziehen löst nicht zusätzlich einen Tipp aus.
- `together!` lässt Gesten gleichzeitig zu. Bei `race!` gewinnt die erste. `prefer!` wartet auf Alternativen mit höherem Vorrang. `sequence! { long_press(), drag() }` misst das Ziehen ab der Stelle, an der das Halten erkannt wurde. Eigene Implementierungen von `Gesture` können mitmachen. Wirkungen gehören in `deliver`, damit abgelehnte Kandidaten nichts auslösen.
- Events enthalten Schwerpunkt, gesamte Verschiebung, Skalierung, Drehung im Uhrzeigersinn in Radiant und Geschwindigkeit in logischen Einheiten pro Sekunde. Ändert sich die Zahl der Finger, beginnt die Berechnung von einer neuen Basis. Kommen Stift und Finger zusammen vor, nimm `.input(Touch)` zum Navigieren und `.on_pointer` mit `PointerKind::Pen` zum Zeichnen. Ein Beobachter pro Punkt sieht die Transformation an genau diesem Messpunkt, ein Batch-Beobachter das Ergebnis nach der ganzen nativen Zustellung.
- Die Erkennung allein in Rust misst `cargo run --release -p rnkit-gesture --example input_cost`, ohne Event-Zustellung der Plattform, Layout, Zeichnen und Display-Latenz.
