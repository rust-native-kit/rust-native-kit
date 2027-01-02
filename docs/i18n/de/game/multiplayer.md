<!-- english: 4e8a1adcf347 -->
# Mehrspieler

Schreib den Server in der Sprache deiner Wahl. Die Engine übernimmt die Seite des Spiels: mit dem Server sprechen, die anderen zeigen und deine eigenen Bewegungen ohne Warten anzeigen. Jeder Teil funktioniert für sich, und keiner schreibt dir vor, wie deine Nachrichten aussehen.

%%code 1%%

## Verbinden

%%code 2%%

| | Zustellung | Verschlüsselt |
| --- | --- | --- |
| `Link::websocket` | Alles, in der richtigen Reihenfolge | Ja |
| `Link::udp` | Schnell. Manches geht verloren oder kommt in anderer Reihenfolge an. | Nein |
| `Link::quic` | Schnell und verschlüsselt. Manches geht verloren oder kommt in anderer Reihenfolge an. | Ja |
| `Link::open` | Wie du es schreibst, mit gRPC oder jeder anderen Bibliothek auf Basis von Tokio | Wie du es schreibst |

`Link::quic(Quic::new("play.example.com:7000"))` braucht `rnkit game add --quic` und einen Server mit Zertifikat, wie bei einer Website. Jede Nachricht ist ein QUIC-Datagramm, und Bibliotheken dafür gibt es in den meisten Sprachen. Der Server muss denselben Protokollnamen verwenden. Ohne `.protocol(...)` ist das `rnkit-game`. Läuft der Server auf deinem eigenen Computer, übergib sein Zertifikat an `.trust(...)`.

Bricht die Verbindung ab, wird sie von selbst neu aufgebaut. `Open` kommt jedes Mal, also melde dich dort neu an. Was du vor `Open` sendest, ist verloren.

## Die anderen zeigen

`Peers` weiß, wer da ist, und gibt jedem einen Platz. Leg in der Szene für jeden Platz ein Objekt an. Auch bei nur 20 Meldungen pro Sekunde wird die Zeit dazwischen gefüllt, gezeigt mit einer Zehntelsekunde Verzögerung.

%%code 3%%

`Vec3` ist nur ein Beispiel. Speichere, was dein Server schickt, und gib an, wie sich zwei Werte mischen.

## Eigene Bewegungen sofort zeigen

`Predicted` wendet eine Eingabe sofort an und gibt ihr eine Nummer. Sende beides. Der Server antwortet mit seinem Zustand und der Nummer der letzten Eingabe, die darin steckt. Was er noch nicht kennt, wird darauf erneut angewendet, sodass bei einer Korrektur nichts verloren geht.

%%code 4%%

Los geht es mit `Predicted::new(Vec2::ZERO, walk)`. Entscheidet jeder selbst über seine Position, brauchst du das nicht: Sende deine eigene und zeig die der anderen.

## Alle berechnen dasselbe Spiel

Bei einem Kampf, einem Rennen oder einem Ballspiel mit wenigen Spielern sendest du nur die Eingaben. `Together` berechnet das ganze Spiel auf jedem Gerät. Bis die Eingabe eines anderen ankommt, nimmt es an, dass die letzte weitergilt. War es eine andere, geht es zu diesem Tick zurück und rechnet von dort neu, noch vor dem nächsten Bild. Niemand wartet auf einen Server, und am Ende haben alle denselben Zustand.

%%code 5%%

Los geht es mit `Together::new(me, 2, [0, 0], fight).delay(2)`. Der Server reicht die Nachrichten nur weiter und muss die Regeln nicht kennen.

- `settled` ist der letzte Zustand, der sich nicht mehr ändern kann. Entscheide dort, wer gewonnen hat, und spiel dort Töne ab, die stimmen müssen.
- Gleicher Zustand und gleiche Eingaben müssen auf jedem Gerät dasselbe ergeben. Verwende keine Uhr und keine Zufallszahlen von außerhalb des Zustands. Kommazahlen können sich zwischen Computertypen unterscheiden. Rechne also mit ganzen Zahlen, wenn ein Telefon gegen einen PC spielt.
- Der Zustand wird für jeden Tick kopiert, halte ihn also klein. Bei vielen Spielern oder einer großen Welt sendest du besser Positionen.

## Was ankommen muss

Bei UDP und über einen Verbindungsabbruch hinweg bewahrt `Sent` jede Nachricht auf, bis die andere Seite sie hat. `Received` liefert jede Nachricht genau einmal und in der richtigen Reihenfolge. Der Server braucht dafür nur die Nummern.

%%code 6%%

`Newest` ist für den umgekehrten Fall: Es überspringt, was von etwas Neuerem überholt wurde.

## Gut zu wissen

- Prüf auf dem Server, was ein Spieler darf. Ein verändertes Spiel kann alles senden.
- Für eine Frage mit einer Antwort brauchst du keine Verbindung. [`Later`](./code.md) fragt einen Server über HTTP oder gRPC, während das Spiel weiterläuft.
- Nimm `wss://`, sobald Namen oder Passwörter im Spiel sind.
