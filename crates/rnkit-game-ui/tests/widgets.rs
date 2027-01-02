#![cfg(feature = "runtime")]
use bevy::math::{Vec2, vec2};
use rnkit_game_input::{Action, Contact, PointerEvent};
use rnkit_game_ui::*;

fn hud() -> Hud {
    Hud::new(
        vec2(380., 700.),
        Insets {
            left: 8.,
            right: 12.,
            top: 24.,
            bottom: 16.,
        },
        1.,
    )
    .unwrap()
}
fn button(id: u64, offset: Vec2) -> WidgetNode {
    WidgetNode::new(
        id,
        Widget {
            anchor: Vec2::ZERO,
            pivot: Vec2::ZERO,
            size: vec2(120., 48.),
            offset,
            radius: 0.,
            ..Widget::button("Fire", 1)
        },
    )
}
fn pointer(tree: &mut WidgetTree, id: u64, phase: Contact, p: Vec2) -> bool {
    tree.pointer(PointerEvent {
        id,
        phase,
        position: p,
    })
}
fn row() -> WidgetTree {
    let mut tree = WidgetTree::new([
        button(2, Vec2::ZERO).child_of(1),
        button(3, Vec2::ZERO).child_of(1),
        WidgetNode::new(
            1,
            Widget {
                children: Arrangement::Row,
                padding: 8.,
                gap: 4.,
                size: vec2(-124., -600.),
                ..Widget::panel()
            },
        ),
    ])
    .unwrap();
    tree.layout(hud()).unwrap();
    tree
}

#[test]
fn safe_parent_layout_clips_children_and_matches_half_open_hit_boundaries() {
    let mut t = row();
    assert!(!t.layout(hud()).unwrap());
    let slots = t.views().collect::<Vec<_>>();
    assert_eq!(slots.len(), 3);
    assert_eq!(slots[0].rect.size(), vec2(236., 60.));
    assert_eq!(slots[1].rect.min, vec2(16., 32.));
    assert_eq!(slots[2].rect.min, vec2(140., 32.));
    assert_eq!(slots[2].rect.max, vec2(260., 80.));
    assert_eq!(slots[2].visible_rect.max, vec2(244., 80.));
    assert_eq!(t.hit_test(vec2(16., 32.)), Some(2));
    assert_eq!(t.hit_test(vec2(136., 32.)), None);
    assert_eq!(t.hit_test(vec2(140., 32.)), Some(3));
    assert_eq!(t.hit_test(vec2(244., 72.)), None);
    assert_eq!(t.hit_test(vec2(240., 80.)), None);
    t.set_visible(2, false).unwrap();
    assert_eq!(t.hit_test(vec2(16., 32.)), Some(3));
    t.set_enabled(1, false).unwrap();
    assert_eq!(t.hit_test(vec2(16., 32.)), None);
    assert!(!t.command(UiCommand::Next));
    assert!(t.views().all(|v| !v.enabled));
}

#[test]
fn overlapping_siblings_respect_layer_subtree_order_and_round_corners() {
    let mut front = button(1, Vec2::ZERO);
    front.widget.layer = 3;
    front.widget.radius = 16.;
    let mut child = button(4, Vec2::ZERO).child_of(3);
    child.widget.layer = 999;
    let mut t = WidgetTree::new([
        front,
        child,
        button(2, Vec2::ZERO),
        WidgetNode::new(3, Widget::panel()),
    ])
    .unwrap();
    t.layout(hud()).unwrap();
    assert_eq!(t.views().map(|v| v.id).collect::<Vec<_>>(), [2, 3, 4, 1]);
    assert_eq!(t.hit_test(vec2(8., 24.)), Some(4));
    let p = vec2(40., 44.);
    assert!(pointer(&mut t, 4, Contact::Down, p));
    assert!(!t.pressed(4));
    assert!(t.pressed(1));
    assert!(pointer(&mut t, 4, Contact::Up, p));
    assert!(!t.clicked(4) && t.clicked(1));
    assert!(t.actions().pressed(Action::ATTACK) && t.actions().released(Action::ATTACK));
    t.begin_tick();
    assert!(!t.clicked(1) && !t.actions().released(Action::ATTACK));
}

