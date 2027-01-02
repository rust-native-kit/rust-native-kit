<!-- english: d1d9155c22c2 -->
# Physik

Füg einem Objekt die Komponente **Rigid body** hinzu.

| Motion | Wofür |
| --- | --- |
| Dynamic | Alles, was fällt und sich anstoßen lässt |
| Fixed | Böden und Wände |
| Kinematic | Was sich auf seiner eigenen Bahn bewegt und anderes mitnimmt: Aufzüge, Türen |

Ein **Sensor** registriert andere Objekte, ohne sie aufzuhalten. Das passt für Münzen, Ziele und Fallen. 2D- und 3D-Objekte kollidieren nie miteinander.

## Anstoßen und reagieren

%%code 1%%

`contacts` kostet nur dann Rechenzeit, wenn du es abfragst.

## Die Kollisionsform

| Form | Wofür | Zeit für 400 Objekte |
| --- | --- | ---: |
| Box | Die meisten Dinge | 0,55 ms |
| Ball | Viele kleine Dinge | 0,66 ms |
| Cylinder | Fässer, Säulen | 1,60 ms |
| Hull of the model | Felsen, Möbel | 3,32 ms |
| Every triangle | Fester Boden mit Höhlen und Mulden | |

Angegeben ist der Median eines Schritts bei 60 Hz auf einem MacBook Pro mit M1 Pro. Die Objekte liegen dabei auf einem unebenen Boden aus 8.192 Dreiecken.

**Auto fit** passt die Kollisionsform an eine Form oder ein Bild an. Bei einem Tisch oder Auto fügst du untergeordnete Objekte mit einem **Collider** hinzu. Sie gehören dann zum nächsten Körper über ihnen.

## Gelenke

Füg ein **Joint** hinzu und wähle, womit es verbunden ist. Wählst du nichts aus, hängt es fest in der Welt.

| Gelenk | Wofür |
| --- | --- |
| Hinge | Türen, Räder, Pendel |
| Slider | Aufzüge, Schubladen |
| Ball | Ketten, Puppen |
| Fixed | Teile, die abbrechen können |
| Rope | Ein maximaler Abstand |
| Spring | Federungen, elastische Verbindungen |

Hinge und Slider können einen Anschlag und einen Motor haben. Für jedes Gelenk lässt sich mit **Break force** eine Kraft in Newton festlegen, bei der es bricht.

%%code 2%%

Ein Motor mit Geschwindigkeit 0 wirkt als Bremse.

## Wenn sich etwas seltsam verhält

- **Es fällt durch den Boden.** Beide Seiten brauchen einen Körper derselben Dimension, und **Layers** und **Mask** müssen auf beiden Seiten zusammenpassen. `rnkit game doctor` prüft das für dich.
- **Es ist schnell und fliegt durch eine Wand.** Schalte für dieses Objekt **CCD** ein.
- Halte in Studio mit **Pause** an und wähl das Objekt aus. Orange Linien zeigen, wo es etwas berührt und wie stark.

Große Stapel werden auf bis zu vier Threads berechnet. Das Ergebnis ist mit jeder Zahl von Threads dasselbe.
