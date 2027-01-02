<!-- english: c6e902a2bd02 -->
# Menüs, Dialoge und Gegenstände

## Menüs und HUD

Alles, was über dem Spiel liegt, ist ein **Widget**: Texte, Buttons, Bilder, Balken, Sticks und Panels. Mit **Create → Add HUD button** legst du einen Button an. Richte ihn an einem Rand oder an der Mitte aus, dann passt er auf jeden Bildschirm.

- Ein Panel ordnet seine Kinder in einer Zeile oder Spalte an. **Scroll children** macht daraus eine Liste.
- **Several lines** bricht Text um, bei Koreanisch und Japanisch auch innerhalb von Wörtern, wo das erlaubt ist.
- Mit Tastatur und Controller kommt man ohne weiteres Zutun von Button zu Button.
- Mit **Carry as** und **Accepts** lassen sich Dinge per Drag-and-drop verschieben.

%%code 1%%

Such den Button einmal mit `player.button("Resume")`.

## Dialoge

Personen, Gegenstände und Quests stehen zusammen in einer Textdatei. Trag sie mit dem Typ `story` ein.

%%code 2%%

1. Wähle in Studio **Add dialogue panel**. Das Aussehen kannst du ändern, die Namen der Teile müssen bleiben.
2. Gib der Person einen **Talker** und trag bei **Talk** `elder` ein.

In einem neuen Projekt brauchst du dafür keinen Code. Während eines Gesprächs steht die Spielfigur still.

Fehler werden mit Datei und Zeile gemeldet, bevor das Spiel startet. Auch für diese Dateien hat Studio einen Editor.

| Zeile | Was sie tut |
| --- | --- |
| `Name: words` | Jemand spricht. `: words` ist die Erzählstimme. |
| `> words`, `> [gold >= 10] words` | Eine Antwort, und eine mit Bedingung |
| `if herb, not herbs.done` … `else` | Alle Bedingungen müssen erfüllt sein |
| `give`, `take`, `set` | Gegenstände und Zahlen ändern |
| `start`, `finish` | Quests. `finish` sammelt die Gegenstände ein und gibt die Belohnung. |
| `tell open_gate` | Ruft deinen Code auf, in `ProjectScene::told` |

## Gegenstände und Inventar

`Progress` enthält Inventar, Zahlen, Quests und Erfolge. Speichere es zusammen mit deinem Spielstand.

%%code 3%%

**Add bag panel** legt ein Inventar mit 24 Plätzen an, das sich mit I öffnet. Gegenstände lassen sich darin verschieben und stapeln.

## Andere Sprachen

Der Satz, den du geschrieben hast, ist zugleich der Schlüssel für die Übersetzung. Trag `{ "Herb": "약초" }` mit dem Typ `texts` und der ID `texts.ko` ein und ruf `book.speak("ko")` auf. Fehlt eine Übersetzung, erscheint der Originalsatz. `book.texts().template(&book.story)` erzeugt die Datei, die du zum Übersetzen weitergibst.

## Erfolge

%%code 4%%

`progress.new_achievements(&book.story)` meldet jeden Erfolg genau einmal. Von dort gehen sie an [Game Center und Google Play](/guide/scores).