#[test]
fn moving_between_buttons_does_not_retarget_and_shared_actions_release_once() {
    let mut t = row();
    let a = vec2(42., 48.);
    let b = vec2(190., 48.);
    assert!(pointer(&mut t, 9, Contact::Down, a));
    t.begin_tick();
    assert!(pointer(&mut t, 7, Contact::Down, b));
    assert!(!t.actions().pressed(Action::ATTACK));
    assert!(pointer(&mut t, 9, Contact::Move, b));
    assert!(t.captured(9) && !t.pressed(2));
    assert!(pointer(&mut t, 9, Contact::Up, b));
    assert!(!t.clicked(2) && !t.clicked(3));
    assert!(t.actions().held(Action::ATTACK));
    assert!(!t.actions().released(Action::ATTACK));
    assert!(pointer(&mut t, 7, Contact::Up, b));
    assert!(t.clicked(3) && t.actions().released(Action::ATTACK));
    assert!(!pointer(&mut t, 7, Contact::Up, b));
    assert!(!pointer(&mut t, 7, Contact::Down, Vec2::NAN));
}

#[test]
fn rotation_deactivation_removal_and_capture_cancellation() {
    let mut t = row();
    let p = vec2(42., 48.);
    for i in 0..4 {
        t.layout(hud()).unwrap();
        t.begin_tick();
        pointer(&mut t, i, Contact::Down, p);
        match i {
            0 => {
                t.layout(Hud::new(vec2(800., 400.), Insets::default(), 1.5).unwrap())
                    .unwrap();
            }
            1 => {
                t.set_enabled(1, false).unwrap();
                t.set_enabled(1, true).unwrap();
            }
            2 => {
                pointer(&mut t, i, Contact::Cancel, Vec2::NAN);
            }
            _ => {
                t.replace([]).unwrap();
            }
        }
        assert!(!t.captured(i));
        assert!(!pointer(&mut t, i, Contact::Up, p));
        assert!(t.actions().released(Action::ATTACK));
        assert_eq!(t.events().last().unwrap().kind, UiEventKind::Cancelled);
        assert!(!t.clicked(2));
    }
}

#[test]
fn focus_wrap_direction_and_key_repeat_are_predictable() {
    use UiCommand::*;
    let mut t = row();
    assert!(t.command(Next));
    assert_eq!(t.focused(), Some(2));
    assert!(t.command(Right));
    assert_eq!(t.focused(), Some(3));
    assert!(!t.command(Down));
    t.command(Activate(true));
    t.command(Activate(true));
    assert_eq!(t.events().len(), 1);
    assert!(t.command(Next));
    assert_eq!(t.focused(), Some(2));
    assert!(t.actions().released(Action::ATTACK));
    assert!(!t.command(Activate(false)));
    assert!(!t.clicked(3));
    t.command(Previous);
    t.command(Activate(true));
    t.command(Activate(false));
    assert!(t.clicked(3));
    t.command(Cancel);
    assert_eq!(t.focused(), None);
}

#[test]
fn invalid_tree_replacements_are_atomic() {
    let mut t = row();
    pointer(&mut t, 7, Contact::Down, vec2(32., 48.));
    let b = |id| button(id, Vec2::ZERO);
    for nodes in [
        vec![b(8), b(8)],
        vec![b(1).child_of(7)],
        vec![b(1).child_of(8), b(8).child_of(1)],
        vec![button(7, Vec2::NAN)],
        vec![WidgetNode::new(5, Widget::button("Test", 64))],
        (0..=1024).map(b).collect(),
    ] {
        assert!(t.replace(nodes).is_err());
        assert!(t.captured(7));
        assert!(t.pressed(2));
        assert_eq!(t.len(), 3);
    }
    assert!(
        t.layout(Hud {
            scale: f32::INFINITY,
            ..hud()
        })
        .is_err()
    );
    assert_eq!(t.hud(), Some(hud()));
    assert!(t.captured(7));
}

