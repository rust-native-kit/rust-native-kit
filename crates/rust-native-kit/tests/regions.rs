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
fn bounded_panes() -> impl View {
    let open = state(|| true);
    let width = state(|| 222u16);
    row! {
        when(move || open.get(), || col! {
            scroll_view(text("rows")).vertical().fill_width().grow(1),
            button("footer").height(32),
        }).bind_width(move || if open.get() { width.get() } else { 0 }).fill_height(),
        button("toggle").on_press(move || open.set(!open.get())),
        button("resize").on_press(move || width.set(318)),
    }
}

#[test]
fn bounded_conditional_constrains_a_scrolling_branch_and_keeps_its_footer() {
    use rnkit_renderer::Kind;
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(bounded_panes());
    let pane = ui.renderer().controls()[1].id;
    let check = |ui: &Ui, width: u16| {
        let controls = ui.renderer().controls();
        let region = controls.iter().find(|v| v.id == pane).unwrap();
        assert_eq!(region.kind, Kind::Overlay);
        assert!(region.layout.fill_height && !region.layout.fill_width);
        if rust_native::LIVE_SIZING {
            let size = region
                .hooks
                .iter()
                .find_map(|h| h.get::<rnkit_layout::BoundSize>())
                .unwrap();
            assert_eq!((size.width, size.height), (width, None));
        } else {
            assert!(region.layout.fixed_width);
            assert_eq!(region.layout.min_width, 222);
        }
        let mut children = controls.iter().filter(|v| v.parent == Some(pane));
        if width == 0 {
            assert!(children.next().is_none());
            return;
        }
        let body = children.next().unwrap();
        assert!(children.next().is_none());
        assert!(body.layout.fill_width && body.layout.fill_height && body.layout.weighted);
        assert_eq!(body.layout.placement, Some(rnkit_layout::Alignment::Center));
        let list = controls
            .iter()
            .find(|v| v.parent == Some(body.id) && matches!(v.kind, Kind::Scroll(_)))
            .unwrap();
        assert_eq!(list.layout.grow, 1);
        assert_eq!(list.layout.min_height, 1);
        assert!(
            controls
                .iter()
                .any(|v| v.parent == Some(body.id) && v.text == "footer")
        );
    };
    check(&ui, 222);
    let footer = id(&ui, "footer");
    tap(&mut ui, "resize");
    check(&ui, 318);
    assert_eq!(id(&ui, "footer"), footer);
    tap(&mut ui, "toggle");
    check(&ui, 0);
    tap(&mut ui, "toggle");
    check(&ui, 318);
    assert_ne!(id(&ui, "footer"), footer);
}

#[test]
fn a_growing_scroll_only_releases_the_fallback_along_its_own_axis() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(row! {
        scroll_view(text("horizontal")).horizontal().grow(1),
        col! { scroll_view(text("vertical")).vertical().grow(1) },
        col! { scroll_view(text("explicit")).min_height(60).grow(1) },
    });
    let minima = ui
        .renderer()
        .controls()
        .iter()
        .filter(|v| matches!(v.kind, rnkit_renderer::Kind::Scroll(_)))
        .map(|v| (v.layout.min_width, v.layout.min_height))
        .collect::<Vec<_>>();
    assert_eq!(minima, [(1, 192), (300, 1), (300, 60)]);
}

#[test]
fn region_viewports_require_two_bounded_axes_and_respect_the_branch_size() {
    use rnkit_renderer::Kind;
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(col! {
        when(|| true, || col!{}).width(160).fill_height(),
        switch_view(|| (), |_| row!{}).fill_width().height(90),
        when(|| true, || col!{}.width(55)).dimensions(160, 90),
        when(|| true, || col!{}.intrinsic()).bind_dimensions(|| (160, 90)),
        when(|| true, || col!{}).width(160).grow(1),
        when(|| true, || col!{}).min_width(160).fill_height(),
        when(|| true, || col!{}).fill_width(),
        when(|| true, || col!{}).grow(1),
        row! { when(|| true, || col!{}).fill_height().grow(1) },
    });
    let views = ui.renderer().controls();
    let panes: Vec<_> = views
        .iter()
        .filter(|v| v.parent == Some(views[0].id))
        .collect();
    let child = |id| views.iter().find(|v| v.parent == Some(id)).unwrap();
    for pane in panes[..5].iter().copied().chain([child(panes[8].id)]) {
        assert_eq!(pane.kind, Kind::Overlay);
        assert_eq!(
            child(pane.id).layout.placement,
            Some(rnkit_layout::Alignment::Center)
        );
    }
    for pane in &panes[5..8] {
        assert!(matches!(pane.kind, Kind::Stack(_)));
        assert!(child(pane.id).layout.placement.is_none());
    }
    assert!(child(panes[2].id).layout.fixed_width);
    assert_eq!(child(panes[2].id).layout.min_width, 55);
    assert!(child(panes[2].id).layout.fill_height);
    assert_eq!(child(panes[3].id).layout.fill_bits(), 0);
}

