<!-- english: b442d6527ded -->
# Das Projekt

%%code 1%%

Studio und dein Code arbeiten mit denselben Dateien. Alles ist Text, du kannst Änderungen also vergleichen und zusammenführen.

## game.json

%%code 2%%

`simulation_hz` gibt an, wie viele Schritte die Spieluhr pro Sekunde macht, 60 oder 120. Die Bildrate des Bildschirms kann davon abweichen.

## assets.json

Jede Datei hat eine ID, und überall sonst wird nur diese ID benutzt. So kannst du eine Datei verschieben oder austauschen, ohne eine Szene anzufassen.

%%code 3%%

- Modelle sind GLB-Dateien.
- Sounds sind WAV oder Ogg Vorbis.
- Die eingebaute Schrift enthält nur lateinische Buchstaben und Ziffern. Eine eigene mit der ID `font` ersetzt sie. Fehlende Zeichen kommen vom Gerät.

Beim Build werden Bilder in ein Format umgewandelt, das der Grafikchip direkt liest: BC7 und BC5 auf Computern, ASTC auf Telefonen. Das spart drei Viertel des Speichers.

## Mehrere Szenen

%%code 4%%

Einen Übergang zur nächsten Szene baust du mit einem Objekt, das einen **Rigid body** mit **Fixed** und **Sensor** und zusätzlich **Level exit** hat. Trag bei **Open level** zum Beispiel `cave` ein. Bleibt das Feld leer, startet dieselbe Szene neu. Mit **Change** wählst du den Übergang: abblenden, einen Kreis schließen oder wischen.

Aus dem Code rufst du `open_level` an deiner `ProjectScene` auf:

%%code 5%%

Eigene Felder in `ProjectScene` behalten dabei ihre Werte. Dort ist also der richtige Platz für Punktestand oder Inventar. Positionen, Physik und Menüs beginnen von vorn.

Führt eine Tür zu einer Szene, die es nicht gibt, bricht der Build mit einem Fehler ab und nennt ihren Namen.

## Objekte wiederverwenden

Wähle ein Objekt aus und klick unter **Prefabs** auf **Export**. Das Objekt und alles darunter landet in einer Datei. Jede Kopie, die du in eine Szene setzt, bleibt mit dieser Datei verknüpft: Änderst du sie, ändern sich alle Kopien. Werte, die du in einer einzelnen Kopie angepasst hast, bleiben erhalten.
