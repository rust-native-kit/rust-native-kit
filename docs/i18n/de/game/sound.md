<!-- english: f70e2170606b -->
# Sound

Trag eine WAV- oder Ogg-Vorbis-Datei mit dem Typ `audio` in `assets.json` ein. Wähle dann ein Objekt aus, such den Sound in **Project** und drück auf **Assign**. Für einen Wasserfall oder Musik reicht das schon.

## Aus dem Code

%%code 1%%

Es gibt fünf Gruppen: `Music`, `Effects`, `Voice`, `Ambience` und `Ui`. Jede hat eine eigene Lautstärke, die du im Optionsmenü anbieten kannst. Gleichzeitig laufen bis zu 32 Sounds. Sollen es mehr sein, haben wichtige und laute Vorrang.

## Sound im Raum

Ein Sound mit einer Position wird mit der Entfernung leiser und kommt aus der richtigen Richtung. Setz dafür einen **Audio listener** auf die Kamera oder die Spielfigur.

| Komponente | Wofür |
| --- | --- |
| Reverb zone | Hallen und Höhlen. **Decay** ist die Zeit, bis der Hall verklungen ist. |
| Sound zone, High cut 500 | Unter Wasser |
| Sound zone, Low cut 400 und High cut 3000 | Radio, Telefon |
| Sound zone, Quieter by 0.6 while `voice` plays | Musik, die leiser wird, wenn jemand spricht |

Wände können einen Sound dämpfen. Was im Weg ist, sagt dein Spiel:

%%code 2%%

## Rhythmusspiele

`SongClock` richtet sich nach dem Ton, der wirklich zu hören ist, nicht nach der Uhr des Computers. `Lane` bewertet, wie gut ein Tastendruck im Takt war.

%%code 3%%

Gib den Spielern eine Einstellung für die Verzögerung ihrer Kopfhörer.
