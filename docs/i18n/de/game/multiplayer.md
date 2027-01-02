<!-- english: d5d0882bd968 -->
# Mehrspieler

%%code 1%%

Das startet einen Server und zwei Fenster auf deinem Computer. Beweg dich in einem und schau im anderen zu.

## Wer entscheidet

Die eigentliche Partie läuft auf dem Server. Der Client zeigt deine eigenen Bewegungen sofort und korrigiert sie, wenn der Server zu einem anderen Ergebnis kommt. Die anderen Spieler siehst du minimal verzögert, damit sie sich flüssig bewegen.

| Datei | Inhalt |
| --- | --- |
| `rules/src/lib.rs` | Die Regeln. Server und Clients führen denselben Code aus. |
| `server/src/main.rs` | Wer mitspielen darf, was jeder sehen darf, was gespeichert wird |
| `src/multiplayer.rs` | Die Verbindung und die Darstellung der anderen |

Wie sich Spieler bewegen, änderst du in den Regeln unter `Position::apply`. Was jemand nicht sehen darf, etwa einen Gegner hinter einer Wand, lässt du auf dem Server aus `view` weg. Was ein Client nie bekommen hat, kann er auch nicht anzeigen.

## Eine schlechte Verbindung testen

%%code 2%%

Der erste Befehl verliert und verzögert Pakete, der zweite unterbricht die Verbindung kurz. Beide lassen zwei Clients ohne Fenster spielen und vergleichen, was sie sehen.

## Über das Internet

%%code 3%%

Ausgegeben werden ein Fingerabdruck und der Befehl für den anderen Computer. Die Verbindungen laufen über QUIC mit TLS 1.3, alles ist also verschlüsselt. Damit der Server von außen erreichbar ist, braucht er eine öffentliche Adresse oder einen offenen UDP-Port 7777. Direkt miteinander können sich Spieler nicht verbinden.

In `server/data` liegen der geheime Schlüssel und alle Spielstände. Mach ein Backup davon und leg den Ordner nie in ein öffentliches Repository. Geht der Schlüssel verloren, finden bereits veröffentlichte Spiele ihren Server nicht mehr.

| Anmeldung über | Wofür | Damit |
| --- | --- | --- |
| Das Gerät | Kleine Spiele ohne Konto | `Gate::devices()`, wie in einem neuen Projekt |
| Ein Ticket | Spiele mit eigenem Login | Dein Login-Server stellt es mit `TicketKey::issue` aus |
| Ein vorhandenes Token | Dienste, die schon eines haben | `Gate::default().check_with(..)` |

Das Geheimnis eines `TicketKey` gehört niemals ins Spiel.

Bricht die Verbindung ab, bleibt der Platz 20 Sekunden reserviert, und der Spieler kommt automatisch zurück. Wer zu viel sendet, wird getrennt. Außerdem kann eine einzelne Adresse nicht die ganze Warteschlange der Anmeldung belegen. Für einen offenen Server mit Geräteschlüsseln solltest du `OnlineConfig::places` setzen.

## Wie viele Spieler

In einem Test im Heimnetz bewegten sich 20 Sekunden lang 256 Spieler mit 60 Schritten pro Sekunde auf einem Mac mini mit M4. Niemand flog raus. Ein Schritt dauerte im 99. Perzentil 1,35 ms. Die Regeln bestanden allerdings nur aus Bewegung, ein echtes Spiel musst du also selbst messen:

%%code 4%%

Mit vielen Spielern über das offene Internet wurde das noch nicht getestet, und außerhalb des Projekts hat noch niemand die Sicherheit geprüft. Plane beides vor einem großen Start ein.
