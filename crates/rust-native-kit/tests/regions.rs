use rnkit_test::{Change, TestRenderer};
use rust_native::{LiveCounts, Runtime, Stats, ViewId, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type Ui = Runtime<TestRenderer>;
fn id(ui: &Ui, name: &str) -> ViewId {
    ui.renderer()
        .buttons(name)
        .next()
        .unwrap_or_else(|| panic!("missing {name}"))
}
fn tap(ui: &mut Ui, name: &str) {
    let key = id(ui, name);
    assert!(ui.press(key))
}

#[screen]
fn pane(log: Rc<RefCell<Vec<String>>>) -> impl View {
    let current = state(|| 0u32);
    let value = state(|| 0u32);
    let parent = log.clone();
    on_appear(move || parent.borrow_mut().push("parent".into()));
    col! {
        button("before"),
        keyed(move||current.get()/2,move|section|{
            let saved=value.get();
            let hits=state(||0u32);
            let show=log.clone();
            let hide=log.clone();
            on_appear(move||show.borrow_mut().push(format!("show {section}")));
            on_dispose(move||hide.borrow_mut().push(format!("hide {section}")));
            col!{
                text(format!("key {section}/{saved}")),
                button(move||format!("+{}",hits.get())).on_press(move||hits.inc()),
            }
        }),
        button("next").on_press(move||{value.inc();current.inc()}),
        button("same").on_press(move||value.inc()),
    }
}
#[test]
fn equal_keys_skip_construction_and_only_the_removed_child_loses_local_state() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(pane(log.clone()));
    assert_eq!(log.borrow().as_slice(), ["show 0", "parent"]);
    let (first, next, old) = (id(&ui, "before"), id(&ui, "next"), id(&ui, "+0"));
    let live = ui.live_counts();
    assert!(ui.press(old));
    ui.take_stats();
    tap(&mut ui, "same");
    assert_eq!(ui.take_stats(), Stats::default());
    tap(&mut ui, "next");
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            ..Default::default()
        }
    );
    assert_eq!(id(&ui, "+1"), old);
    tap(&mut ui, "next");
    assert_eq!(ui.renderer().labels(), ["key 1/3"]);
    assert_eq!(
        log.borrow().as_slice(),
        ["show 0", "parent", "hide 0", "show 1"]
    );
    assert!(!ui.press(old));
    assert_ne!(id(&ui, "+0"), old);
    assert_eq!(ui.live_counts(), live);
    assert_eq!(ui.take_stats().screen_builds, 0);
    for _ in 0..256 {
        tap(&mut ui, "next")
    }
    assert_eq!(id(&ui, "before"), first);
    assert_eq!(id(&ui, "next"), next);
    assert_eq!(ui.live_counts(), live);
    ui.unmount();
    assert_eq!(log.borrow().last().unwrap(), "hide 129");
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[screen]
fn nested(visited: Rc<Cell<usize>>) -> impl View {
    let show = state(|| true);
    let deep = state(|| true);
    let label = state(|| "start");
    col! {
        when(move||show.get(),move||{
            let visited=visited.clone();
            when(move||deep.get(),move||{
                visited.set(visited.get()+1);
                text(move||label.get())
            }).otherwise(||text("obsolete"))
        }).otherwise(||button("empty")),
        button("hide").on_press(move||{
            label.set("never render");
            deep.set(false);
            show.set(false)
        }),
        button("show").on_press(move||show.set(true)),
        button("toggle twice").on_press(move||{show.set(false);show.set(true)}),
    }
}
#[test]
fn a_new_parent_supersedes_a_dirty_child_even_if_the_leaf_changed_first() {
    let builds = Rc::new(Cell::new(0));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(nested(builds.clone()));
    ui.take_stats();
    tap(&mut ui, "toggle twice");
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            ..Default::default()
        }
    );
    ui.renderer_mut().take_changes();
    tap(&mut ui, "hide");
    let changes = ui.renderer_mut().take_changes();
    assert!(
        !changes
            .iter()
            .any(|c| matches!(c,Change::Text(_,s) if s=="never render"||s=="obsolete"))
    );
    assert_eq!(ui.take_stats().calculations, 1);
    assert_eq!(ui.live_counts().pending, 0);
    assert_eq!(builds.get(), 1);
    tap(&mut ui, "show");
    assert_eq!(ui.renderer().labels(), ["obsolete"]);
}

#[screen]
fn detail() -> impl View {
    let nav = navigation();
    button("back").on_press(move || nav.back())
}
#[screen]
fn home() -> impl View {
    let nav = navigation();
    button("go").on_press(move || nav.push(detail()))
}
#[screen]
fn host() -> impl View {
    let shown = state(|| false);
    let nav = navigation();
    col! {
        when(move||shown.get(),||navigation_stack(home())),
        button("open").on_press(move||nav.present(modal(detail()))),
        button("show").on_press(move||shown.set(true)),
    }
}
#[test]
fn retained_background_tree_uses_its_own_route_when_the_popup_closes() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(host());
    ui.batch(|ui| {
        tap(ui, "open");
        tap(ui, "show");
    });
    let modal = ui.active_presentation().unwrap();
    assert!(!ui.press(id(&ui, "go")));
    assert!(ui.dismiss(modal));
    tap(&mut ui, "go");
    assert!(ui.renderer().buttons("back").next().is_some());
}

#[screen]
fn manage(show: Rc<Cell<Option<State<bool>>>>) -> impl View {
    let shown = state(|| false);
    show.set(Some(shown));
    let nav = navigation();
    col! {
        when(move||shown.get(),||navigation_stack(home())),
        button("show modal").on_press(move||nav.present(modal(detail()))),
    }
}
#[test]
fn a_new_deck_created_behind_a_modal_can_navigate_after_the_modal_closes() {
    let mut ui = Runtime::new(TestRenderer::default());
    let flag = Rc::new(Cell::new(None));
    ui.mount(manage(flag.clone()));
    tap(&mut ui, "show modal");
    let modal = ui.active_presentation().unwrap();
    flag.get().unwrap().set(true);
    ui.flush();
    let go = id(&ui, "go");
    assert!(!ui.press(go));
    assert!(ui.dismiss(modal));
    assert!(ui.press(go));
    assert!(ui.renderer().buttons("back").next().is_some());
}

#[screen]
fn disappearing() -> impl View {
    let shown = state(|| true);
    when(
        move || shown.get(),
        move || {
            let nav = navigation();
            button("close and open").on_press(move || {
                shown.set(false);
                nav.present(sheet(detail()))
            })
        },
    )
}
#[test]
fn dismissed_regions_cannot_open_a_late_sheet() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(disappearing());
    tap(&mut ui, "close and open");
    assert_eq!(ui.active_presentation(), None);
    assert_eq!(ui.live_counts().views, 1);
    assert_eq!(ui.live_counts().scopes, 1);
}
