#![cfg(feature = "runtime")]
use bevy::math::{Vec2, vec2};
use rnkit_game_input::{Contact, PointerEvent};
use rnkit_game_ui::*;

const PANEL: u64 = 1;

/// Twenty rows of 40 points with a gap of 10 in a view of 200 points.
fn list(scale: f32) -> WidgetTree {
    let rows = (0..20).map(|i| {
        WidgetNode::new(
            100 + i,
            Widget {
                anchor: Vec2::ZERO,
                pivot: Vec2::ZERO,
                offset: Vec2::ZERO,
                size: vec2(0., 40.),
                stretch: Vec2::X,
                radius: 0.,
                ..Widget::button(format!("Row {i}"), 3)
            },
        )
        .child_of(PANEL)
    });
    let panel = WidgetNode::new(
        PANEL,
        Widget {
            children: Arrangement::Column,
            gap: 10.,
            size: vec2(200., 200.),
            stretch: Vec2::ZERO,
            radius: 0.,
            scroll: true,
            ..Widget::panel()
        },
    );
    let mut tree = WidgetTree::new(rows.chain([panel])).unwrap();
    tree.set_tick(1. / 60.);
    let size = vec2(400., 600.) * scale;
    tree.layout(Hud::new(size, Insets::default(), scale).unwrap())
        .unwrap();
    tree
}
/// Everything is hidden but 200 of the 990 points.
const END: f32 = 20. * 40. + 19. * 10. - 200.;

fn touch(tree: &mut WidgetTree, phase: Contact, y: f32) -> bool {
    tree.pointer(PointerEvent {
        id: 7,
        phase,
        position: vec2(60., y),
    })
}
fn shown(tree: &WidgetTree) -> Vec<u64> {
    tree.views()
        .map(|v| v.id)
        .filter(|id| *id != PANEL)
        .collect()
}
fn offset(tree: &WidgetTree) -> f32 {
    tree.scroll_offset(PANEL).unwrap()
}

#[test]
fn dragging_moves_the_list_without_pressing_a_row_and_stops_at_both_ends() {
    for scale in [1., 2.] {
        let mut tree = list(scale);
        assert_eq!(shown(&tree), [100, 101, 102, 103]);
        let view = tree.views().find(|v| v.id == PANEL).unwrap();
        let (start, length) = view.scroll.unwrap();
        assert!(start == 0. && (length - 200. / 990.).abs() < 1e-4);
        tree.begin_tick();
        assert!(touch(&mut tree, Contact::Down, 120. * scale));
        assert!(tree.pressed(102));
        assert!(touch(&mut tree, Contact::Move, 115. * scale));
        // A tremble is still a tap.
        assert_eq!((offset(&tree), tree.pressed(102)), (0., true));
        touch(&mut tree, Contact::Move, 100. * scale);
        assert!(!tree.pressed(102));
        touch(&mut tree, Contact::Move, 45. * scale);
        assert_eq!(offset(&tree), 55.);
        touch(&mut tree, Contact::Move, 9000. * scale);
        assert_eq!(offset(&tree), 0.);
        touch(&mut tree, Contact::Move, -9000. * scale);
        assert_eq!(offset(&tree), END);
        assert_eq!(shown(&tree), [116, 117, 118, 119]);
        touch(&mut tree, Contact::Up, 0.);
        assert!(!tree.events().iter().any(|e| e.kind == UiEventKind::Clicked));
        assert!(tree.claimed(7));
    }
}

