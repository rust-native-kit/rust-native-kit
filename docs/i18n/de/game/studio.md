<!-- english: fe30b4b62744 -->
# Studio

Studio ist der Editor der Engine. Er läuft unter macOS und Windows.

%%code 1%%

![Studio mit einer 2D-Szene: links die Liste der Objekte, in der Mitte die Szene und rechts die Einstellungen](/game/studio-2d.webp)

In der Mitte siehst du dieselbe View, die auch dein Spiel benutzt, also genau das spätere Bild. Links stehen alle Objekte und wie sie zusammengehören, rechts die Einstellungen des ausgewählten Objekts. Dateien, Meldungen und die Zeitleiste sind unten.

## Eine Szene bearbeiten

- Unter **Create** findest du Formen, Lichter, Gelände, Wasser, eine Spielfigur, Touch-Steuerung und vieles mehr.
- An den Pfeilen, Ringen und Quadraten ziehst du, um etwas zu verschieben, zu drehen oder zu skalieren. Rückgängig nimmt die ganze Bewegung auf einmal zurück.
- Zahlen tippst du ein, oder du ziehst am Namen der Achse.
- **Frame selected** holt das ausgewählte Objekt ins Bild.
- Mit <kbd>⌘K</kbd> oder <kbd>Ctrl K</kbd> findest du jeden Befehl über seinen Namen.

Es gibt zwei Tastenbelegungen, umgeschaltet wird oben: Bei **W E R** wählt jede Taste ein Werkzeug, bei **G R S** beginnt die Änderung sofort mit dem Tastendruck.

| | W E R | G R S |
| --- | --- | --- |
| Verschieben, drehen, skalieren | W, E, R | G, R, S |
| Ausgewähltes Objekt zeigen | F | Punkt auf dem Ziffernblock |
| Um das Objekt kreisen | Option oder Alt mit linker Maustaste | Mittlere Maustaste |
| Kopieren | ⌘D, Ctrl D | Shift D |
| Abspielen | ⌘P, Ctrl P | Leertaste |

Auch Zahlen kannst du eingeben: `G X 2` und die Eingabetaste verschieben das Objekt um zwei entlang der X-Achse.

## Abspielen und ausführen

**Play** spielt die Szene mit allem ab, was eingebaut ist, etwa Figuren, Physik und Animation. **Run game** führt zusätzlich deinen Rust-Code aus und braucht dafür `--with-game`. Beide arbeiten mit einer Kopie. Nach dem Stoppen ist deine Szene wieder wie vorher.

Während die Szene läuft, kannst du

- sie anhalten und die Spieluhr Schritt für Schritt weiterschalten
- ein Objekt auswählen und sehen, wie schnell es ist, was es berührt und was es gerade tut
- deine Eingaben aufzeichnen und nach einer Änderung genau so wieder abspielen
- im **Profiler** sehen, wie viel Zeit jeder Frame kostet

![Ein animiertes Modell in Studio, mit seinen Zuständen und Übergängen](/game/studio-animator.webp)

## Vorschau im Telefonformat

Unter der View kannst du bei **Free aspect** das Format eines Telefons oder Tablets wählen. Linien zeigen dir, wo Notch und Home-Balken liegen. So prüfst du das Layout. Die Performance misst du besser auf einem echten Gerät.

![Dieselbe Szene im Format eines Telefons](/game/studio-phone-3d.webp)

## Eigene Komponenten

Beschreib eine eigene Komponente in `game.components.json`, und Studio zeigt Eingabefelder dafür an. Registrierst du im Spiel denselben Namen, bekommst du am Objekt deinen Rust-Typ.

## Nach einem Absturz

Solange etwas ungespeichert ist, legt Studio neben der Szene eine Wiederherstellungsdatei ab. Beim nächsten Öffnen des Projekts kannst du damit weitermachen.
