<!-- english: b6753f7ca1e3 -->
# Eine eigene Engine

Das Paket `rnkit-gl` ist eine View, in die deine eigene Engine unter iOS und Android mit OpenGL ES 3 zeichnet. Nimm es für eine Karte, ein Spiel, Stiftzeichnungen oder die Bilder eines Codecs. Für Linien und Formen einer normalen App ist [`canvas`](./drawing.md) einfacher.

%%code 1%%

Kontext, Framebuffer und Bildschirmtakt gehören dem Paket. Was du zeichnest, weiß es nicht.

## Zeichnen

%%code 2%%

`draw` läuft, wenn sich Szene oder Größe ändert, nicht in jedem Frame. Der Framebuffer ist gebunden und der Viewport gesetzt. Wo nichts gezeichnet wird, ist die View durchsichtig.

Alle Views mit derselben Art von Engine teilen sich eine Engine und einen Kontext. Eine Textur wird deshalb nur einmal geladen. `surface` ist die Nummer der View. Was zu einer View gehört, legst du unter dieser Nummer ab und vergisst es in `close`.

| Antwort von `draw` | |
| --- | --- |
| `Frame::Done` | Die View zeigt die ganze Szene |
| `Frame::Again` | Sie zeigt alles, aber ein zweiter Durchgang wäre besser |
| `Frame::Partial` | Ein Teil fehlt noch. Der nächste Frame macht weiter |
| `Frame::Lost` | Die Engine ist nicht mehr zu gebrauchen. Das Kit öffnet eine neue |

Mit `Partial` hält eine große Szene den Bildschirm nicht auf: Lade, was in ein paar Millisekunden passt, und antworte mit `Partial`, bis alles da ist.

## Bewegung im Takt des Bildschirms

Bewegt sich die Szene, antworte in `Engine::moves` mit `true`. Die View schickt dann über `tick` die Zeit jedes Frames in Millisekunden. Lass den Screen dort die Szene ändern, und antworte mit `false`, sobald sich nichts mehr bewegt. Eine View, die ständig fragt, kostet Akku.

## Pixel ohne View

`rnkit_gl::pixels::<Paint>(page, width, height).await` zeichnet eine Szene in den Speicher, etwa für ein Vorschaubild oder eine Datei. Die Engine antwortet mit `Engine::pixels`: vier Bytes pro Pixel ab links oben, die Farben mit Alpha multipliziert. Ruf es aus einer `async`-Funktion mit [`#[api]`](./api-functions.md) auf.

## Wenn das System den Kontext wegnimmt

Android und iOS können dir den Kontext wegnehmen, vor allem im Hintergrund. Das Kit ruft dann `lost` auf, verwirft die Engine, öffnet eine neue und zeichnet noch einmal. Lösch nach `lost` keine Texturen oder Programme: Ihre Nummern gehören niemandem mehr oder schon dem nächsten Kontext.

## Threads

iOS ruft die Engine auf dem Hauptthread auf. Android hat für jede Art von Engine einen eigenen Thread. Dorthin wandert die Szene, deshalb muss sie `Send` sein. Leg die Engine selbst nicht in Statics ab.

Andere Systeme zeigen eine leere View, und `pixels` antwortet mit `None`.
