<!-- english: bb223f3743fc -->
# Audio-Samples und Videodateien

Mit dem Paket `rnkit-av` bekommt deine App die Samples des Mikrofons, spielt selbst erzeugte Samples ab und schreibt Videos aus Pixeln. Willst du eine Datei abspielen oder in eine aufnehmen, nimm [`rnkit-media`](./media.md).

%%code 1%%

Es läuft unter iOS, macOS und Android. Andere Systeme antworten mit `AvError::Unsupported`.

## Aufnehmen

%%code 2%%

%%code 3%%

Die Samples kommen in einem Kanal und in der Rate, die du angibst, egal womit das Gerät aufnimmt. `heard()` zählt sie. Ruf es hin und wieder auf, etwa für eine Uhr auf dem Bildschirm: Unter iOS geht es dadurch auch weiter, wenn ein Anruf das Mikrofon belegt hatte. Droppst du `voice`, wird alles verworfen.

## Samples abspielen

%%code 4%%

Die Closure läuft auf einem eigenen Audio-Thread, wann immer das Gerät Nachschub braucht. Sie füllt alle Samples, die sie bekommt, mit Werten von -1 bis 1. Warte darin auf nichts: keine Dateien, kein Netzwerk und keine Sperre, die ein anderer Thread länger hält.

Das zweite Argument ist die Zeit, bis das erste dieser Samples zu hören ist. Ein Player zeigt das zugehörige Bild erst nach dieser Zeit, sonst laufen Lippen und Stimme auseinander. Bei Bluetooth-Kopfhörern ist sie lang.

## Ein Video schreiben

%%code 5%%

Das Ergebnis ist ein MP4 mit H.264 und AAC, geschrieben vom Encoder des Geräts. Bilder bestehen aus Rot, Grün, Blau und einem Byte, das nicht gelesen wird. Der Ton hat zwei Kanäle mit `FILM_RATE`.

- Arbeite in einem eigenen Thread. `picture` und `sound` warten, solange der Encoder beschäftigt ist. Ob sie gerade warten müssten, sagen dir `takes_picture` und `takes_sound`. So kannst du in der Zwischenzeit schon das nächste Bild zeichnen.
- Halte den Ton dem Bild etwas voraus. Manche Encoder nehmen vom einen nichts mehr an, bevor sie das andere haben.
- `AvError::Unsupported` bedeutet, dass das Gerät keinen Encoder für diese Größe hat. Versuch es mit einer kleineren.
- Droppst du ein Video vor `finish`, wird seine Datei gelöscht.

`decode_sound(path)` liest eine Audiodatei oder den Ton eines Videos in Samples für `FilmWriter::sound`.