#[test]
fn pressure_is_bounded_without_stuck_actions() {
    let mut t = row();
    let p = vec2(42., 48.);
    for id in 0..32 {
        assert!(pointer(&mut t, id, Contact::Down, p));
    }
    assert!(!pointer(&mut t, 32, Contact::Down, p));
    assert!(t.command(UiCommand::Activate(true)));
    t.cancel_all();
    assert_eq!(t.actions().down, 0);
    for _ in 0..1024 {
        pointer(&mut t, 4, Contact::Down, p);
        pointer(&mut t, 4, Contact::Up, p);
    }
    assert_eq!(t.events().len(), 256);
    assert!(t.dropped_events() > 0);
    assert!(!t.captured(4));
    assert_eq!(t.actions().down, 0);
    t.begin_tick();
    assert_eq!(t.dropped_events(), 0);
}

#[test]
fn dynamic_meters_and_captions_keep_existing_input() {
    let mut t = WidgetTree::new([
        button(4, Vec2::ZERO),
        WidgetNode::new(
            5,
            Widget {
                kind: WidgetKind::Meter,
                ..Widget::default()
            },
        ),
    ])
    .unwrap();
    t.layout(hud()).unwrap();
    assert!(pointer(&mut t, 8, Contact::Down, vec2(32., 48.)));
    t.set_label(5, "42 / 100").unwrap();
    t.set_value(5, 0.42).unwrap();
    assert_eq!(t.get(5).unwrap().label, "42 / 100");
    assert_eq!(t.get(5).unwrap().value, 0.42);
    assert!(t.set_label(5, "not\tplain text").is_err());
    assert!(t.set_value(5, 1.1).is_err() && t.set_value(4, 1.).is_err());
    assert!(t.captured(8));
    t.suspend();
    assert_eq!(t.views().count(), 0);
    assert!(!t.captured(8));
}

#[test]
fn name_binding_survives_translation_and_rejects_ambiguous_captions() {
    let mut t = WidgetTree::new([
        WidgetNode::button(1, "Start", Action::INTERACT).named("StartGame"),
        WidgetNode::button(2, "Back", Action::MENU),
        WidgetNode::button(3, "Back", Action::MENU),
        WidgetNode::new(4, Widget::panel()).named("Controls"),
    ])
    .unwrap();
    let id = t.button("StartGame").unwrap();
    t.set_label(id, "시작하기").unwrap();
    assert_eq!(t.button("StartGame"), Ok(id));
    assert_eq!(t.get(id).unwrap().action, Action::INTERACT.slot());
    let mismatch = t.button("Controls").unwrap_err();
    assert!(mismatch.contains("Panel") && mismatch.contains("Button"));
    let duplicate = t.id("Back").unwrap_err();
    assert!(duplicate.contains("#2") && duplicate.contains("#3"));
    assert!(t.button("Strat").unwrap_err().contains("StartGame"));
}

