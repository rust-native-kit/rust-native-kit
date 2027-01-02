<!-- english: cd09a82ba1c2 -->
# Schrift und Bilder als Pixel

Das Paket `rnkit-raster` misst und zeichnet Buchstaben mit den Schriften des Systems und liest Bilddateien. Es ist für Apps, die ihre Pixel selbst auf den Bildschirm bringen, etwa mit [`rnkit-gl`](./gl.md). Für Text auf einem normalen Screen brauchst du es nicht.

%%code 1%%

## Eine Zeile messen

%%code 2%%

Alle Maße gelten für Buchstaben der Größe 1. Multiplizier sie mit der Größe. Die Buchstaben stehen bei jeder Größe an denselben Stellen. Eine Zeile, die du einmal umbrochen hast, bleibt also bei jeder Zoomstufe gleich.

`positions` enthält eine Stelle für jede UTF-16-Einheit und eine für das Ende. Die Einheiten eines Zeichens, etwa eines Emojis, teilen sich eine Stelle.

Kennt das System eine Familie nicht, nimmt es seine eigene Schrift. Schriften in `assets/fonts` der App sprichst du [mit ihrer Familie](./fonts.md) an.

## Eine Zeile zeichnen

%%code 3%%

`left` und `top` führen vom Anfang der Grundlinie zum ersten Pixel. Jedes Pixel ist ein Byte, das sagt, wie viel davon bedeckt ist. Eine Textur reicht deshalb für jede Farbe. Bei Emojis ist `color` true, und ein Pixel hat vier Bytes.

Behalte, was du gezeichnet hast. Eine Textur mit den Buchstaben einer Seite ist viel schneller, als sie in jedem Frame neu zu zeichnen.

## Ein Bild lesen

`decode(file, width, height)` liefert ein Bild in genau der Größe, die du verlangst. `decode_photo(file, most)` dreht ein Foto so, wie es aufgenommen wurde, und behält seine Proportionen bei ungefähr `most` Pixeln. Beide nehmen die Bytes der Datei und lesen, was das System liest: auf aktuellen Geräten PNG, JPEG, GIF, WebP und HEIC. Bei allem anderen antworten sie mit `None`.

Bei einem großen Foto sind beide langsam. Ruf sie in einem eigenen Thread auf.

## Andere Systeme

macOS, Windows und das Web messen Buchstaben mit einem Durchschnittswert, zeichnen nichts und lesen keine Bilder. Ein Test auf deinem Computer kann ein Layout durchrechnen, es aber nicht mit einem Gerät vergleichen.