#[test]
fn a_tap_still_clicks_and_a_second_tap_only_stops_a_gliding_list() {
    let mut tree = list(1.);
    tree.begin_tick();
    touch(&mut tree, Contact::Down, 10.);
    touch(&mut tree, Contact::Up, 12.);
    assert!(tree.clicked(100));

    touch(&mut tree, Contact::Down, 180.);
    for step in 1..=8 {
        tree.begin_tick();
        touch(&mut tree, Contact::Move, 180. - 12. * step as f32);
    }
    touch(&mut tree, Contact::Up, 84.);
    let released = offset(&tree);
    let mut last = released;
    let mut steps = Vec::new();
    for _ in 0..10 {
        tree.begin_tick();
        steps.push(offset(&tree) - last);
        last = offset(&tree);
    }
    // It glides on, slower every tick, and never swings back.
    assert!(last > released + 40., "{steps:?}");
    assert!(steps.windows(2).skip(1).all(|w| w[1] < w[0] && w[1] > 0.));
    tree.begin_tick();
    touch(&mut tree, Contact::Down, 100.);
    touch(&mut tree, Contact::Up, 100.);
    assert!(tree.events().is_empty());
    let stopped = offset(&tree);
    for _ in 0..30 {
        tree.begin_tick();
    }
    assert_eq!(offset(&tree), stopped);
    touch(&mut tree, Contact::Down, 100.);
    touch(&mut tree, Contact::Up, 100.);
    assert_eq!(tree.events().last().unwrap().kind, UiEventKind::Clicked);
}

#[test]
fn a_gliding_list_ends_exactly_at_its_edge_at_any_tick_rate() {
    for hz in [60., 120.] {
        let mut tree = list(1.);
        tree.set_tick(1. / hz);
        tree.set_scroll(PANEL, END - 60.).unwrap();
        tree.begin_tick();
        touch(&mut tree, Contact::Down, 180.);
        for step in 1..=10 {
            tree.begin_tick();
            touch(&mut tree, Contact::Move, 180. - 4. * step as f32);
        }
        touch(&mut tree, Contact::Up, 140.);
        for _ in 0..300 {
            tree.begin_tick();
            assert!(offset(&tree) <= END);
        }
        assert_eq!(offset(&tree), END, "{hz}");
    }
}

#[test]
fn focus_reaches_every_row_and_brings_it_into_view() {
    let mut tree = list(1.);
    for i in 0..20 {
        assert!(tree.command(if i % 2 == 0 {
            UiCommand::Next
        } else {
            UiCommand::Down
        }));
        assert_eq!(tree.focused(), Some(100 + i));
        let view = tree.views().find(|v| v.id == 100 + i).unwrap();
        assert_eq!(view.rect, view.visible_rect, "row {i}");
        assert!(view.caption_visible);
    }
    assert_eq!(offset(&tree), END);
    // Back to the first one from the last.
    assert!(tree.command(UiCommand::Next));
    assert_eq!((tree.focused(), offset(&tree)), (Some(100), 0.));
}

#[test]
fn wheel_shorter_content_and_other_screens_keep_a_valid_place() {
    let mut tree = list(1.);
    assert!(tree.wheel(120.) && offset(&tree) == 120.);
    assert!(!tree.wheel(0.));
    // Rows removed from the end pull the rest back into the view.
    tree.set_scroll(PANEL, 1e6).unwrap();
    for id in 106..120 {
        tree.set_visible(id, false).unwrap();
    }
    assert_eq!(offset(&tree), 6. * 40. + 5. * 10. - 200.);
    for id in 103..106 {
        tree.set_visible(id, false).unwrap();
    }
    assert_eq!(offset(&tree), 0.);
    let panel = tree.views().find(|v| v.id == PANEL).unwrap();
    assert_eq!(panel.scroll, None);
    // Nothing to move, so the finger belongs to the row alone.
    assert!(!tree.wheel(50.));

    let mut tree = list(1.);
    tree.set_scroll(PANEL, 300.).unwrap();
    let larger = Hud::new(vec2(800., 1200.), Insets::default(), 2.).unwrap();
    tree.layout(larger).unwrap();
    assert_eq!(offset(&tree), 300.);
    assert_eq!(shown(&tree), [106, 107, 108, 109]);
    assert!(tree.set_scroll(100, 5.).is_err());
}

#[test]
fn text_appears_as_soon_as_its_line_fits() {
    let mut tree = list(1.);
    let caption = |tree: &WidgetTree| {
        tree.views()
            .find(|v| v.id == 100)
            .is_some_and(|v| v.caption_visible)
    };
    // The line of 16 points sits in the middle of 40.
    for (points, visible) in [(0., true), (8., true), (14., false), (39., false)] {
        tree.set_scroll(PANEL, points).unwrap();
        assert_eq!(caption(&tree), visible, "{points}");
    }
}
