<!-- english: 854105088990 -->
# DevTools

Sieh dir die laufende App an, finde den Code hinter jeder View und gib Änderungen an einen KI-Assistenten weiter.

Drück im Terminal von `rnkit dev` auf `d`. Aus einem anderen Terminal startest du in derselben App `rnkit devtools`. Die DevTools öffnen sich im Browser und folgen der App auf jeder Plattform, auch auf einem echten Telefon.

## Eine View auswählen

Fahr über das Bild der App und klick. Ein Rahmen zeigt die Größe der View und den Abstand zu ihrer Umgebung. Padding ist grün, Abstände sind violett. Mit einem Doppelklick zoomst du hinein, mit `0` siehst du wieder den ganzen Screen.

Rechts siehst du:

- **Größe und Padding** als Box.
- **Aussehen**: Farben, Ecken, Rahmen, Schrift. Ein Klick auf eine Farbe kopiert sie als Rust-Code.
- **Zustand, dem die View folgt**. Zeigst du auf einen Namen, siehst du alle Views, die demselben Zustand folgen.
- **Code**: die Zeile, in der die View entstanden ist.
- **Press** führt die Aktion eines Buttons in der App aus.

Links steht, was auf dem Screen ist. Zeilen und Spalten, die nur eine View enthalten, bleiben verborgen, bis du **Show layout wrappers** einschaltest.

## Netzwerk

Öffne **Network**, um den [RNKit-Clients](./guide/networking.md) zu folgen. Jede Zeile ist ein abgeschlossener HTTP-Versuch, ein Socket-Ereignis, eine gRPC-Nachricht oder ein beendeter Aufruf. Zeilen desselben Streams haben dieselbe Aufruf-ID. Du kannst ein Protokoll auswählen, nur Probleme zeigen oder die Ansicht anhalten, während du Anfragen vergleichst. Beim Fortsetzen holt sie den Puffer des Prozesses nach. **Clear view** leert nur die Zeilen in diesem Bereich. Die App und andere Inspektoren bleiben unberührt.

Der Host zeichnet höchstens 256 Ereignisse auf. Gezählt werden die Nutzdaten-Bytes, die der Client gesehen hat. Bei einer Zeitüberschreitung, einem Abbruch oder einem Fehlerstatus können das null sein. Wird nach dem Navigieren mehrfach gelesen, hilft ein Blick auf die einzelnen Versuche. Das Label ist ein fester Name für die Operation und sollte keine persönlichen Daten enthalten. URLs, Header, Zugangsdaten, Bodys und freie Fehlertexte werden nicht aufgezeichnet. Aufrufe außerhalb dieser Clients sieht der Rekorder nicht. In Builds ohne Debug-Assertions ist er abgeschaltet.

Dieselben Ereignisse bekommst du mit `rnkit inspect --target web network
--json` oder dem MCP-Werkzeug `rnkit_network`. Das Werkzeug liefert höchstens die letzten 32 Ereignisse.

## Klicks nachvollziehen

Klick oder tipp etwas in der App an. Es erscheint unter **Recent presses**. Klickst du darauf, siehst du den Screen davor und danach, und jede geänderte View blinkt auf. Dazu steht dort, wie viele Eigenschaften aktualisiert und wie viele Views neu erzeugt wurden.

## Die Ebenen ansehen

Mit `L` ziehst du den Screen auseinander, und durch Ziehen drehst du ihn. So siehst du, was über was liegt.

## An eine KI weitergeben

Wähl eine View aus, schreib, was sich ändern soll, und drück die Eingabetaste. Eine Nummer markiert die Stelle. Du kannst beliebig viele Notizen hinzufügen. **Copy for AI** kopiert sie zusammen mit der Codestelle, den aktuellen Werten und dem Zustand hinter jeder View.

Ein Assistent, der [mit der App verbunden ist](start/ai.md), liest die Notizen selbst. Sag ihm: „Sieh dir meine Notizen an.“

## Tasten

| Taste | Was sie tut |
| --- | --- |
| Pfeiltasten | Durch die Liste gehen |
| `Esc` | Auswählen, was die View umgibt |
| `F` | Auf die View zoomen |
| `0` | Den ganzen Screen zeigen |
| `L`, `V` | Ebenen, und zurück zum Screen |
| `N` | Eine Notiz schreiben |
| `/` | Eine View suchen |

## Die Rohdaten lesen

%%code 1%%

Für eine einzelne Instanz nimmst du die IDs von Lauf, Fenster und View aus der aktuellen Sitzung.

%%code 2%%

Pro Runtime läuft höchstens eine Aufzeichnung. Normalerweise sind es bis zu 2.048 Ereignisse und 15 Sekunden, maximal 8.192 Ereignisse und 60 Sekunden. Die ältesten Ereignisse fallen zuerst heraus. `dropped` zählt alle, die aus der Aufzeichnung gefallen sind. Ein nicht leeres `gap` zählt die, die seit dem angefragten Cursor fehlen. Eine neue Aufzeichnung löscht die vorherige.

### Einen Screen beim Wiederverbinden verfolgen

Halte mit `rnkit look` den Scroll-Container, das fokussierte Feld und einen Button in der Nähe fest. Unterbrich den Testserver, während der Screen offen bleibt, und verfolg die Verbindungsversuche unter Network. Stell den Server wieder her und vergleich dieselben Steuerelemente im selben Lauf. Eine neue Container-ID kann erklären, warum die Scrollposition verloren ging. Sieh nach, welche Eingabe von `switch_view` sich geändert hat, bevor du wegen eines neuen Status eine ganze Seite austauschst.

