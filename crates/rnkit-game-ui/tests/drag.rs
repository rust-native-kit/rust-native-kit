#![cfg(feature = "runtime")]
use bevy::math::{Vec2, vec2};
use rnkit_game_input::{Contact, PointerEvent};
use rnkit_game_ui::*;

const CARD: u64 = 1;
const NAME: u64 = 2;
const TABLE: u64 = 3;
const BIN: u64 = 4;

fn at(x: f32, y: f32, widget: Widget) -> Widget {
    Widget {
        anchor: Vec2::ZERO,
        pivot: Vec2::ZERO,
        offset: vec2(x, y),
        size: Vec2::splat(80.),
        stretch: Vec2::ZERO,
        radius: 0.,
        ..widget
    }
}
/// A card with a caption on the left, a table that takes cards, a bin that
/// takes something else.
fn board(card: Widget, scale: f32) -> WidgetTree {
    let card = Widget {
        carry: "card".into(),
        ..card
    };
    let name = Widget {
        kind: WidgetKind::Label,
        label: "Seven".into(),
        ..at(0., 0., Widget::panel())
    };
    let accept = |accept: &str, widget| Widget {
        accept: accept.into(),
        ..widget
    };
    let table = accept("token, card", at(200., 0., Widget::panel()));
    let bin = accept("token", at(200., 200., Widget::panel()));
    let mut tree = WidgetTree::new([
        WidgetNode::new(CARD, at(0., 0., card)),
        WidgetNode::new(NAME, name).child_of(CARD),
        WidgetNode::new(TABLE, table),
        WidgetNode::new(BIN, bin),
    ])
    .unwrap();
    let size = vec2(400., 400.) * scale;
    tree.layout(Hud::new(size, Insets::default(), scale).unwrap())
        .unwrap();
    tree
}
fn touch(tree: &mut WidgetTree, id: u64, phase: Contact, position: Vec2) -> bool {
    tree.pointer(PointerEvent {
        id,
        phase,
        position,
    })
}

