<!-- english: c718dc529e2c -->
# Mit einem KI-Assistenten arbeiten

Lass Claude Code, Cursor oder einen anderen Assistenten deine App schreiben, sie ansehen und die eigene Arbeit prüfen.

Eine neue App ist darauf schon vorbereitet. Hast du bereits eine, führ in ihrem Ordner das hier aus:

%%code 1%%

Damit kommen eine Anleitung und eine Verbindung dazu. Was du selbst in diese Dateien geschrieben hast, bleibt stehen.

| Datei | Wofür sie da ist |
| --- | --- |
| `AGENTS.md` | Die Anleitung: wie man einen Screen schreibt, was oft schiefgeht und wie man die Arbeit prüft |
| `CLAUDE.md` | Verweist Claude Code auf die Anleitung |
| `.mcp.json` | Verbindet Claude Code mit der laufenden App |
| `.cursor/mcp.json` | Verbindet Cursor mit der laufenden App |

## Probier es aus

1. Starte `rnkit dev web` oder eine andere Plattform und lass es laufen.
2. Starte deinen Assistenten im Ordner der App. Vielleicht fragt er, ob er die `rnkit`-Werkzeuge benutzen darf.
3. Bitte ihn um etwas Sichtbares: „Mach den Button auf dem Home-Screen grün und zeig mir den Screen.“

Der Assistent ändert den Code, die offene App lädt neu, und er sieht sich das Ergebnis an.

## Um eine Netzwerkfunktion bitten

Die erzeugten Projektanweisungen beschreiben die fünf optionalen [Netzwerkpakete](../guide/networking.md). Eine gute Aufgabe für einen Coding-Assistenten sagt genau, was der Server erwartet und was zu prüfen ist.

> Benutze den vorhandenen Endpunkt für Titel. Leg die Anfrage in `src/api.rs`
> und den Cache in ein Modell, das sich die beiden Buch-Screens teilen. Nimm
> den Account in den Schlüssel auf. Lass den Scroll-Container beim Aktualisieren
> eingehängt. Prüfe, dass zwei gleichzeitige Lesezugriffe ein GET senden, ein
> neuer Versuch nach einer Offline-Phase klappt und das Abmelden die Daten
> löscht. Zeig das Ergebnis von `rnkit_network` ohne Zugangsdaten.

Lass vor dem Schreiben von Code `rnkit api QueryCache::query --common --json` nachschlagen. Das Ergebnis enthält das nötige Feature, die Signatur, den Ort im Quellcode, ein Beispiel und einen Link zur Anleitung. Prüf auch, welche Ziele die App hat: Ein gRPC-Aufruf aus dem Browser braucht einen gRPC-Web-Endpunkt. Ein Stream im Hintergrund braucht einen Besitzer und eine Regel, wann er abgebrochen wird. Erfundene Endpunkte, Erfolgsantworten und Plattform-Klebecode haben hier nichts verloren.

## Was der Assistent kann

| Werkzeug | In einer Shell | Was es tut |
| --- | --- | --- |
| `rnkit_look` | `rnkit look --picture screen.jpg` | Zeigt den Screen: ein Bild und zu jeder View Text, Position, Farben, Zustand und Codezeile |
| `rnkit_press` | `rnkit press "Save"` | Drückt einen Button und meldet, was sich geändert hat |
| `rnkit_type` | `rnkit type "Email" "a@b.c"` | Schreibt Text in ein Feld |
| `rnkit_set` | `rnkit set "Volume" 40` | Verstellt einen Schalter, Slider oder Picker |
| `rnkit_network` | `rnkit inspect --target web network --json` | Zeigt die letzten HTTP-, WebSocket- und gRPC-Metadaten aus dem Debug-Host. Als Ziel gibst du das laufende an |
| `rnkit_logs` | `rnkit logs` | Liest Ausgaben, Panics und das Ergebnis des letzten Neuladens |
| `rnkit_notes` | `rnkit notes` | Liest die Notizen, die du in den DevTools hinterlassen hast |
| `rnkit_api` | `rnkit api button --common` | Findet die echte Signatur einer Funktion |
| `rnkit_context` | `rnkit context` | Listet Plattformen und Quelldateien der App auf |

Ein Assistent ohne MCP kann die Shell-Befehle benutzen. Windows liefert noch kein Bild, dort liest der Assistent die Liste.

## Zeig, was du meinst

Drück im Terminal von `rnkit dev` auf `d`, um die [DevTools](../devtools.md) zu öffnen. Wähl eine View aus, schreib „hier weniger Abstand“ und sag dem Assistenten: „Sieh dir meine Notizen an.“ Er bekommt die View, ihre Codezeile und die aktuellen Werte.

## Andere Assistenten

Jeder MCP-Client kann `rnkit mcp` im Ordner der App starten. Die Verbindung läuft über Standardeingabe und Standardausgabe.

%%code 2%%

Laufen mehrere Apps gleichzeitig, ergänzt du die Argumente um `"--target", "web"`. In einen Chat ohne Werkzeuge kopierst du [llms.txt](https://rnkit.dev/llms.txt) oder die längere [llms-full.txt](https://rnkit.dev/llms-full.txt).

## Privatsphäre

Die Werkzeuge funktionieren nur, solange `rnkit dev` läuft, und nur auf deinem Computer. Der Assistent sieht Texte und Bilder der App, nimm also Testkonten und Testdaten. Ein Release-Build enthält keines dieser Werkzeuge.
