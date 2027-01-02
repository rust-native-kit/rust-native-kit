<!-- english: 298fe8d6a130 -->
# Gegner und Wegfindung

## Patrouillen

Wähle **Create → Add patrol**. Die Zahlen in der Szene sind die Wegpunkte. Zieh sie an ihren Platz und stell **Wait** ein, wo jemand stehen bleiben soll. Mit einem **Target** bemerkt das Objekt sein Ziel, verfolgt es und schlägt zu.

Damit es um Wände herumgeht, wählst du in 2D **Avoid tile walls**. In 3D fügst du **Floor navigation** hinzu und wählst den Boden aus. Der Weg führt dann auch über Treppen und Hänge und von Stockwerk zu Stockwerk. Mit **Navigation link** kommen Sprünge, Leitern und abschließbare Türen dazu.

![Der Weg um eine Wand aus Kacheln, in Studio eingezeichnet](/game/studio-tile-route.webp)

## Verhalten in einfachen Zeilen

Gib einem Objekt mit Patrouille ein **Brain**.

%%code 1%%

In jedem Schritt geht es die Zeilen von oben durch und nimmt die erste, die passt. `distance` ist der Weg zum Ziel, `home` der Weg zurück zum Ausgangspunkt. Alle anderen Werte bestimmst du:

%%code 2%%

| Zeile | Was sie tut |
| --- | --- |
| `first`, `repeat 3`, `within 2` | Das Erste, was klappt; dreimal; nach zwei Sekunden aufgeben |
| `patrol`, `stand`, `return` | Wegpunkte ablaufen, stehen bleiben, zurückgehen |
| `chase 1.5`, `flee 8` | Dem Ziel nahe kommen oder davor fliehen |
| `wait 0.8`, `play attack` | Warten, dem Animator ein Signal geben |
| `set anger 1`, `say hit`, `ask gate` | Einen Wert merken, dem Spiel etwas melden, auf dessen Antwort warten |

![Die Zeilen einer Wache in Studio](/game/studio-brain.webp)

Während das Spiel läuft, markiert Studio die Zeile, die gerade aktiv ist.

## Viele Einheiten

Für Strategiespiele gibt es `ai::crowd`. Damit wählst du Einheiten mit einem Rahmen aus. Jede bekommt einen eigenen Platz am Ziel, und unterwegs laufen sie nicht ineinander.

%%code 3%%

## Level aus einer Zahl

%%code 4%%

Dieselbe Zahl ergibt auf jedem Gerät denselben Dungeon. Alle offenen Zellen sind miteinander verbunden, `start` und `end` liegen weit auseinander. Für Höhlen gibt es `Plan::caves`. Mit `Dice` und `weighted` würfelst du auch Belohnungen aus, und der Stand der Würfel lässt sich speichern.
