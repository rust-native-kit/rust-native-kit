<!-- english: 75145d672acf -->
# Spiel in einer App

Ein Spiel kann auch einfach eine View in einer App mit [Rust Native Kit](/) sein, zwischen normalen Buttons und Listen.

%%code 1%%

`--dry-run` zeigt dir vorab, was geändert würde. Deine Screens bleiben unberührt.

%%code 2%%

- Das Spiel startet, wenn die View erscheint, und endet, wenn sie verschwindet.
- Geht die App in den Hintergrund, pausiert es und macht später an derselben Stelle weiter.
- Kann das Laden einer Szene fehlschlagen, nimm `try_game_view` und zeig in dem Fall eine Meldung.
- Eine View kann ständig zeichnen, nur bei Änderungen oder gar nicht. Ein Brettspiel, das auf den nächsten Zug wartet, soll das Telefon nicht warm werden lassen.

Auf iPhone, Android, macOS und Windows zeichnet der Grafikchip die View direkt, ganz ohne Browser.
