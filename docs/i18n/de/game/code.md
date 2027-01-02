<!-- english: d00d3449595a -->
# Wie ein Spiel aufgebaut ist

Ein Spiel ist ein Struct, das `GameScene` implementiert. Bei jedem Schritt der Spieluhr wird `update` aufgerufen.

%%code 1%%

In einem neuen Projekt heißt dieses Struct `ProjectScene`. Es kümmert sich auch schon um mehrere Szenen, Dialoge, Inventar und Sound. Deine eigenen Felder fügst du einfach dort hinzu.

## Zwei Uhren

Die Regeln laufen 60- oder 120-mal pro Sekunde Spielzeit. Der Bildschirm zeichnet in seinem eigenen Takt. Zwischen zwei Schritten berechnet die Engine Zwischenpositionen, damit Bewegungen bei jeder Bildrate flüssig aussehen.

Deshalb bekommt `update` auch nicht die Zeit seit dem letzten Frame. `ctx.delta()` ist die Länge eines Schritts und immer gleich. Ein Sprung ist auf einem langsamen Telefon genauso hoch wie auf einem schnellen Computer.

## ScenePlayer

Der Player enthält die laufende Szene. Was du daran änderst, landet nicht in der gespeicherten Datei.

| Du willst | Aufruf |
| --- | --- |
| Ein Objekt finden | `doc.find("Door")`, einmal am Anfang |
| Seine Position lesen | `player.node(id)` |
| Es bewegen | `player.move_by(id, offset)`, `player.set_local(id, transform)` |
| Es ausblenden | `player.set_visible(id, false)` |
| Einen Körper anstoßen | `player.apply_impulse(id, impulse)` |
| Wissen, was sich berührt | `player.collisions()`, `player.touching(id)`, `player.contacts(id)` |
| Licht, Wasser oder eine Oberfläche ändern | `player.set_light(..)`, `player.set_water(..)`, `player.set_surface(..)` |
| Wissen, ob ein Button geklickt wurde | `player.ui().clicked(button)` |

In Studio kopiert **Copy Rust** die passende Zeile, um das ausgewählte Objekt zu finden.

## Mit der umgebenden App sprechen

Ein `Command` kommt von außen ins Spiel, ein `Event` geht vom Spiel nach außen. Beides wird unter [Spiel in einer App](./apps.md) benutzt.

%%code 2%%

## Auf etwas Langsames warten

Mit `Later` läuft eine Anfrage, während das Spiel weitergeht. Das brauchst du für Käufe, Bestenlisten und deinen eigenen Server.

%%code 3%%

Gibst du den Wert mit Drop frei, wird die Anfrage abgebrochen.

## In einem Test spielen

`SceneTest` spielt eine Szene ohne Fenster und so schnell, wie der Computer kann.

%%code 4%%

Buttons klickst du mit `click_button`, tippen kannst du mit `tap`, und Events liest du mit `take_events`. Alle Tests des Projekts startet `rnkit game test`.

Hat dir jemand einen Fehler gezeigt, zeichne die Eingabe in Studio mit **Input → Record** auf. Danach kannst du sie jederzeit im Test abspielen:

%%code 5%%

## Bevy als Grundlage

Die Engine baut auf [Bevy](https://bevy.org) auf, und über `rnkit_game::bevy` kommst du an genau die verwendete Version. Eigene Systeme ergänzt du mit `ScenePlayer::configure`, Plugins für die Darstellung in `GameScene::install`. Die meisten Spiele brauchen weder das eine noch das andere.
