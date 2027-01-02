<!-- english: ad4d8df8e736 -->
# Performance

## Miss dein Spiel

%%code 1%%

Der zweite Befehl spielt jedes Mal dieselbe Eingabe ab, damit du zwei Versionen vergleichen kannst. In `frames.html` steht danach jeder einzelne Frame: Regeln, Zeichnen und Grafikchip. Dasselbe zeigt dir in Studio der **Profiler**, während du spielst.

Miss immer auf dem Gerät, um das es dir geht. Die Grafikleistung eines schnellen Computers sagt wenig über ein Telefon.

Gibst du einem eigenen Messwert einen Namen, steht er in jedem Bericht:

%%code 2%%

## Unsere Messwerte

Gemessen bei 1920 × 1080 mit High. CPU und Grafik arbeiten parallel, die langsamere Seite bestimmt also die Bildrate. Auf anderen Geräten ergeben sich andere Werte.

| Szene | CPU | Grafik | FPS |
| --- | ---: | ---: | ---: |
| 10.000 Objekte mit Sonne und Schatten | 6,4 ms | 12,2 ms | 84 |
| 3.000 Kisten, die übereinanderfallen | 11,6 ms | 8,4 ms | 87 |
| 64 Lampen ohne Schatten über 1.200 Objekten | 3,7 ms | 9,1 ms | 114 |
| Etwa 100 Objekte mit Himmel, Schatten und Metall | 4,0 ms | 9,4 ms | 111 |

Auf einem iPhone, mit grasbewachsenen Hügeln, einem See und einer Figur:

| Einstellung | FPS |
| --- | ---: |
| Standard | 60, kein verspäteter Frame bei 1.409 |
| 120 angefordert, automatische Auflösung | 118 |

Bei 120 FPS wird das Telefon innerhalb von zwei Minuten heiß, und das System drosselt es. Deshalb starten Spiele mit 60.

## Wenn es langsam ist

1. Sieh nach, welche Seite bremst. Weniger Pixel machen langsame Regeln nicht schneller.
2. Grafik: Schalte **Shadows** bei Lichtern aus, bei denen es niemandem auffällt, verringere **Distance** beim Gras oder nimm `SceneResolution::Auto`.
3. Regeln: Nimm bei vielen Körpern lieber **Box** und **Ball**, und trenne per **Layers**, was sich nie begegnet.
4. Speicher: Bilder mit 4096 Pixeln sieht man selten in voller Größe. `"texture": { "max_edge": 1024 }` in `assets.json` begrenzt ein Bild, `mobile_max_edge` nur auf Telefonen.
