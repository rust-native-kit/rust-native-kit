<!-- english: 047db96bfa63 -->
# Dein erstes Spiel

Du brauchst Rust ab Version 1.97.1. Auf einem Mac kommt Xcode dazu, unter Windows die C++ Build Tools von Visual Studio.

%%code 1%%

Beim ersten Start wird die Engine kompiliert, das dauert ein paar Minuten. Danach ist nur noch dein eigener Code dran. Es öffnet sich ein Fenster mit einem Boden und einer Figur. Mit W, A, S und D läufst du, mit der Leertaste springst du.

## Die passende Vorlage wählen

| Befehl | Was du bekommst |
| --- | --- |
| `rnkit game init walk --dimension 3d --player` | Eine Figur, einen Boden und eine Kamera, die mitläuft |
| `rnkit game init walk --dimension 3d --player --landscape` | Dasselbe mit Hügeln, Gras und einem See |
| `rnkit game init hop --player` | Eine Seitenansicht mit einer Figur, die läuft, springt und dasht |
| `rnkit game init hop --player --tiles` | Dasselbe auf einem Boden aus Kacheln, die du selbst malst |
| `rnkit game init room --multiplayer` | Zwei Spieler, gemeinsame Regeln und einen Server |
| `rnkit game init empty` | Nur eine Form, alles Weitere entscheidest du |

Mit `--touch` zusätzlich zu `--player` bekommst du einen Stick und Buttons auf dem Bildschirm. Mit `--hz 120` laufen die Regeln 120-mal statt 60-mal pro Sekunde.

## Etwas ändern

Öffne die Szene in Studio, dem Editor der Engine. Beim ersten Aufruf wird er automatisch installiert.

%%code 2%%

1. Wähle links in der Liste **Player** aus.
2. Ändere rechts **Jump height** und drück die Eingabetaste.
3. Klick auf **Run game**. Deine Änderung ist schon im Spiel, obwohl du sie noch nicht gespeichert hast.
4. Klick auf **Stop game**. Gefällt dir das Ergebnis, sicherst du es mit **Save**.

`--with-game` kompiliert den Rust-Code des Projekts und führt ihn aus. Lass die Option weg, wenn du dir ein Projekt ansiehst, dem du nicht vertraust.

## Eine Regel hinzufügen

Die Regeln stehen in `src/lib.rs`. `ProjectScene::update` wird bei jedem Schritt der Spieluhr einmal aufgerufen. Dieser Code hält eine Tür offen, solange die Figur auf einer Druckplatte steht:

%%code 3%%

Die Druckplatte ist ein **Rigid body** mit den Einstellungen **Fixed** und **Sensor**. Die Tür hat einen **Tween**, der sie nach oben bewegt. **Start playing** ist dabei ausgeschaltet.

Such die Objekte nur einmal beim Start der Szene nach ihrem Namen und merk dir das Ergebnis:

%%code 4%%

## Testen

%%code 5%%

Damit wird die Szene ohne Fenster gespielt. Ein neues Projekt bringt schon einen Test mit, der eine Sekunde lang läuft. Mit `--player` kommt ein zweiter dazu: Die Figur läuft, dreht sich um und springt zweimal.

## Weitergeben

%%code 6%%

Der Befehl zeigt dir, wo die fertige App liegt. Alles zu Telefonen, Icons und Stores steht unter [Spiel veröffentlichen](./release.md).

## Wenn etwas nicht klappt

%%code 7%%

`FIX` nennt dir eine Datei und was du darin ändern musst. `NOTE` ist nur ein Hinweis auf etwas Optionales.