#[test]
fn covered_and_clipped_captions_never_bleed_over_other_controls() {
    let mut t = WidgetTree::new([button(1, Vec2::ZERO), button(2, Vec2::ZERO)]).unwrap();
    t.layout(hud()).unwrap();
    let visible = |t: &WidgetTree| {
        t.views()
            .filter(|v| v.caption_visible)
            .map(|v| v.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(visible(&t), [2]);
    t.sync_visibility(|id| id == 1);
    assert_eq!(visible(&t), [1]);
    t.set_visible(1, false).unwrap();
    t.sync_visibility(|_| true);
    assert_eq!(visible(&t), [2]);
    assert_eq!(visible(&row()), [2]);
}

// Compare the spatial filter to painter-order rectangle intersection,
// independently of bucket boundaries or how the filter is implemented.
fn assert_caption_order(tree: &WidgetTree) {
    let shown = tree.views().collect::<Vec<_>>();
    for (i, view) in shown.iter().enumerate() {
        let a = view.rect;
        let covered = shown[i + 1..].iter().any(|later| {
            let b = later.visible_rect;
            later.widget.kind != WidgetKind::Label
                && a.min.x < b.max.x
                && b.min.x < a.max.x
                && a.min.y < b.max.y
                && b.min.y < a.max.y
        });
        assert_eq!(
            view.caption_visible,
            !view.widget.label.is_empty() && a == view.visible_rect && !covered,
            "caption {:?} at {:?}",
            view.id,
            a
        );
    }
}

#[test]
fn caption_culling_matches_painter_order_across_bands_and_layers() {
    for n in [2, 48, 49, 63, 64, 65, 130, 257, Widget::LIMIT] {
        let mut seed = 9349u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / ((1 << 24) as f32)
        };
        let mut tree = WidgetTree::new((1..=n).map(|i| {
            let mut node = WidgetNode::new(
                i as u64,
                Widget {
                    kind: match i % 7 {
                        1 => WidgetKind::Panel,
                        2 => WidgetKind::Label,
                        3 => WidgetKind::Meter,
                        _ => WidgetKind::Button,
                    },
                    enabled: i % 11 != 5,
                    opacity: if i % 29 == 5 { 0. } else { 0.8 },
                    layer: (i % 5) as i16,
                    pivot: Vec2::ZERO,
                    anchor: Vec2::ZERO,
                    offset: vec2(random() * 850. - 25., random() * 455. - 15.),
                    size: vec2(random() * 81. + 0.02, random() * 59. + 0.05),
                    clip: i % 2 == 1,
                    padding: 0.,
                    ..Widget::button(if i % 9 == 0 { "" } else { "Test" }, 2)
                },
            );
            if i >= 3 && i % 7 == 2 {
                node.widget.offset = vec2(3., -2.);
                node = node.child_of((i - 1) as u64);
            }
            node
        }))
        .unwrap();
        for scale in [0.6, 1., 2.] {
            tree.layout(
                Hud::new(
                    vec2(864., 456.),
                    Insets {
                        left: 7.,
                        right: 5.,
                        top: 3.,
                        bottom: 4.,
                    },
                    scale,
                )
                .unwrap(),
            )
            .unwrap();
            assert_caption_order(&tree);
            tree.set_label(1, "").unwrap();
            tree.set_label(n as u64, "Z").unwrap();
            tree.set_label(1, "Test").unwrap();
            assert_caption_order(&tree);
            tree.set_visible(2, scale != 1.).unwrap();
            tree.set_geometry(1, vec2(250., 24.), vec2(109., 86.))
                .unwrap();
            assert_caption_order(&tree);
        }
    }
}

#[test]
fn a_touching_edge_does_not_hide_a_caption_but_a_fractional_overlap_does() {
    let mut t = WidgetTree::new((0..256).map(|i| {
        let mut node = button(i + 1, vec2((i % 16) as f32 * 40., (i / 16) as f32 * 24.));
        node.widget.size = vec2(40., 24.);
        node
    }))
    .unwrap();
    t.layout(Hud::new(vec2(640., 384.), Insets::default(), 1.).unwrap())
        .unwrap();
    assert_eq!(t.views().filter(|v| v.caption_visible).count(), 256);
    t.set_geometry(2, vec2(39.999, 0.), vec2(40., 24.)).unwrap();
    assert!(!t.views().next().unwrap().caption_visible);
    assert_caption_order(&t);
    t.set_visible(2, false).unwrap();
    assert!(t.views().next().unwrap().caption_visible);
    assert_caption_order(&t);
}

#[test]
fn stick_and_button_can_be_held_together_without_sharing_focus_or_actions() {
    let mut tree = WidgetTree::new([
        WidgetNode::new(1, Widget::stick()),
        WidgetNode::new(2, Widget::button("Jump", Action::JUMP.slot())),
    ])
    .unwrap();
    tree.layout(hud()).unwrap();
    let center = |id| tree.views().find(|v| v.id == id).unwrap().rect.center();
    let (stick, jump) = (center(1), center(2));
    let p = |id, phase, position| PointerEvent {
        id,
        phase,
        position,
    };
    assert_eq!(tree.hit_test(stick), Some(1));
    assert!(!tree.focus(Some(1)));
    assert!(tree.command(UiCommand::Next));
    assert_eq!(tree.focused(), Some(2));
    assert!(tree.pointer(p(10, Contact::Down, stick + Vec2::X * 5.)));
    assert_eq!(tree.movement(), Some(Vec2::ZERO));
    assert_eq!(tree.focused(), Some(2));
    assert_eq!(tree.actions().presses, 0);
    assert!(tree.events().is_empty());
    assert!(tree.pointer(p(11, Contact::Down, jump)));
    assert!(tree.actions().pressed(Action::JUMP));
    assert!(tree.pointer(p(10, Contact::Move, stick + vec2(220., -220.))));
    assert!(tree.stick(1).unwrap().distance(vec2(1., -1.).normalize()) < 0.001);
    assert_eq!(tree.stick(2), None);
    tree.begin_tick();
    assert!(tree.actions().held(Action::JUMP));
    assert!(!tree.actions().pressed(Action::JUMP));
    assert!(tree.pointer(p(11, Contact::Up, jump)));
    assert!(tree.clicked(2) && tree.claimed(11));
    assert!(!tree.captured(11));
    assert!(tree.captured(10));
    assert!(tree.pointer(p(10, Contact::Cancel, Vec2::ZERO)));
    assert_eq!(tree.movement(), None);
    assert!(!tree.clicked(1) && !tree.pressed(1));
    tree.begin_tick();
    assert!(!tree.claimed(11));
}
#[test]
fn stick_ignores_extra_fingers_and_releases_on_rotation_disable_or_removal() {
    let mut tree = WidgetTree::new([WidgetNode::new(7, Widget::stick())]).unwrap();
    tree.layout(hud()).unwrap();
    let c = tree.views().next().unwrap().rect.center();
    let p = |id, phase, delta| PointerEvent {
        id,
        phase,
        position: c + delta,
    };
    assert!(tree.pointer(p(1, Contact::Down, Vec2::X * 29.)));
    let x = tree.stick(7).unwrap().x;
    assert!((0.42..0.44).contains(&x));
    assert!(tree.pointer(p(2, Contact::Down, Vec2::NEG_X * 29.)));
    assert_eq!(tree.movement().unwrap().x, x);
    assert!(tree.pointer(p(1, Contact::Up, Vec2::ZERO)));
    assert!(tree.pointer(p(2, Contact::Move, Vec2::NEG_X * 21.)));
    assert_eq!(tree.movement(), None);
    assert!(!tree.pressed(7));
    assert!(tree.pointer(p(2, Contact::Up, Vec2::ZERO)));
    assert!(tree.claimed(2));
    tree.begin_tick();
    for i in 0..4 {
        assert!(tree.pointer(p(1, Contact::Down, Vec2::Y * 16.)));
        assert!(tree.movement().unwrap().y > 0.);
        match i {
            0 => {
                tree.set_enabled(7, false).unwrap();
                tree.set_enabled(7, true).unwrap();
            }
            1 => {
                tree.layout(Hud::new(vec2(780., 360.), Insets::default(), 1.).unwrap())
                    .unwrap();
                tree.layout(hud()).unwrap();
            }
            2 => {
                tree.suspend();
                tree.layout(hud()).unwrap();
            }
            _ => {
                tree.replace([]).unwrap();
            }
        }
        assert!(!tree.captured(1));
        assert_eq!(tree.movement(), None);
        assert!(tree.events().is_empty());
    }
}
