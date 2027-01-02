use super::*;
use rnkit_game::{GameContext, GameScene, SceneRunner, bevy::prelude::ResMut};

struct Counter {
    player: ScenePlayer,
    button: WidgetId,
    meter: WidgetId,
    count: u32,
}

impl GameScene for Counter {
    type Command = ();
    type Event = ();
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.player.step_context(ctx);
        if self.player.ui().clicked(self.button) {
            self.count += 1;
            self.player
                .ui_mut()
                .set_value(self.meter, self.count as f32 / 10.)
                .unwrap();
        }
    }
}
fn counter() -> Counter {
    let mut doc = SceneDocument::new("UI").unwrap();
    doc.edit(|e| {
        let panel = e.insert("Panel", None)?;
        e.node(panel)?.set(Widget::KEY, Widget::panel())?;
        let group = e.insert("UI grouping", Some(panel))?;
        let id = e.insert("Start", Some(group))?;
        e.node(id)?.set(Widget::KEY, Widget::default())?;
        let meter = e.insert("Progress", Some(group))?;
        e.node(meter)?.set(
            Widget::KEY,
            Widget {
                kind: WidgetKind::Meter,
                anchor: Vec2::ZERO,
                pivot: Vec2::ZERO,
                offset: vec2(8., 8.),
                ..Widget::default()
            },
        )?;
        Ok(())
    })
    .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let button = player.button("Start").unwrap();
    let meter = player.ui().id("Progress").unwrap();
    player.configure(move |_, schedule| {
        schedule.add_systems(move |mut ui: ResMut<WidgetTree>| {
            if ui.clicked(button) {
                ui.set_label(button, "Continue").unwrap();
            }
        });
    });
    Counter {
        player,
        button,
        meter,
        count: 0,
    }
}

#[test]
fn actual_scene_input_reaches_game_and_ecs_exactly_once() {
    let mut s = SceneRunner::new(counter()).session();
    let size = vec2(420., 320.);
    let insets = Insets {
        right: 32.,
        bottom: 12.,
        ..Default::default()
    };
    assert!(s.game.viewport(size, insets));
    s.step(Input::default());
    let point = vec2(300., 260.);
    let pointer = |phase| PointerEvent {
        id: 1,
        phase,
        position: point,
    };
    s.game.pointer(pointer(Contact::Down));
    s.game.pointer(pointer(Contact::Up));
    s.step(Input::default());
    let ui = s.game.scene.player.ui();
    assert_eq!(ui.get(s.game.scene.button).unwrap().label, "Continue");
    assert_eq!(ui.get(s.game.scene.meter).unwrap().value, 0.1);
    assert!(ui.actions().pressed(Action::INTERACT));
    assert!(ui.actions().released(Action::INTERACT));
    assert_eq!(
        s.game.scene.player.button("Start").unwrap(),
        s.game.scene.button
    );
    assert!(s.game.scene.player.button("Progress").is_err());
    s.step(Input::default());
    assert_eq!(s.game.scene.count, 1);
    s.game.pointer(pointer(Contact::Down));
    s.step(Input::default());
    assert!(s.game.scene.player.ui().captured(1));
    s.pause(true);
    s.pause(false);
    s.game.pointer(pointer(Contact::Up));
    s.step(Input::default());
    assert_eq!(s.game.scene.count, 1);
    let mut actions = Actions::default();
    actions.press(Action::INTERACT);
    actions.release(Action::INTERACT);
    s.game.sample(actions);
    s.step(Input::default());
    assert_eq!(s.game.scene.count, 2);
}

#[test]
fn high_frequency_submissions_and_visibility_changes_do_not_drop_or_repeat_clicks() {
    let mut c = counter();
    let hud = Hud::new(vec2(420., 320.), Insets::default(), 1.);
    for phase in [Contact::Down, Contact::Up] {
        c.player.begin_ui(hud, false).pointer(PointerEvent {
            id: 71,
            phase,
            position: vec2(300., 260.),
        });
    }
    c.player.step(Input::default());
    assert!(c.player.ui().clicked(c.button));
    c.player.step(Input::default());
    assert!(!c.player.ui().clicked(c.button));
    c.player.begin_ui(hud, false).pointer(PointerEvent {
        id: 71,
        phase: Contact::Down,
        position: vec2(300., 260.),
    });
    let group = c.player.instance().entity(NodeId(2)).unwrap();
    c.player
        .configure(|world, _| world.get_mut::<NodeVisible>(group).unwrap().0 = false);
    assert!(!c.player.ui().captured(71));
    assert_eq!(c.player.ui().views().count(), 1);
    assert!(c.player.ui().actions().released(Action::INTERACT));
}

