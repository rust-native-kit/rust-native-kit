use rnkit_game::prelude::*;

struct Buttons {
    player: ScenePlayer,
    button: WidgetId,
    viewports: Vec<(Vec2, Insets)>,
}

impl GameScene for Buttons {
    type Command = ();
    type Event = WidgetId;
    const POINTER_LIMIT: usize = 1;
    fn viewport_changed(&mut self, size: Vec2, insets: Insets) {
        self.viewports.push((size, insets));
    }
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        self.player.step_context(ctx);
        if self.player.ui().clicked(self.button) {
            ctx.emit(self.button);
        }
    }
}

fn buttons(overlay: bool) -> Buttons {
    let mut doc = SceneDocument::new("Test").unwrap();
    doc.edit(|e| {
        let start = e.insert("Start", None)?;
        e.node(start)?
            .set(Widget::KEY, Widget::button("Start", 1))?;
        if overlay {
            let extra = e.insert("Top", None)?;
            e.node(extra)?.set(
                Widget::KEY,
                Widget {
                    layer: 1,
                    ..Widget::button("Top", 2)
                },
            )?;
        }
        Ok(())
    })
    .unwrap();
    let player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let button = player.button("Start").unwrap();
    Buttons {
        player,
        button,
        viewports: vec![],
    }
}

fn ui(scene: &Buttons) -> &WidgetTree {
    scene.player.ui()
}

#[test]
fn resize_then_click_uses_the_visible_center_and_real_input() {
    let mut game = SceneTest::new(buttons(false));
    let start = game.scene().button;
    assert_eq!(
        game.click_button("Start", ui),
        Err(SceneTestError::LayoutPending)
    );
    assert_eq!(game.ticks(), 0);
    game.step(Input::default());
    game.click_button("Start", ui).unwrap();
    assert_eq!(game.ticks(), 3);
    assert_eq!(game.take_events(), [start]);
    let size = vec2(144., 200.);
    let insets = Insets {
        right: 24.,
        bottom: 40.,
        ..Default::default()
    };
    game.viewport(size, insets).unwrap();
    assert_eq!(
        game.click_button("Start", ui),
        Err(SceneTestError::LayoutPending)
    );
    game.step(Input::default());
    game.viewport(size, insets).unwrap();
    assert_eq!(
        game.scene().viewports,
        [(vec2(1280., 720.), Insets::default()), (size, insets)]
    );
    game.click_button("Start", ui).unwrap();
    game.advance_ticks(60, Input::default());
    assert_eq!(game.ticks(), 66);
    assert_eq!(game.scene().player.ticks(), 66);
    assert_eq!(game.take_events(), [start]);
    assert!(game.take_events().is_empty());
}

#[test]
fn bad_input_keeps_the_previous_layout_and_clock() {
    assert!(matches!(
        SceneTest::with_viewport(buttons(false), Vec2::ZERO, Insets::default()),
        Err(SceneTestError::InvalidViewport)
    ));
    let size = vec2(420., 320.);
    let mut game = SceneTest::with_viewport(buttons(false), size, Insets::default()).unwrap();
    game.step(Input::default());
    assert_eq!(
        game.viewport(
            size,
            Insets {
                right: size.x,
                ..Default::default()
            }
        ),
        Err(SceneTestError::InvalidViewport)
    );
    assert_eq!(
        game.viewport(Vec2::NAN, Insets::default()),
        Err(SceneTestError::InvalidViewport)
    );
    for point in [Vec2::NAN, vec2(-1., 0.), vec2(size.x, 1.), vec2(1., size.y)] {
        assert_eq!(game.tap(point), Err(SceneTestError::InvalidPoint));
    }
    assert_eq!(game.scene().viewports.len(), 1);
    assert_eq!(game.ticks(), 1);
    game.tap(vec2(300., 260.)).unwrap();
    assert_eq!(game.take_events(), [game.scene().button]);
}

#[test]
fn failed_button_checks_never_trigger_something_else() {
    for cause in ["disabled", "hidden", "covers", "missing"] {
        let mut scene = buttons(cause == "covers");
        match cause {
            "disabled" => scene
                .player
                .ui_mut()
                .set_enabled(scene.button, false)
                .unwrap(),
            "hidden" => scene
                .player
                .ui_mut()
                .set_visible(scene.button, false)
                .unwrap(),
            _ => {}
        }
        let mut game = SceneTest::new(scene);
        game.step(Input::default());
        let name = if cause == "missing" {
            "Absent"
        } else {
            "Start"
        };
        let message = game.click_button(name, ui).unwrap_err().to_string();
        assert!(
            message.contains(name) && (cause == "missing" || message.contains(cause)),
            "{message}"
        );
        assert_eq!(game.ticks(), 1);
        assert!(game.take_events().is_empty());
    }
}

#[derive(Default)]
struct Echo {
    failed: u32,
}
impl GameScene for Echo {
    type Command = u32;
    type Event = u32;
    const QUEUE_LIMIT: usize = 2;
    fn update(&mut self, ctx: &mut GameContext<Self>) {
        while let Some(n) = ctx.commands.next() {
            if ctx.try_emit(n) == Err(DeliveryError::Full(n)) {
                self.failed += 1;
            }
        }
    }
}

#[test]
fn handles_queues_and_backpressure_belong_to_one_test() {
    let mut a = SceneTest::new(Echo::default());
    let mut b = SceneTest::new(Echo::default());
    let handle = a.handle();
    handle.send(1).unwrap();
    handle.send(2).unwrap();
    assert_eq!(handle.try_send(3), Err(DeliveryError::Full(3)));
    a.step(Input::default());
    handle.send(4).unwrap();
    a.step(Input::default());
    assert_eq!(a.scene().failed, 1);
    assert_eq!(a.event_stats().pending, 2);
    assert_eq!(a.event_stats().rejected, 1);
    assert_eq!(a.take_events(), [1, 2]);
    assert_eq!(a.event_stats().pending, 0);
    handle.send(5).unwrap();
    a.step(Input::default());
    assert_eq!(a.take_events(), [5]);
    drop(a);
    assert!(handle.is_closed());
    assert_eq!(handle.try_send(6), Err(DeliveryError::Closed(6)));
    b.step(Input::default());
    assert!(b.take_events().is_empty());
    assert_eq!(b.event_stats().rejected, 0);
}