#[test]
fn a_card_follows_the_finger_and_lands_where_it_is_accepted() {
    for scale in [1., 2.5] {
        for card in [Widget::panel(), Widget::button("", 3)] {
            let mut tree = board(card, scale);
            let p = |x: f32, y: f32| vec2(x, y) * scale;
            assert!(touch(&mut tree, 1, Contact::Down, p(40., 40.)));
            // Trembling is not carrying.
            touch(&mut tree, 1, Contact::Move, p(43., 41.));
            assert_eq!(tree.drags().count(), 0);
            touch(&mut tree, 1, Contact::Move, p(240., 50.));
            let drag = tree.drags().next().unwrap();
            assert_eq!((drag.widget, drag.over), (CARD, Some(TABLE)));
            // On top of everything, with its caption, and not cut off.
            let views: Vec<_> = tree.views().collect();
            let order: Vec<_> = views.iter().map(|v| v.id).collect();
            assert_eq!(order, [TABLE, BIN, CARD, NAME]);
            assert!(views[0].target && !views[1].target);
            assert!(views[2].carried && views[3].carried && views[3].caption_visible);
            assert_eq!(views[2].rect.min, p(200., 10.));
            touch(&mut tree, 1, Contact::Up, p(240., 50.));
            assert_eq!(tree.dropped(), Some((CARD, TABLE)));
            assert!(!tree.clicked(CARD));
            // It lies in its old place until the game moves it.
            assert_eq!(tree.drags().count(), 0);
            let view = tree.views().find(|v| v.id == CARD).unwrap();
            assert_eq!(view.rect.min, Vec2::ZERO);
            tree.begin_tick();
            assert!(tree.drops().is_empty());
        }
    }
}
#[test]
fn other_places_and_interruptions_give_it_back() {
    for (end, phase) in [
        (vec2(240., 240.), Contact::Up),
        (vec2(150., 350.), Contact::Up),
        (vec2(240., 40.), Contact::Cancel),
    ] {
        let mut tree = board(Widget::panel(), 1.);
        touch(&mut tree, 1, Contact::Down, vec2(40., 40.));
        touch(&mut tree, 1, Contact::Move, vec2(240., 40.));
        touch(&mut tree, 1, phase, end);
        assert_eq!(tree.drops().len(), 1);
        assert_eq!(tree.dropped(), None, "{end}");
    }
    // A turned phone ends it as well.
    let mut tree = board(Widget::panel(), 1.);
    touch(&mut tree, 1, Contact::Down, vec2(40., 40.));
    touch(&mut tree, 1, Contact::Move, vec2(240., 40.));
    let hud = Hud::new(vec2(700., 300.), Insets::default(), 1.).unwrap();
    tree.layout(hud).unwrap();
    assert_eq!((tree.drags().count(), tree.dropped()), (0, None));
}
#[test]
fn a_button_that_can_be_carried_is_still_a_button() {
    let mut tree = board(Widget::button("", 3), 1.);
    touch(&mut tree, 1, Contact::Down, vec2(40., 40.));
    touch(&mut tree, 1, Contact::Up, vec2(41., 40.));
    assert!(tree.clicked(CARD) && tree.drops().is_empty());
    // Without the name it stays where it is.
    let plain = Widget::button("", 3);
    let mut tree = WidgetTree::new([WidgetNode::new(CARD, at(0., 0., plain))]).unwrap();
    let hud = Hud::new(vec2(400., 400.), Insets::default(), 1.).unwrap();
    tree.layout(hud).unwrap();
    touch(&mut tree, 1, Contact::Down, vec2(40., 40.));
    touch(&mut tree, 1, Contact::Move, vec2(200., 200.));
    assert_eq!(tree.drags().count(), 0);
}
#[test]
fn a_list_scrolls_along_and_gives_up_its_row_sideways() {
    let rows = (0..10).map(|i| {
        let row = Widget {
            carry: "item".into(),
            size: vec2(100., 40.),
            ..at(0., 0., Widget::panel())
        };
        WidgetNode::new(10 + i, row).child_of(1)
    });
    let list = Widget {
        children: Arrangement::Column,
        scroll: true,
        size: vec2(100., 200.),
        ..at(0., 0., Widget::panel())
    };
    let bag = Widget {
        accept: "item".into(),
        ..at(200., 0., Widget::panel())
    };
    let nodes = rows.chain([WidgetNode::new(1, list), WidgetNode::new(2, bag)]);
    let mut tree = WidgetTree::new(nodes).unwrap();
    let hud = Hud::new(vec2(400., 400.), Insets::default(), 1.).unwrap();
    tree.layout(hud).unwrap();
    touch(&mut tree, 1, Contact::Down, vec2(50., 60.));
    touch(&mut tree, 1, Contact::Move, vec2(52., 20.));
    assert_eq!(tree.drags().count(), 0);
    touch(&mut tree, 1, Contact::Move, vec2(52., -20.));
    touch(&mut tree, 1, Contact::Up, vec2(52., -20.));
    assert!(tree.scroll_offset(1).unwrap() > 20.);
    tree.set_scroll(1, 0.).unwrap();
    touch(&mut tree, 1, Contact::Down, vec2(50., 60.));
    touch(&mut tree, 1, Contact::Move, vec2(240., 40.));
    touch(&mut tree, 1, Contact::Up, vec2(240., 40.));
    assert_eq!(tree.dropped(), Some((11, 2)));
}

#[test]
fn the_hand_feels_a_press_and_a_lift_once() {
    for (card, press, lift) in [
        (Widget::button("", 3), Feel::Medium, Feel::None),
        (Widget::panel(), Feel::None, Feel::Medium),
    ] {
        let card = Widget {
            feel: Feel::Medium,
            ..card
        };
        let mut tree = board(card, 1.);
        touch(&mut tree, 1, Contact::Down, vec2(40., 40.));
        assert_eq!(tree.felt(), press);
        tree.begin_tick();
        touch(&mut tree, 1, Contact::Move, vec2(90., 40.));
        assert_eq!(tree.felt(), lift);
        tree.begin_tick();
        touch(&mut tree, 1, Contact::Move, vec2(140., 40.));
        assert_eq!(tree.felt(), Feel::None);
    }
}