In der Hot-Reload-VM meldet die Uhr der Screen-Aufzeichnung derzeit null. Nimm Sequenznummern und Anzahl der Ereignisse, um Erzeugen und Entfernen zu prüfen. Eine laufende Profilmessung beendest du explizit mit `rnkit inspect stop`. Die Latenz eines Screens misst du in einem nativen Build. Zeiten im Netzwerk benutzen die Uhr des Hosts und sind von dieser Aufzeichnung unabhängig.

## Einbindung in Editoren

Starte im Projekt `rnkit inspect rpc --target web` und tausche über Standardein- und -ausgabe [JSON-RPC-2.0](https://www.jsonrpc.org/specification)-Anfragen in UTF-8 aus. Jede Zeile enthält ein Objekt, mit einem String oder einer Ganzzahl ohne Vorzeichen als ID und benannten Parametern. Die Brücke beantwortet einzelne Anfragen der Reihe nach. Notifications ignoriert sie, Batches unterstützt sie nicht. Eine Diagnoseanfrage darf höchstens 8 KiB groß sein, ihre Antwort 512 KiB.

%%code 3%%

Benutz das gelieferte `result.run` in allen weiteren Aufrufen. Die Protokollversion 3 hat diese Methoden.

| Methode | Pflichtparameter | Optionale Parameter |
| --- | --- | --- |
| `session.open` | keine | keine |
| `window.list` | run | after, limit |
| `tree.snapshot` | run, window | after, limit, revision |
| `view.inspect` | run, window, view | keine |
| `state.dependencies` | run, window, view | keine |
| `profile.start` | run | duration_ms, capacity |
| `profile.stop` | run | keine |
| `trace.since` | run | after, limit |
| `network.since` | run | after, limit |
| `screen.read` | run, window | after, limit, revision |
| `screen.image` | run, window | keine |
| `input.press` | run, window, view | keine |
| `input.edit` | run, window, view, text | keine |
| `input.adjust` | run, window, view, value | keine |

Eine Seite umfasst 1–128 Einträge. Ist `next` nicht null, übergibst du es als `after` der nächsten Seite. Bei einem Baum kommt die Revision aus der ersten Antwort dazu. Bei `STALE_SNAPSHOT` verwirfst du unvollständige Seiten. Bei `STALE_VIEW` oder `STALE_WINDOW` liest du das betroffene Fenster oder die Instanz neu. Bei `STALE_RUN` beginnst du wieder mit `session.open`. Ein Abhängigkeitsbericht enthält Summen und bis zu 128 Bindungen und 512 Kanten. Prüf die Summen, bevor du annimmst, dass alle Lesezugriffe aufgeführt sind. `screen.image` kann mit `IMAGE_PENDING` antworten, solange eine Plattform noch zeichnet. Frag dann einen Moment später noch einmal. Windows antwortet mit `IMAGE_UNSUPPORTED`. Siehe die [Übertragungstypen](../crates/rnkit-inspect-protocol/src/lib.rs) und den [Client-Test](../tools/rnkit/check-stdio.cjs).

Bei `network.since` liest du `result.page.events`. Solange es weitere Seiten gibt, nimmst du `result.page.next` als `after`, danach `result.page.cursor` für die nächste Abfrage. `dropped` zählt Ereignisse, die aus dem begrenzten Puffer gefallen sind. Bei einem neuen Lauf beginnst du wieder bei null. Der Netzwerkpuffer ist vom Profiler unabhängig und braucht kein `profile.start`.

## Nur lokaler Zugriff

DevTools und Web-Vorschau sind nur auf diesem Computer erreichbar. Die [Verbindung zu einem gekoppelten iPhone](sdk.md#choose-a-development-device) benutzt den privaten Entwicklertunnel. Die Adresse enthält einen Schlüssel für eine Sitzung. Gib sie nicht weiter, und öffne den Port nicht über einen öffentlichen Tunnel.

DevTools, `rnkit look` und die KI-Werkzeuge zeigen, was die App zeigt: Texte, Bilder und was du in ein Feld getippt hast. Nimm Testdaten, wenn du deinen Bildschirm teilst oder einen Assistenten die App lesen lässt. In `rnkit build` und `rnkit run` ist nichts davon enthalten.

## Die Laufzeitmessung nachstellen

Nimm im Checkout des Frameworks für beide instrumentierten Vergleiche denselben Optimizer und dieselben Assertions.

%%code 4%%

Der [Benchmark](../crates/rust-native-kit/examples/inspection_cost.rs) benutzt einen Renderer, der alles verwirft, zwei Zustandsänderungen pro Klick, ein einzelnes Label und denselben eingehängten Baum. Er meldet Median und p95 über Batches von 1.000 Klicks, mit wartendem, laufendem und beendetem Rekorder. Übertragung, UI-Layout und Zeichnen sind in den Zahlen nicht enthalten.

## Einen nativen Rebuild verstehen

Ein privater, benannter Import wie `use rust_native::fit_box;` kann Teil eines Screen-Updates bleiben, solange ihn nur Builder von Screens und Komponenten benutzen. Gemeinsame Hilfsfunktionen, Re-Exports, Wildcard-Imports, mögliche Trait-Auflösung und Module mit ungelösten Unterabhängigkeiten fließen vorsichtshalber in den nativen Schlüssel ein. Die CLI sammelt dicht aufeinanderfolgende Speichervorgänge, bevor sie neu baut, und nennt nach Möglichkeit die geänderte Deklaration samt Zeile. Bei Screen-Updates läuft der Prozess weiter, ein nativer Start beginnt einen neuen. Fehlt die Bestätigung des lokalen Gasts, hol die App nach vorn und drück `r`, um einen vollständigen Gast zu schicken, oder `R` für einen Neustart.
