use counter::home;
use rnkit_test::{Change, TestRenderer};
use rust_native::{Axis, Boundary, Kind, LiveCounts, Runtime, Stats};

#[test]
fn second_counter_updates_once() {
    let mut ui = Runtime::new(TestRenderer::default());
    let root = ui.mount(home());
    assert_eq!(ui.renderer().labels(), ["0", "0", "0"]);
    assert_eq!(
        ui.live_counts(),
        LiveCounts {
            scopes: 4,
            states: 3,
            views: 13,
            bindings: 3,
            subscriptions: 3,
            pending: 0,
        }
    );
    assert_eq!(
        ui.take_stats(),
        Stats {
            screen_builds: 1,
            component_builds: 3,
            created: 13,
            calculations: 3,
            writes: 17,
            removed: 0,
        }
    );
    assert_eq!(
        ui.scopes()
            .filter(|s| s.parent == Some(root) && s.kind == Boundary::Component)
            .count(),
        3
    );
    let column = ui.renderer().stacks(Axis::Vertical).next().unwrap();
    let rows: Vec<_> = ui.renderer().stacks(Axis::Horizontal).collect();
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert!(
            ui.renderer()
                .controls()
                .iter()
                .any(|c| c.id == *row && c.parent == Some(column))
        );
        let controls: Vec<_> = ui
            .renderer()
            .controls()
            .iter()
            .filter(|c| c.parent == Some(*row))
            .map(|c| c.kind.clone())
            .collect();
        assert_eq!(controls, [Kind::Button, Kind::Text, Kind::Button]);
    }
    let label = ui
        .renderer()
        .controls()
        .iter()
        .find(|c| c.parent == Some(rows[1]) && c.kind == Kind::Text)
        .unwrap()
        .id;
    let plus = ui.renderer().buttons("+").nth(1).unwrap();
    let before = ui
        .renderer()
        .controls()
        .iter()
        .map(|c| c.id)
        .collect::<Vec<_>>();
    ui.renderer_mut().take_changes();
    ui.batch(|ui| {
        assert!(ui.press(plus));
        ui.batch(|ui| assert!(ui.press(plus)));
        assert_eq!(ui.live_counts().pending, 1);
        assert_eq!(ui.renderer().labels(), ["0", "0", "0"]);
    });
    assert_eq!(ui.renderer().labels(), ["0", "2", "0"]);
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    assert_eq!(
        ui.renderer_mut().take_changes(),
        [Change::Text(label, "2".into())]
    );
    assert!(ui.renderer().controls().iter().map(|c| c.id).eq(before));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
    assert_eq!(ui.take_stats().removed, 13);
    assert!(ui.renderer().controls().is_empty());
    assert!(!ui.press(plus));
}

#[test]
fn removing_one_counter_discards_only_its_pending_work() {
    let mut ui = Runtime::new(TestRenderer::default());
    let root = ui.mount(home());
    let mut children: Vec<_> = ui
        .scopes()
        .filter(|s| s.parent == Some(root))
        .map(|s| s.id)
        .collect();
    children.sort_by_key(|id| id.generation());
    let plus: Vec<_> = ui.renderer().buttons("+").collect();
    ui.take_stats();
    ui.batch(|ui| {
        for button in &plus {
            assert!(ui.press(*button));
        }
        assert!(ui.unmount_scope(children[1]));
        assert!(!ui.unmount_scope(children[1]));
        assert!(!ui.press(plus[1]));
        assert_eq!(ui.live_counts().pending, 2);
    });
    assert_eq!(ui.renderer().labels(), ["1", "1"]);
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 2,
            writes: 2,
            removed: 4,
            ..Default::default()
        }
    );
    assert_eq!(
        ui.live_counts(),
        LiveCounts {
            scopes: 3,
            states: 2,
            views: 9,
            bindings: 2,
            subscriptions: 2,
            pending: 0
        }
    );
    let minus = ui.renderer().buttons("−").next().unwrap();
    assert!(ui.press(minus));
    assert_eq!(ui.renderer().labels(), ["0", "1"]);
}

#[test]
fn a_previous_window_or_generation_cannot_target_the_new_screen() {
    let mut a = Runtime::new(TestRenderer::default());
    let mut b = Runtime::new(TestRenderer::default());
    let root = a.mount(home());
    b.mount(home());
    let old = a.renderer().buttons("+").next().unwrap();
    assert_ne!(a.window(), b.window());
    assert!(!b.press(old));
    assert!(!b.unmount_scope(root));
    a.mount(home());
    assert!(!a.press(old));
    assert_eq!(a.renderer().labels(), ["0", "0", "0"]);
    assert_eq!(b.renderer().labels(), ["0", "0", "0"]);
}
