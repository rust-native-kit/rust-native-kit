# Screens, dialogue and items

## Menus and displays

Everything on top of the game is a **Widget**: labels, buttons, pictures, meters, sticks and panels. Choose **Create → Add HUD button**, and place it by an edge or the middle, so it fits every screen.

- A panel arranges its children in a row or a column, and **Scroll children** makes a list.
- **Several lines** breaks text. Korean and Japanese break inside words where they may.
- Keyboard and controller move between the buttons without any work.
- Things can be dragged from one place to another with **Carry as** and **Accepts**.

```rust
use rnkit_game::ui::WidgetId;

fn pause_menu(player: &mut ScenePlayer, resume: WidgetId) -> bool {
    // True for the one step in which it was clicked.
    player.ui().clicked(resume)
}
```

Find the button once with `player.button("Resume")`.

## Dialogue

Write people, items and quests in one text file, and register it with the kind `story`.

```text
item herb "Herb"
  icon herb_green
  stack 20

quest herbs "Gather herbs"
  need herb 3
  give gold 50

talk elder
  if herbs.ready
    Elder: Thank you!
    finish herbs
    : You have {gold} gold.
    end
  Elder: Would you bring me [#ffd24a]three[/] herbs?
  > I will.
    start herbs
  > [gold >= 10] Take money instead.
    take gold 10
  > Another time.
```

1. In Studio choose **Add dialogue panel**. Change how it looks, and keep the names of its parts.
2. Add **Talker** to the person, and enter `elder` in **Talk**.

A new project needs no code for this. The hero stands still while people talk.

Mistakes are reported with the file and the line before the game starts. Studio has an editor for these files too.

| Line | What it does |
| --- | --- |
| `Name: words` | Somebody speaks. `: words` is the narrator. |
| `> words`, `> [gold >= 10] words` | An answer, and one that needs something |
| `if herb, not herbs.done` … `else` | All of it must be true |
| `give`, `take`, `set` | Change items and numbers |
| `start`, `finish` | Quests. `finish` collects and rewards. |
| `tell open_gate` | Call your code, in `ProjectScene::told` |

## Items and the bag

`Progress` holds the bag, the numbers, the quests and the achievements. Save it with your game.

```rust
use rnkit_game::story::{Book, Progress};

/// How many did not fit.
fn pick_up(progress: &mut Progress, book: &Book) -> i64 {
    progress.add(&book.story, "herb", 1)
}
```

**Add bag panel** makes a bag with 24 places. It opens with I. Dragging moves and joins items.

## Other languages

The sentence that you wrote is its own key. Register `{ "Herb": "약초" }` with the kind `texts` and the id `texts.ko`, and call `book.speak("ko")`. A sentence without a translation stays as written. `book.texts().template(&book.story)` makes the file for a translator.

## Achievements

```text
achievement rich "Rich"
  about "Own 100 gold."
  need gold 100
```

`progress.new_achievements(&book.story)` tells each of them once. [Game Center and Google Play](/guide/scores) take them from there.
