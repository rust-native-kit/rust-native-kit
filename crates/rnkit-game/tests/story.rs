//! A conversation from the first touch to the reward, without a window.
use bevy::math::{Vec2, vec2};
use rnkit_game::{
    Input, TickRate,
    input::{Contact, PointerEvent},
    scene::{SceneDocument, ScenePlayer},
    story::{Book, Progress, Story, TalkBox},
    ui::{Hud, Insets, Widget, WidgetKind},
};
use serde_json::json;
use std::fs;

const RATE: TickRate = TickRate::HZ_60;
const MINE: &str = "
quest dig \"Dig\"
  need gem 2
  give gold 10
talk miner
  if dig.ready
    Miner: [#ffd24a]Gems![/]
    finish dig
    : You have {gold} gold.
    end
  Miner: Bring me two gems.
  > Sure.
    start dig
    tell map
  > [gold >= 99] I buy some.
";

fn stage() -> ScenePlayer {
    let mut doc = SceneDocument::new("Mine").unwrap();
    doc.edit(|e| {
        let at = |kind, x: f32, y: f32, w: f32, h: f32| Widget {
            kind,
            label: String::new(),
            anchor: Vec2::ZERO,
            pivot: Vec2::ZERO,
            offset: vec2(x, y),
            size: vec2(w, h),
            stretch: Vec2::ZERO,
            ..Widget::default()
        };
        let mut add = |name: &str, parent, widget| {
            let id = e.insert(name, parent)?;
            e.node(id)?.set(Widget::KEY, widget)?;
            Ok::<_, rnkit_game::scene::SceneError>(id)
        };
        let panel = add("Dialogue", None, at(WidgetKind::Button, 0., 0., 400., 200.))?;
        add(
            "Speaker",
            Some(panel),
            at(WidgetKind::Label, 0., 0., 100., 20.),
        )?;
        add(
            "Line",
            Some(panel),
            at(WidgetKind::Label, 0., 20., 400., 60.),
        )?;
        for i in 0..2 {
            let button = at(WidgetKind::Button, 0., 100. + 50. * i as f32, 400., 40.);
            add(&format!("Choice {}", i + 1), Some(panel), button)?;
        }
        Ok(())
    })
    .unwrap();
    ScenePlayer::new(&doc, RATE).unwrap()
}
struct Play {
    player: ScenePlayer,
    book: Book,
    progress: Progress,
    talk: TalkBox,
    told: Vec<String>,
}
impl Play {
    fn new(book: Book) -> Self {
        let mut player = stage();
        let talk = TalkBox::bind(&mut player, "Dialogue", &book).unwrap();
        Self {
            player,
            book,
            progress: Progress::default(),
            talk,
            told: Vec::new(),
        }
    }
    fn tick(&mut self, touch: Option<(Contact, Vec2)>) {
        let hud = Hud::new(vec2(400., 400.), Insets::default(), 1.);
        let mut ui = self.player.begin_ui(hud, false);
        if let Some((phase, position)) = touch {
            ui.pointer(PointerEvent {
                id: 1,
                phase,
                position,
            });
        }
        self.player.step(Input::default());
        let told = self
            .talk
            .step(&mut self.player, &self.book, &mut self.progress, RATE);
        self.told.extend(told.unwrap());
    }
    fn touch(&mut self, at: Vec2) {
        self.tick(Some((Contact::Down, at)));
        self.tick(Some((Contact::Up, at)));
        self.tick(None);
    }
    /// What can be read, in the order it is drawn.
    fn read(&self) -> Vec<(String, bool)> {
        let all = self.player.ui().views();
        all.filter(|v| !v.widget.label.is_empty())
            .map(|v| (v.widget.label.clone(), v.enabled))
            .collect()
    }
}
fn seen(text: &str) -> (String, bool) {
    (text.into(), true)
}

#[test]
fn a_conversation_is_written_answered_and_rewarded() {
    let gem = "item gem";
    let story = Story::parse_files([("items", gem), ("mine", MINE)]).unwrap();
    let mut play = Play::new(Book::new(story));
    let blank = vec2(390., 90.);
    play.tick(None);
    assert!(play.read().is_empty());
    assert!(play.talk.open("miner", &play.book, &mut play.progress));
    assert!(!play.talk.open("miner", &play.book, &mut play.progress));
    for _ in 0..15 {
        play.tick(None);
    }
    // Letter by letter, without the choices yet.
    assert_eq!(play.read(), [seen("Miner"), seen("Bring me t")]);
    play.touch(blank);
    let whole = [
        seen("Miner"),
        seen("Bring me two gems."),
        seen("Sure."),
        ("I buy some.".into(), false),
    ];
    assert_eq!(play.read(), whole);
    // Neither a touch beside the choices nor one that is not allowed goes on.
    play.touch(blank);
    play.touch(vec2(100., 170.));
    assert_eq!(play.read(), whole);
    play.touch(vec2(100., 120.));
    assert!(play.progress.is_active("dig") && play.told == ["map"]);
    assert!(!play.talk.is_open() && play.read().is_empty());

    play.progress.add(&play.book.story, "gem", 2);
    play.talk.speed = 0.;
    play.talk.open("miner", &play.book, &mut play.progress);
    play.tick(None);
    assert_eq!(play.read(), [seen("Miner"), seen("[#ffd24a]Gems![/]")]);
    play.touch(blank);
    // Nobody says this, so no name is shown.
    assert_eq!(play.read(), [seen("You have 10 gold.")]);
    play.touch(blank);
    assert!(play.read().is_empty() && play.progress.is_done("dig"));
}

#[test]
fn a_project_brings_its_story_and_languages() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| fs::write(dir.path().join(name), text).unwrap();
    write("items.story", "item gem \"Gem\"");
    write("mine.story", MINE);
    write("ko.json", r#"{"Gem": "보석", "Sure.": "네."}"#);
    let asset =
        |id: &str, kind: &str, source: &str| json!({"id": id, "kind": kind, "source": source});
    let list = json!({"version": 1, "assets": [
        asset("story.items", "story", "items.story"),
        asset("story.mine", "story", "mine.story"),
        asset("texts.ko", "texts", "ko.json"),
    ]});
    write("assets.json", &list.to_string());
    let mut book = Book::from_project(dir.path(), "assets.json").unwrap();
    assert_eq!(book.say("Gem"), "Gem");
    assert!(book.speak("ko-KR") && book.language() == "ko");
    assert_eq!(
        (book.say("Gem"), book.say("I buy some.")),
        ("보석", "I buy some.")
    );
    assert!(!book.speak("fr") && book.say("Gem") == "Gem");

    write("items.story", "");
    let error = Book::from_project(dir.path(), "assets.json");
    // Without the item, gems are a number of the game. That is allowed.
    assert!(error.is_ok());
    write("mine.story", "talk a\n  start nothing");
    let error = Book::from_project(dir.path(), "assets.json").unwrap_err();
    assert!(error.to_string().contains("story.mine · Line 2"), "{error}");
}

#[test]
fn a_panel_without_its_parts_says_what_is_missing() {
    let mut player = stage();
    let four = Book::new(Story::parse("talk a\n  > 1\n  > 2\n  > 3").unwrap());
    let error = TalkBox::bind(&mut player, "Dialogue", &four).unwrap_err();
    assert!(error.to_string().contains("Choice 3"), "{error}");
    let error = TalkBox::bind(&mut player, "Speaker", &Book::default()).unwrap_err();
    assert!(error.to_string().contains("Line"), "{error}");
}

/// The panel and the component as Studio makes them, with a walking hero.
#[cfg(feature = "physics2d")]
#[test]
fn a_hero_walks_to_a_talker_and_stands_still_while_it_speaks() {
    use rnkit_game::scene::{Body, BodyKind, BodySpace, Character, TalkStart, Talker};
    for start in [TalkStart::Near, TalkStart::Interact] {
        let mut doc = SceneDocument::dialogue().unwrap();
        doc.edit(|e| {
            let hero = e.insert("Hero", None)?;
            let mode = rnkit_game::scene::CharacterMode::TopDown;
            let hero_rules = Character {
                mode,
                ..Character::platformer()
            };
            hero_rules.attach(e.node(hero)?)?;
            let miner = e.insert("Miner", None)?;
            let node = e.node(miner)?;
            node.local.translation.x = 4.;
            let talker = Talker {
                start,
                ..Talker::new("miner")
            };
            node.set(Talker::KEY, talker)?;
            let _ = (BodyKind::Fixed, BodySpace::Planar, Body::KEY);
            Ok(())
        })
        .unwrap();
        let book = Book::new(Story::parse(&format!("item gem\n{MINE}")).unwrap());
        let mut player = ScenePlayer::new(&doc, RATE).unwrap();
        let mut talk = TalkBox::find(&mut player, &book).unwrap().unwrap();
        let mut progress = Progress::default();
        let mut tick = |player: &mut ScenePlayer, talk: &mut TalkBox, interact| {
            player.begin_ui(Hud::new(vec2(800., 600.), Insets::default(), 1.), false);
            player.step(Input {
                direction: Vec2::X,
                ..Input::default()
            });
            talk.follow(player, &book, &mut progress, interact, RATE)
                .unwrap();
        };
        let x = |player: &ScenePlayer| {
            let hero = player.local_character(BodySpace::Planar).unwrap();
            player.node(hero).unwrap().world.w_axis.x
        };
        tick(&mut player, &mut talk, true);
        assert!(!talk.is_open(), "too far");
        let mut ticks = 0;
        while player.talker().is_none() {
            tick(&mut player, &mut talk, false);
            ticks += 1;
            assert!(ticks < 300);
        }
        assert_eq!(talk.is_open(), start == TalkStart::Near);
        if start == TalkStart::Interact {
            tick(&mut player, &mut talk, true);
        }
        assert!(talk.is_open());
        for _ in 0..20 {
            tick(&mut player, &mut talk, false);
        }
        let stands = x(&player);
        for _ in 0..30 {
            tick(&mut player, &mut talk, false);
        }
        assert!((x(&player) - stands).abs() < 1e-3);
        // Only keys: show the whole sentence, then reach the choices.
        tick(&mut player, &mut talk, true);
        tick(&mut player, &mut talk, true);
        let first = player.ui().id("Choice 1").unwrap();
        assert_eq!(player.ui().focused(), Some(first));
    }
}

#[test]
fn the_dialogue_panel_fits_phones_and_wide_screens() {
    let mut player = ScenePlayer::new(&SceneDocument::dialogue().unwrap(), RATE).unwrap();
    for size in [vec2(320., 480.), vec2(667., 375.), vec2(1920., 1080.)] {
        let mut ui = player.ui_mut();
        for name in ["Speaker", "Line", "Choice 1", "Choice 2", "Choice 3"] {
            let id = ui.id(name).unwrap();
            ui.set_label(id, "Text").unwrap();
        }
        ui.layout(Hud::new(size, Insets::default(), 1.).unwrap())
            .unwrap();
        let shown = ui.views().filter(|v| !v.widget.label.is_empty());
        assert_eq!(shown.filter(|v| v.caption_visible).count(), 5, "{size}");
    }
}

#[test]
fn the_bag_shows_its_items_and_lets_them_be_carried() {
    use rnkit_game::story::{BagEvent, BagView};
    let mut player = ScenePlayer::new(&SceneDocument::bag().unwrap(), RATE).unwrap();
    let story = "item gem \"Gem\"\n  icon gem_red\n  stack 5\nitem key \"Key\"";
    let book = Book::new(Story::parse(story).unwrap());
    let mut progress = Progress::default();
    let mut bag = BagView::find(&mut player, &book).unwrap().unwrap();
    assert_eq!(bag.places(), progress.bag().len());
    bag.set_open(&mut player, true);
    progress.add(&book.story, "gem", 7);
    progress.add(&book.story, "key", 1);
    let hud = Hud::new(vec2(400., 300.), Insets::default(), 1.);
    let mut tick = |player: &mut ScenePlayer, touch: Option<(Contact, Vec2)>| {
        let mut ui = player.begin_ui(hud, false);
        if let Some((phase, position)) = touch {
            ui.pointer(PointerEvent {
                id: 1,
                phase,
                position,
            });
        }
        player.step(Input::default());
        bag.step(player, &book, &mut progress).unwrap()
    };
    tick(&mut player, None);
    let texts = |player: &ScenePlayer| -> Vec<String> {
        let labels = player.ui().views().map(|v| v.widget.label.clone());
        labels.filter(|text| !text.is_empty()).collect()
    };
    // The key has no image, so its name is shown.
    assert_eq!(texts(&player), ["5", "2", "Key"]);
    assert!(
        player
            .sprite_grids()
            .keys()
            .any(|id| id.as_str() == "gem_red")
    );
    let place = |i: f32| vec2(26. + 24. + i * 55., 30. + 24.);
    tick(&mut player, Some((Contact::Down, place(2.))));
    tick(&mut player, Some((Contact::Move, place(3.))));
    let events = tick(&mut player, Some((Contact::Up, place(3.))));
    assert_eq!(events, [BagEvent::Moved { from: 2, to: 3 }]);
    tick(&mut player, Some((Contact::Down, place(0.))));
    let events = tick(&mut player, Some((Contact::Up, place(0.))));
    assert_eq!(events, [BagEvent::Pressed(0)]);
}
