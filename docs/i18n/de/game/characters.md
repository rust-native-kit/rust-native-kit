<!-- english: 7a4db8cfcad3 -->
# Figuren und Steuerung

Wähle **Create → Add player and floor**, oder beginne gleich mit `rnkit game init --player`. Du kannst auch ein Bild oder Modell zur Spielfigur machen: Wähl es aus und klick auf **Make player from selection**.

| Modus | Wofür |
| --- | --- |
| Platformer | Seitenansicht mit Laufen, Springen und Dashen |
| Top-down | Draufsicht mit acht Richtungen, ohne Schwerkraft |
| Walker | 3D, von hinten, von einer festen Seite oder aus Sicht der Figur |

## Das richtige Spielgefühl

| Einstellung | Was sie bewirkt |
| --- | --- |
| Speed, Acceleration | Höchstgeschwindigkeit und wie schnell sie erreicht ist |
| Jump height, Time to apex | Aus beiden ergibt sich die Schwerkraft |
| Coyote time | Kurz nach der Kante kann man noch abspringen |
| Jump buffer | Wer kurz vor der Landung drückt, springt direkt wieder |
| Air jumps, Dash speed | Bei null sind sie ausgeschaltet |
| Step height, Max slope | Welche Stufen und Steigungen die Figur schafft |
| Camera lag, Yaw, Pitch, Distance | Wie die Kamera folgt |
| View, Look speed | `first_person` zeigt die Sicht der Figur. Mit Maus, rechtem Stick oder Ziehen sieht man sich um. |

Leitern, bewegte Plattformen, Wasser und Strömungen funktionieren ganz ohne Code. In tiefem Wasser schwimmt eine 3D-Figur.

## Aus dem Code lesen und steuern

%%code 1%%

Soll dein eigener Code eine Figur steuern, stell **Control** auf **Game code**.

## Tastatur, Controller und Touch

| | Tastatur | Controller |
| --- | --- | --- |
| Bewegen | W A S D, Pfeiltasten | Linker Stick |
| Umsehen | Maus | Rechter Stick |
| `Action::JUMP` | Leertaste | Untere Taste |
| `Action::ATTACK` | J, linke Maustaste | Linke Taste |
| `Action::DODGE` | Linke Umschalttaste | Rechte Taste |
| `Action::INTERACT` | E | Obere Taste |
| `Action::GUARD` | L | Linke Schultertaste |
| `Action::AIM` | Q, rechte Maustaste | Rechte Schultertaste |
| `Action::MENU` | Escape | Start |
| `Action::INVENTORY` | I | Select |

Weitere Aktionen legst du mit `Action::new(slot)` an. Die Tastenbelegung änderst du mit `ActionMap`.

%%code 2%%

Für Telefone wählst du **Create → Add touch controls**. Stick und Buttons sind ganz normale Elemente der Oberfläche: Du kannst sie verschieben, färben und im Telefonformat prüfen. Zwei Daumen funktionieren gleichzeitig.

## Vibration

`ctx.feel(Feel::Heavy)` lässt das Telefon vibrieren, und den Controller, falls einer benutzt wird. Zur Auswahl stehen `Select`, `Light`, `Medium`, `Heavy` und `Success`. Einem Button gibst du unter **Vibration** seine eigene.

## Autos

Füg einem starren Körper in der Größe eines Autos die Komponente **Vehicle** hinzu. Vier untergeordnete Objekte mit den Namen `Wheel 1` bis `Wheel 4` werden zu Rädern, die sich drehen und lenken. Das Fahrverhalten bestimmst du mit **Drive**, **Top speed**, **Grip** und **Spring travel**. Die Sprungtaste ist die Handbremse.

%%code 3%%
