<!-- english: 26d7ece91307 -->
# Animation

## Zustände

Gib einem Modell oder Sprite einen **Animator**. Jeder Zustand spielt einen Clip des Modells ab, oder Zellen des Spritesheets wie `4-7`. Übergänge legen fest, wann gewechselt wird.

| Du schreibst | Bedeutung |
| --- | --- |
| `speed: 0 Idle, 2 Walk, 6 Run` | Je nach Geschwindigkeit überblenden, die Schritte bleiben synchron |
| `0.4 hit, 0.9 step` | Zeitpunkte im Clip, die dem Spiel gemeldet werden |
| `speed > 0.3`, `grounded <= 0.5` | Einen Wert vergleichen |
| `attack` | Auf ein Signal vom Spiel warten |
| `end`, `after 0.5` | Wenn der Clip zu Ende oder zur Hälfte abgespielt ist |

`speed`, `rise` und `grounded` liefert die Figur oder der Körper. Alle anderen Werte setzt du selbst.

%%code 1%%

Zustände laufen nach der Spieluhr. Tests und Server erleben dieselben Zeitpunkte wie der Bildschirm.

Mit **Body parts** greifen die Arme an, während die Beine weiterlaufen. Du wählst den Knochen, an dem der Körperteil beginnt.

## Hände, Augen und Füße

Setz ein Objekt dorthin, wo die Hand sein soll, füg **Hand or look goal** hinzu und gib den Knochen an. `Reach` beugt den Arm, `Look` dreht den Kopf, und `Foot on the ground` setzt die Füße richtig auf Treppen und Hänge.

## Was sich von selbst bewegt

**Tween** verschiebt, dreht und skaliert ein Objekt zwischen zwei Positionen: Aufzüge, Türen, Sägeblätter. Ist der Körper **Kinematic**, trägt er auch Figuren. Schalte **Start playing** aus, wenn du eine Tür aus dem Code öffnen willst:

%%code 2%%

`play_back()` schließt sie wieder, egal wie weit sie gerade offen ist.

## Papierpuppen

Häng die Teile eines 2D-Körpers untereinander, füg **Puppet** hinzu und schreib die Clips.

%%code 3%%

Gehört die Puppe zu einer Figur, werden die Clips `idle`, `walk`, `jump`, `fall`, `climb` und `swim` automatisch passend gewählt.

## Zwischensequenzen

Füg **Cutscene** hinzu und schreib für jeden Moment eine Zeile. Vorn steht die Sekunde.

%%code 4%%

Die einzelnen Kameraperspektiven sind Objekte in der Szene. Solange gesprochen wird, steht die Zeit still. Wer eine Zwischensequenz überspringt, landet im selben Zustand wie jemand, der sie ganz gesehen hat.
