<!-- english: bce672f27763 -->
# Zeichnen

Vektorpfade auf einem Canvas, mit Zeiger- und Stifteingabe.

Schalte das Feature `canvas` von `rust-native-kit` im Crate des Screens und im zugehörigen nativen Host ein. Die [Postkarte](../../examples/counter/src/ink.rs) startest du unter macOS mit `--ink`, unter iOS mit `-ink`, im Rust-Host für Android mit `screen=ink`, unter Windows mit `--rust --ink` und im Web mit `#ink`.

%%code 1%%

- Koordinaten beginnen links oben und sind logische Einheiten. Ändert die Plattform die Größe, skalieren Pfade und Eingabe gemeinsam. Mit `fill` oder `stroke` und einem Pfad-Builder zeichnest du Linien, quadratische und kubische Segmente, Kreise und abgerundete Rechtecke. Farben nehmen `.with_alpha(0..=255)` oder `.opacity(0.0..=1.0)`.
- `.on_pointers(move |samples| ...)` bekommt die native Zustellung samt früherer Punkte, wenn das Gerät sie liefert. Nach einem verarbeiteten Batch rendert die Runtime einmal. Kontakte ordnest du über `(kind, id)` zu. Druck und Neigung sind optional. Auf einen abgebrochenen Strich folgt kein Loslassen. Öffnet sich ein modaler Dialog, verschwindet die Fläche oder wird der Host ersetzt, brechen offene Kontakte ab.
- Jede Zeichen-Closure verfolgt den Zustand, den sie liest. Adapter behalten den unveränderten Anfang der fertigen Pfade. Gezeichnet wird mit Core Graphics, Android Canvas, WinUI-Pfadgeometrie und Path2D im Browser. Ändert sich ein beobachteter Wert, baut die Closure trotzdem die ganze logische Zeichnung neu auf. Für sehr große Dokumente nimmst du besser eine spezialisierte Zeichen-Engine.
- Gib eine Beschreibung für Screenreader an und biete Steuerelemente für alles, was auch ohne Ziehen gehen soll. Im Beispiel kann man mit der Tastatur einen Stern hinzufügen, einen Strich zurücknehmen und das Bild leeren.