#[cfg(feature = "2d")]
#[test]
fn repeated_draws_of_static_hud_match_across_string_reuse() {
    let mut a = counter();
    let size = vec2(420., 320.);
    let _ = a
        .player
        .begin_ui(Hud::new(size, Insets::default(), 1.), false);
    let mut expected = Draw2D::new(size);
    let mut canvas = Draw2D::new(size);
    a.player.draw_ui(&mut expected);
    assert!(expected.triangles() > 4);
    for _ in 0..40 {
        canvas.begin(size);
        a.player.draw_ui(&mut canvas);
        assert!(canvas == expected);
    }
    a.player.ui_mut().set_label(a.button, "Changed").unwrap();
    canvas.begin(size);
    a.player.draw_ui(&mut canvas);
    assert!(canvas != expected);
}

/// A hand of two cards and two places, as a small card game would use them.
#[test]
fn a_game_lays_a_card_on_a_free_place() -> SceneResult<()> {
    use rnkit_game::input::{Contact, PointerEvent};
    let mut doc = SceneDocument::new("Cards")?;
    doc.edit(|e| {
        let at = |x: f32, y: f32| Widget {
            anchor: Vec2::ZERO,
            pivot: Vec2::ZERO,
            offset: vec2(x, y),
            stretch: Vec2::ZERO,
            size: vec2(60., 80.),
            ..Widget::panel()
        };
        for (name, x) in [("Ace", 0.), ("King", 70.)] {
            let id = e.insert(name, None)?;
            let card = Widget {
                carry: "card".into(),
                ..at(x, 0.)
            };
            e.node(id)?.set(Widget::KEY, card)?;
        }
        for (name, x) in [("Left", 0.), ("Right", 100.)] {
            let id = e.insert(name, None)?;
            let place = Widget {
                accept: "card".into(),
                ..at(x, 200.)
            };
            e.node(id)?.set(Widget::KEY, place)?;
        }
        Ok(())
    })?;
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let hud = Hud::new(vec2(400., 400.), Insets::default(), 1.).unwrap();
    player.begin_ui(Some(hud), false);
    let id = |player: &ScenePlayer, name: &str| player.ui().id(name).unwrap();
    let (ace, king) = (id(&player, "Ace"), id(&player, "King"));
    let (left, right) = (id(&player, "Left"), id(&player, "Right"));
    let carry = |player: &mut ScenePlayer, from: Vec2, to: Vec2| {
        player.step(Input::default());
        for (phase, position) in [
            (Contact::Down, from),
            (Contact::Move, to),
            (Contact::Up, to),
        ] {
            player.ui_mut().pointer(PointerEvent {
                id: 1,
                phase,
                position,
            });
        }
        // The rule of this game: one card a place.
        if let Some((card, place)) = player.ui().dropped()
            && player.ui().inside(place).next().is_none()
        {
            player.ui_mut().put(card, place).unwrap();
        }
    };
    carry(&mut player, vec2(30., 40.), vec2(30., 240.));
    assert_eq!(player.ui().inside(left).collect::<Vec<_>>(), [ace]);
    // The place is taken, so the king goes back to the hand.
    carry(&mut player, vec2(100., 40.), vec2(30., 240.));
    assert_eq!(player.ui().inside(left).collect::<Vec<_>>(), [ace]);
    let place =
        |player: &ScenePlayer, id| player.ui().views().find(|v| v.id == id).unwrap().rect.min;
    assert_eq!(
        (place(&player, ace), place(&player, king)),
        (vec2(0., 200.), vec2(70., 0.))
    );
    // From one place to the next.
    carry(&mut player, vec2(30., 240.), vec2(130., 240.));
    assert_eq!(player.ui().inside(right).collect::<Vec<_>>(), [ace]);
    assert_eq!(player.ui().inside(left).count(), 0);
    player.step(Input::default());
    assert_eq!(place(&player, ace), vec2(100., 200.));
    Ok(())
}

#[test]
fn the_strongest_feeling_of_a_picture_reaches_the_hand() -> SceneResult<()> {
    use rnkit_game::input::{Contact, PointerEvent};
    struct Shaken(ScenePlayer);
    impl GameScene for Shaken {
        type Command = ();
        type Event = ();
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            self.0.step_context(ctx);
            if ctx.tick == 2 {
                ctx.feel(Feel::Heavy);
                ctx.feel(Feel::Select);
            }
        }
    }
    let mut doc = SceneDocument::new("Button")?;
    doc.edit(|e| {
        let id = e.insert("Start", None)?;
        let widget = Widget {
            feel: Feel::Light,
            ..Widget::default()
        };
        e.node(id)?.set(Widget::KEY, widget)
    })?;
    let mut game = SceneRunner::new(Shaken(ScenePlayer::new(&doc, TickRate::HZ_60)?));
    game.resize(vec2(400., 400.));
    game.tick(Input::default());
    assert_eq!(game.take_feel(), Feel::None);
    game.pointer(PointerEvent {
        id: 1,
        phase: Contact::Down,
        position: vec2(300., 350.),
    });
    game.tick(Input::default());
    assert_eq!(game.take_feel(), Feel::Light);
    game.tick(Input::default());
    assert_eq!(game.take_feel(), Feel::Heavy);
    assert_eq!(game.take_feel(), Feel::None);
    Ok(())
}
