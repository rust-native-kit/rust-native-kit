<!-- english: cd5f2a846b7a -->
# Licht und Landschaft

![Kugeln aus Metall und Kunststoff, eine Treppe und Kieselsteine vor einer Wand unter blauem Himmel](/game/materials.webp)

## Himmel und Sonne

Ein neues 3D-Projekt enthält ein Objekt **World** mit **Environment** und **Picture** sowie eine **Sun**. Drehst du die Sonne, wechseln Himmel, Licht und Spiegelungen vom Mittag bis zum Sonnenuntergang.

| Environment | Was es bewirkt |
| --- | --- |
| Sky from the sun | Ein echter Himmel statt einer einzelnen Farbe |
| Ambient light | Licht von allen Seiten |
| Fog | Farbe des Nebels, wo er beginnt und ab wo man nichts mehr sieht |
| Light beams | Staub in der Luft macht Lichtstrahlen sichtbar. In einem Raum kostet das etwa ein Drittel mehr. |

Es gibt Punktlichter, Spotlights und Sonnen. Mit **Shadows** wird die Szene für ein Licht noch einmal gezeichnet, bei einem Punktlicht sogar sechsmal. Schalte Schatten also nur ein, wo man sie auch sieht. Eine Szene kann bis zu 256 Lichter haben.

%%code 1%%

## Bildnachbearbeitung

**Picture** ist der letzte Schritt, bevor das Bild auf den Bildschirm kommt: Tonemapping, Leuchten, dunkle Ränder, Farben, Fokus und Bewegungsunschärfe. Mit `player.set_picture(picture)` änderst du das im laufenden Spiel, etwa um die Welt hinter einem Menü unscharf zu zeichnen. Menüs und Text bleiben dabei scharf.

## Hügel, Gras und Wasser

- **Create → Add 3D terrain** legt ein Gelände an und gibt dir einen Pinsel. U hebt an, J senkt ab, K glättet, L ebnet ein, und B malt einen von vier Untergründen. **Hills** erzeugt mit einem Klick eine ganze Landschaft. Kollisionen entsprechen genau dem, was man sieht.
- **Create → Add grass or scattered models** bewächst den Boden. Gras gibt es nur auf dem ersten Untergrund. Malst du einen Weg, verschwindet es dort. Mit einem Modell verteilst du stattdessen Bäume oder Felsen.
- **Create → Add water** füllt ein Tal mit Wasser. Gegenstände treiben, Boote liegen ruhig, und Figuren schwimmen.

%%code 2%%

## Materialien

Wähle eine Form aus, dann in **Project** ein Bild, und klick auf **Assign**. Zu `brick_color` werden `brick_normal` und `brick_arm` automatisch gefunden. Die Größe des Musters gibst du in Metern an. Eine längere Wand bekommt also mehr Ziegel und keine größeren.

Mit **Reflections** spiegelt eine Oberfläche, was gerade auf dem Bildschirm zu sehen ist, etwa nasse Straßen oder Marmor. Für Metall in einem Raum wählst du **Create → Add reflection probe for a room** und passt den Quader an die Wände an.

![Metallkugeln in einem roten Raum, in denen sich die Wände spiegeln](/game/room.webp)

Schilder, Moos und Brandflecken bringst du mit **Create → Add decal on a surface** auf jede Oberfläche.

## Partikel

Rauch, Funken und Regen entstehen mit einem **Effect** an einem Objekt. Du stellst ein, wie viele Partikel es gibt, wohin sie fliegen, wie lange sie leben und von welcher Farbe zu welcher sie wechseln. Effekte benutzen einen eigenen Zufallsgenerator und beeinflussen deshalb nie die Spielregeln.

## 2D

- Es gibt Spritesheets mit Raster und Kachelkarten mit Kollision. Passt eine Karte nicht in den Speicher, wird sie stückweise geladen, während sich die Kamera bewegt.
- **Point light** und **Spot light** funktionieren auch in 2D. Wände und Kacheln werfen Schatten.

## Die Performance im Griff

Biete im Menü deines Spiels `SceneQuality` an. Damit ändern sich Schatten, Gras, Spiegelungen und Effekte gemeinsam. Computer beginnen mit High, Telefone mit Balanced.

%%code 3%%

Menüs und Text behalten immer die volle Auflösung. **Draw distance** blendet kleine Dinge in der Ferne aus oder ersetzt ein Modell durch ein einfacheres.
