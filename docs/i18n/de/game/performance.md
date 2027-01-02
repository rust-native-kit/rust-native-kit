<!-- english: c546d87a69ca -->
# Performance

## Miss dein Spiel

%%code 1%%

Der zweite Befehl spielt jedes Mal dieselbe Eingabe ab, damit du zwei Versionen vergleichen kannst. In `frames.html` steht danach jeder einzelne Frame: Regeln, Zeichnen und Grafikchip. Dasselbe zeigt dir in Studio der **Profiler**, während du spielst.

Miss immer auf dem Gerät, um das es dir geht. Die Grafikleistung eines schnellen Computers sagt wenig über ein Telefon.

Gibst du einem eigenen Messwert einen Namen, steht er in jedem Bericht:

%%code 2%%

## Wenn es langsam ist

1. Sieh nach, welche Seite bremst. Weniger Pixel machen langsame Regeln nicht schneller.
2. Grafik: Schalte **Shadows** bei Lichtern aus, bei denen es niemandem auffällt, verringere **Distance** beim Gras oder nimm `SceneResolution::Auto`.
3. Regeln: Nimm bei vielen Körpern lieber **Box** und **Ball**, und trenne per **Layers**, was sich nie begegnet.
4. Speicher: Bilder mit 4096 Pixeln sieht man selten in voller Größe. `"texture": { "max_edge": 1024 }` in `assets.json` begrenzt ein Bild, `mobile_max_edge` nur auf Telefonen.