#[screen]
fn pane(log: Rc<RefCell<Vec<String>>>) -> impl View {
    let current = state(|| 0u32);
    let value = state(|| 0u32);
    let parent = log.clone();
    on_appear(move || parent.borrow_mut().push("parent".into()));
    col! {
        button("before"),
        switch_view(move||current.get()/2,move|section|{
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

#[test]
fn previous_name_still_builds_a_switchable_region() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(legacy_switch());
    assert_eq!(ui.renderer().labels(), ["first"]);
    tap(&mut ui, "change");
    assert_eq!(ui.renderer().labels(), ["second"]);
}

#[screen]
#[allow(deprecated)]
fn legacy_switch() -> impl View {
    let page = state(|| "first");
    col! {
        keyed(move || page.get(), text),
        button("change").on_press(move || page.set("second")),
    }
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

#[screen]
fn swapping() -> impl View {
    let n = state(|| 0u32);
    switch_view(
        move || n.get() / 2,
        move |k| {
            col! {
                button(format!("advance {k}")).on_press(move||n.inc())
            }
        },
    )
    .transition(Transition::fade())
    .fill()
}

#[test]
fn transition_is_transient_and_an_equal_key_never_animates() {
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(swapping());
    let live = ui.live_counts();
    let events = |ui: &mut Ui| {
        ui.renderer_mut()
            .take_changes()
            .into_iter()
            .filter_map(|c| match c {
                Change::Configure(_, hook)
                    if hook.get::<rnkit_renderer::PageSwitch>().is_some() =>
                {
                    Some("swap")
                }
                Change::Configure(_, hook) => hook
                    .get::<rnkit_renderer::PageState>()
                    .map(|p| if p.visible { "in" } else { "out" }),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(events(&mut ui).is_empty());
    for i in 0..10 {
        let button = id(&ui, &format!("advance {i}"));
        assert!(ui.press(button));
        assert!(events(&mut ui).is_empty());
        assert!(ui.press(button));
        assert_eq!(events(&mut ui), ["swap", "out", "in"]);
        assert!(!ui.press(button));
        assert_eq!(ui.live_counts(), live);
    }
}

#[screen]
fn directed(reads: Rc<Cell<u32>>) -> impl View {
    let step = state(|| 0i32);
    let back = state(|| false);
    let go = move |delta: i32| {
        back.set(delta < 0);
        step.update(|n| *n += delta);
    };
    col! {
        button("flip").on_press(move || back.set(!back.get())),
        button("next").on_press(move || go(1)),
        rust_native::system_back(button("back").on_press(move || go(-1))),
        switch_view(move || step.get(), move |page| text(page.to_string()))
            .transition_by(move || {
                reads.set(reads.get()+1);
                let dx = if back.get() { -0.25 } else { 0.25 };
                Transition::custom().enter(|p| p.offset(dx, 0.))
            }),
    }
}

#[test]
fn a_replacement_reads_its_direction_once_without_observing_it_as_a_key() {
    let reads = Rc::new(Cell::new(0));
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(directed(reads.clone()));
    tap(&mut ui, "flip");
    assert_eq!(reads.get(), 0);
    let mut shifts = vec![];
    for action in ["next", "next", "back", "back"] {
        tap(&mut ui, action);
        for change in ui.renderer_mut().take_changes() {
            if let Change::Configure(_, hook) = change
                && let Some(swap) = hook.get::<rnkit_renderer::PageSwitch>()
            {
                shifts.push(swap.transition.motion().unwrap().enter.x);
            }
        }
    }
    assert_eq!(reads.get(), 4);
    assert_eq!(shifts, [0.25, 0.25, -0.25, -0.25]);
}
