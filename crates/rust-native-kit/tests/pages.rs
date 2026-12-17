use rnkit_core::PageState;
use rnkit_test::{Change, TestRenderer};
use rust_native::{Command, Connections, LiveCounts, Runtime, ViewId, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type Ui = Runtime<TestRenderer>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Diary,
    Chat,
    Bookmarks,
    Missing,
}

#[derive(Default)]
struct Record {
    opens: Cell<usize>,
    closed: Cell<usize>,
    results: RefCell<Vec<Option<u32>>>,
    menu: Cell<Option<TabsHandle<Item>>>,
    detail: RefCell<Option<Navigator>>,
    diary: RefCell<Option<Navigator>>,
    cancels: Cell<usize>,
}

#[screen]
fn replacement() -> impl View {
    let nav = navigation();
    button("back from replacement").on_press(move || nav.back())
}

#[screen]
fn more() -> impl View {
    let nav = navigation();
    button("second back").on_press(move || nav.back())
}

#[screen]
fn reset_home() -> impl View {
    let nav = navigation();
    col! {text("reset root"),button("leave reset").on_press(move||nav.back())}
}

#[screen(result=u32)]
fn detail(record: Rc<Record>) -> impl View {
    let nav = navigation();
    let push = nav.clone();
    let replace = nav.clone();
    let reset = nav.clone();
    let modal_nav = nav.clone();
    let inc = state(|| 0u32);
    record.detail.replace(Some((*nav).clone()));
    let closed = record.clone();
    on_dispose(move || closed.closed.set(closed.closed.get() + 1));
    col! {
        text(move||format!("detail {}",inc.get())),
        button("inc").on_press(move||inc.inc()),
        button("finish").on_press(move||nav.finish(inc.get())),
        button("more").on_press(move||push.push(more())),
        button("replace").on_press(move||replace.replace(replacement())),
        button("reset").on_press(move||reset.reset(reset_home())),
        button("modal").on_press(move||modal_nav.present(sheet(more()))),
        view().on_drag(move|e|if e.phase==GesturePhase::Cancel{record.cancels.set(record.cancels.get()+1)}),
        text_field(),
    }
}
#[screen]
fn diary(record: Rc<Record>) -> impl View {
    record.opens.set(record.opens.get() + 1);
    let nav = navigation();
    record.diary.replace(Some(nav.clone()));
    col! {
        button("open").on_press(move||{
            let received=record.clone();
            nav.push(detail(record.clone())).on_result(move|value|received.results.borrow_mut().push(value))
        }),
        text("diary"),
    }
}
#[screen]
fn tab(title: &'static str, record: Rc<Record>) -> impl View {
    record.opens.set(record.opens.get() + 1);
    let nav = navigation();
    button(title).on_press(move || nav.push(more()))
}
#[screen]
fn shell(record: Rc<Record>) -> impl View {
    let pages = tabs()
        .tab(Item::Diary, diary(record.clone()))
        .tab(Item::Bookmarks, tab("bookmarks entry", record.clone()))
        .tab(Item::Chat, tab("chat entry", record.clone()))
        .initial(Item::Bookmarks);
    let menu = pages.handle();
    record.menu.set(Some(menu));
    col! {
        button("Diary").on_press(move||menu.select(Item::Diary)),
        button("Chat").on_press(move||menu.select(Item::Chat)),
        button("Bookmarks").on_press(move||menu.select(Item::Bookmarks)),
        text(move||format!("{:?}",menu.selected())),
        pages,
    }
}
fn id(ui: &Ui, title: &str) -> ViewId {
    ui.renderer().buttons(title).last().unwrap()
}
fn hit(ui: &mut Ui, title: &str) {
    let button = id(ui, title);
    assert!(ui.press(button), "{title}")
}
fn page(ui: &Ui, id: ViewId) -> Option<PageState> {
    let control = ui.renderer().controls().iter().find(|c| c.id == id)?;
    control
        .hooks
        .iter()
        .find_map(|h| h.get::<PageState>())
        .cloned()
}
fn ancestors(ui: &Ui, id: ViewId) -> Vec<ViewId> {
    let parent = |id| {
        let control = ui.renderer().controls().iter().find(|c| c.id == id);
        control.and_then(|c| c.parent)
    };
    std::iter::successors(parent(id), |&id| parent(id)).collect()
}
/// The innermost page on screen. A tab shell is the page around it.
fn current(ui: &Ui) -> (ViewId, PageState) {
    let hidden = |id: ViewId| page(ui, id).is_some_and(|p| !p.visible);
    let shown = ui
        .renderer()
        .controls()
        .iter()
        .filter_map(|c| Some((c.id, page(ui, c.id)?)))
        .filter(|(id, p)| p.visible && !ancestors(ui, *id).into_iter().any(hidden))
        .collect::<Vec<_>>();
    let mut active = shown.iter().filter(|(id, _)| {
        !shown
            .iter()
            .any(|(other, _)| ancestors(ui, *other).contains(id))
    });
    let result = active.next().unwrap().clone();
    assert!(active.next().is_none());
    result
}
fn fixture() -> (Ui, Rc<Record>) {
    let mut ui = Runtime::new(TestRenderer::default());
    let log = Rc::new(Record::default());
    ui.mount(shell(log.clone()));
    (ui, log)
}

#[test]
fn switching_tabs_is_lazy_and_does_not_make_a_previous_tab_a_back_destination() {
    let (mut ui, log) = fixture();
    let menu = log.menu.get().unwrap();
    assert_eq!(log.opens.get(), 1);
    assert_eq!(menu.selected(), Item::Bookmarks);
    assert!(!menu.try_select(Item::Missing));
    let first = current(&ui).0;
    hit(&mut ui, "Diary");
    let (home, state) = current(&ui);
    assert_ne!(first, home);
    assert!(state.previous.is_none());
    assert!(!ui.press(home));
    assert!(!log.diary.borrow().as_ref().unwrap().back().send());
    assert_eq!(menu.selected(), Item::Diary);
    assert_eq!(log.opens.get(), 2);
    assert!(ui.renderer().labels().contains(&"Diary"));
    assert!(!ui.press(id(&ui, "bookmarks entry")));
    assert!(menu.try_select(Item::Bookmarks));
    ui.flush();
    assert_eq!(current(&ui).0, first);
    assert!(!menu.try_select(Item::Bookmarks));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
    assert!(!menu.try_select(Item::Chat));
}

#[test]
fn independent_history_and_state_survive_without_a_rebuild_and_late_events_are_ignored() {
    let (mut ui, log) = fixture();
    hit(&mut ui, "Diary");
    let home = current(&ui).0;
    hit(&mut ui, "open");
    let (leaf, info) = current(&ui);
    assert_eq!(info.previous, Some(home));
    hit(&mut ui, "inc");
    let inc = id(&ui, "inc");
    assert!(!ui.press(id(&ui, "open")));
    let detail = log.detail.borrow().clone().unwrap();
    assert!(detail.can_go_back());
    hit(&mut ui, "Chat");
    assert!(!ui.press(inc));
    assert!(!ui.press(leaf));
    assert!(!detail.push(more()).send());
    assert!(!detail.back().send());
    hit(&mut ui, "chat entry");
    let chat = current(&ui).0;
    ui.renderer_mut().take_changes();
    for _ in 0..128 {
        hit(&mut ui, "Diary");
        assert_eq!(current(&ui).0, leaf);
        hit(&mut ui, "Chat");
        assert_eq!(current(&ui).0, chat);
    }
    assert!(
        !ui.renderer_mut()
            .take_changes()
            .iter()
            .any(|c| matches!(c, Change::Create(..) | Change::Remove(_)))
    );
    hit(&mut ui, "Diary");
    assert_eq!(current(&ui).0, leaf);
    assert_eq!(log.opens.get(), 3);
    assert!(ui.renderer().labels().contains(&"detail 1"));
    hit(&mut ui, "finish");
    assert_eq!(current(&ui).0, home);
    assert_eq!(&*log.results.borrow(), &[Some(1)]);
    assert!(!detail.push(more()).send());
    assert!(!ui.press(leaf));
    hit(&mut ui, "Chat");
    assert_eq!(current(&ui).0, chat);
    assert!(ui.press(chat));
    assert!(!ui.press(chat));
    assert!(current(&ui).1.previous.is_none());
    assert_eq!(log.closed.get(), 1);
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn nested_push_replace_and_reset_return_to_the_correct_page() {
    let (mut ui, log) = fixture();
    hit(&mut ui, "Diary");
    let home = current(&ui).0;
    hit(&mut ui, "open");
    let detail = current(&ui).0;
    hit(&mut ui, "more");
    hit(&mut ui, "second back");
    assert_eq!(current(&ui).0, detail);
    hit(&mut ui, "replace");
    assert_eq!(current(&ui).1.previous, Some(home));
    assert_eq!(log.closed.get(), 1);
    assert_eq!(&*log.results.borrow(), &[None]);
    hit(&mut ui, "back from replacement");
    assert_eq!(current(&ui).0, home);
    hit(&mut ui, "open");
    hit(&mut ui, "reset");
    assert_eq!(log.closed.get(), 2);
    assert_eq!(&*log.results.borrow(), &[None, None]);
    let root = current(&ui);
    assert!(root.1.previous.is_none());
    hit(&mut ui, "leave reset");
    assert_eq!(current(&ui).0, root.0);
    assert!(!ui.press(home));
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}
#[test]
fn sheet_blocks_switching_and_losing_a_tab_cancels_its_input() {
    use rust_native::Kind;
    let (mut ui, log) = fixture();
    hit(&mut ui, "Diary");
    hit(&mut ui, "open");
    let detail = current(&ui).0;
    hit(&mut ui, "modal");
    assert!(!ui.press(detail));
    assert!(!log.menu.get().unwrap().try_select(Item::Chat));
    assert!(ui.dismiss(ui.active_presentation().unwrap()));
    let target = ui
        .renderer()
        .controls()
        .iter()
        .find(|c| {
            c.hooks
                .iter()
                .any(|h| h.get::<rnkit_gesture::PointerTarget>().is_some())
        })
        .unwrap()
        .id;
    let field = ui
        .renderer()
        .controls()
        .iter()
        .find(|c| matches!(c.kind, Kind::TextField(_)))
        .unwrap()
        .id;
    let p = |phase, x| PointerEvent::new(1, Touch, phase, x, 0., x as f64);
    assert!(ui.pointer(target, p(PointerPhase::Down, 0.)));
    assert!(ui.pointer(target, p(PointerPhase::Move, 22.)));
    hit(&mut ui, "Chat");
    assert_eq!(log.cancels.get(), 1);
    assert!(!ui.pointer(target, p(PointerPhase::Up, 31.)));
    assert!(!ui.edit(field, rust_native::Edit::Commit("hidden".into())));
    hit(&mut ui, "Diary");
    assert!(!ui.pointer(target, p(PointerPhase::Up, 31.)));
    assert!(ui.press(detail));
    assert_eq!(log.cancels.get(), 1);
}

#[test]
fn host_replacement_restores_only_the_visible_page_and_its_exact_back_target() {
    let ports = Connections::default();
    let record = Rc::new(Record::default());
    let (key, commands) = ports.open(navigation_stack(diary(record)));
    let home = commands
        .iter()
        .find(|c| matches!(c,Command::Configure(_,h) if h.get::<PageState>().is_some()))
        .unwrap()
        .id();
    let open = commands
        .iter()
        .find(|c| matches!(c,Command::Text(_,s) if &**s=="open"))
        .unwrap()
        .id();
    let pushed = ports.press(key, open).unwrap();
    let page=pushed.iter().find(|c|matches!(c,Command::Configure(_,h) if h.get::<PageState>().is_some_and(|s|s.visible))).unwrap().id();
    let (next, replay) = ports.reconnect(key).unwrap();
    let visible=replay.iter().filter(|c|matches!(c,Command::Configure(_,h) if h.get::<PageState>().is_some_and(|s|s.visible))).map(Command::id).collect::<Vec<_>>();
    assert_eq!(visible, [page]);
    assert!(ports.press(key, page).is_none());
    let pop = ports.press(next, page).unwrap();
    assert!(pop.iter().any(|c|matches!(c,Command::Configure(id,h) if *id==home&&h.get::<PageState>().is_some_and(|s|s.visible))));
    assert!(ports.close(next));
}

#[screen]
fn link() -> impl View {
    let push = navigation();
    button("inner push").on_press(move || push.push(more()).title("Inside"))
}

#[screen]
fn pane() -> impl View {
    let back = navigation();
    col! {
        button("outer pop").on_press(move||back.back()),
        navigation_stack(link()),
    }
}

#[screen]
fn nested_root() -> impl View {
    let nav = navigation();
    let modal = nav.clone();
    let locked = nav.clone();
    col! {
        button("push stack").on_press(move||nav.push(pane()).title("Outside")),
        button("sheet stack").on_press(move||modal.present(sheet(pane()))),
        button("confirm first").on_press(move||locked.push(more()).dismissible(false)),
    }
}

#[screen]
fn nested_shell() -> impl View {
    let pages = tabs().tab(1, nested_root()).tab(2, more());
    let menu = pages.handle();
    col! {
        button("first").on_press(move||menu.select(1)),
        button("other").on_press(move||menu.select(2)),
        pages,
    }
}

fn back_targets(ui: &Ui) -> Vec<(ViewId, PageState)> {
    ui.renderer()
        .controls()
        .iter()
        .filter_map(|c| {
            let s = c.hooks.iter().find_map(|h| h.get::<PageState>())?;
            s.system_back.then(|| (c.id, s.clone()))
        })
        .collect()
}

#[test]
fn native_back_belongs_to_the_top_detail_in_the_selected_branch_only() {
    let mut ui = Ui::new(Default::default());
    ui.mount(nested_shell());
    assert!(!ui.system_back());
    hit(&mut ui, "push stack");
    let outside = back_targets(&ui);
    assert_eq!(outside.len(), 1);
    assert_eq!(outside[0].1.title.as_ref(), "Outside");
    hit(&mut ui, "inner push");
    let inside = back_targets(&ui);
    assert_eq!(inside.len(), 1);
    assert_eq!(inside[0].1.title.as_ref(), "Inside");
    assert!(!ui.press(outside[0].0));
    hit(&mut ui, "other");
    assert!(back_targets(&ui).is_empty());
    assert!(!ui.system_back());
    assert!(!ui.press(inside[0].0));
    hit(&mut ui, "first");
    assert_eq!(back_targets(&ui), inside);
    assert!(ui.system_back());
    assert_eq!(back_targets(&ui), outside);
    assert!(ui.system_back());
    assert!(!ui.system_back());
    hit(&mut ui, "confirm first");
    let locked = current_root_target(&ui);
    assert!(!ui.press(locked));
    assert!(ui.system_back());
    assert_eq!(current_root_target(&ui), locked);
    hit(&mut ui, "second back");
    assert!(!ui.system_back());
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

fn current_root_target(ui: &Ui) -> ViewId {
    back_targets(ui)[0].0
}

#[test]
fn nested_modal_pops_its_inner_stack_before_dismissing() {
    let mut ui = Ui::new(Default::default());
    ui.mount(nested_shell());
    hit(&mut ui, "sheet stack");
    let sheet = ui.active_presentation().unwrap();
    hit(&mut ui, "inner push");
    assert_eq!(back_targets(&ui)[0].1.presentation, Some(sheet));
    assert!(ui.system_back());
    assert_eq!(ui.active_presentation(), Some(sheet));
    assert!(ui.system_back());
    assert_eq!(ui.active_presentation(), None);
    assert!(!ui.system_back());
}

#[test]
fn page_history_owns_its_roots_and_does_not_call_disposed_sources() {
    let (mut ui, log) = fixture();
    hit(&mut ui, "Diary");
    let home = ui.scopes().find(|s| s.name.ends_with("diary")).unwrap().id;
    assert!(!ui.unmount_scope(home));
    hit(&mut ui, "open");
    let leaf = ui.scopes().find(|s| s.name.ends_with("detail")).unwrap().id;
    assert!(!ui.unmount_scope(home));
    hit(&mut ui, "Chat");
    assert!(!ui.unmount_scope(leaf));
    hit(&mut ui, "Diary");
    let called = Rc::new(Cell::new(false));
    let flag = called.clone();
    let stale = log.detail.borrow().clone().unwrap();
    assert!(
        stale
            .replace(more())
            .on_result(move |_| flag.set(true))
            .send()
    );
    ui.flush();
    assert!(!stale.can_go_back());
    assert!(ui.system_back());
    assert!(!called.get());
    hit(&mut ui, "open");
    let leaf = ui.scopes().find(|s| s.name.ends_with("detail")).unwrap().id;
    assert!(ui.unmount_scope(leaf));
    assert!(!ui.system_back());
}

// Application paths use the same keyed stacks as ordinary buttons.
#[derive(Default)]
struct LinksRecord {
    tabs: Cell<Option<TabsHandle<Item>>>,
    opens: Cell<usize>,
    releases: Cell<usize>,
    visits: RefCell<Vec<PageVisit>>,
}

#[screen]
fn linked_page(id: u32, log: Rc<LinksRecord>) -> impl View {
    log.opens.set(log.opens.get() + 1);
    on_dispose(move || log.releases.set(log.releases.get() + 1));
    let nav = navigation();
    let counter = state(|| 0_u32);
    col! {
        text(move||format!("entry {id}, {}",counter.get())),
        button("bump detail").on_press(move||counter.set(counter.get()+1)),
        button("close detail").on_press(move|| nav.back())
    }
}

#[screen]
fn linked_diary(log: Rc<LinksRecord>) -> impl View {
    let nav = navigation();
    let count = state(|| 0u32);
    col! {
        text(move||format!("Diary count {}",count.get())),
        button("bump diary").on_press(move|| count.set(count.get()+1)),
        button("open first").on_press(move||nav.push(linked_page(1,log.clone())).path("/diary/1").title("Entry 1")),
    }
}

#[screen]
fn linked_shell(log: Rc<LinksRecord>) -> impl View {
    let resolver = log.clone();
    let pages = tabs()
        .tab_at(Item::Chat, "/chat", replacement())
        .tab_at(Item::Diary, "/diary", linked_diary(log.clone()))
        .tab(Item::Bookmarks, reset_home())
        .on_link(move |path| {
            let value = match path {
                "/diary/1" => 1,
                "/diary/2" => 2,
                "/diary/1/more" => 3,
                "/diary/denied" => return None,
                "/mismatch" => {
                    return Some(
                        route(Item::Diary).page("/diary/1", linked_page(1, resolver.clone())),
                    );
                }
                "/private" => {
                    return Some(
                        route(Item::Bookmarks).page(path, linked_page(1, resolver.clone())),
                    );
                }
                "/unknown" => {
                    return Some(route(Item::Missing).page(path, linked_page(1, resolver.clone())));
                }
                _ => return None,
            };
            let mut target = route(Item::Diary);
            if value == 3 {
                target = target
                    .page("/diary/1", linked_page(1, resolver.clone()))
                    .title("Entry 1");
            }
            Some(
                target
                    .page(path, linked_page(value, resolver.clone()))
                    .title(format!("Entry {value}")),
            )
        });
    let tabs = pages.handle();
    tabs.bind_url("notes", "open");
    log.tabs.set(Some(tabs));
    effect(move || {
        if let Some(visit) = tabs.visit() {
            log.visits.borrow_mut().push(visit);
        }
    });
    col! {
        button("chat tab").on_press(move||tabs.select(Item::Chat)),
        button("diary tab").on_press(move||tabs.select(Item::Diary)),
        pages,
    }
}

#[test]
fn restore_a_cold_nested_path_commits_one_visit_and_only_the_leaf_handles_back() {
    let mut ui = Ui::new(Default::default());
    let log = Rc::new(LinksRecord::default());
    ui.mount(linked_shell(log.clone()));
    let tabs = log.tabs.get().unwrap();
    let chat = current(&ui).0;
    assert_eq!(tabs.visit().unwrap().path.as_ref(), "/chat");
    let before = log.visits.borrow().len();
    assert!(tabs.restore_path("/diary/1/more"));
    assert!(!tabs.try_select(Item::Diary), "one action per batch");
    ui.flush();
    let leaf = current(&ui);
    assert_eq!(leaf.1.title.as_ref(), "Entry 3");
    let detail = leaf.1.previous.unwrap();
    assert_eq!(tabs.selected(), Item::Diary);
    assert_eq!(log.opens.get(), 2);
    assert_eq!(log.visits.borrow().len(), before + 1);
    assert_eq!(tabs.visit().unwrap().kind, VisitKind::Restore);
    assert_eq!(tabs.visit().unwrap().path.as_ref(), "/diary/1/more");
    assert!(!ui.press(chat));
    assert!(!ui.press(detail));
    assert!(tabs.open_path("/diary/1/more"));
    ui.flush();
    assert_eq!(current(&ui).0, leaf.0);
    assert_eq!(log.opens.get(), 2);
    hit(&mut ui, "chat tab");
    assert_eq!(current(&ui).0, chat);
    assert!(!ui.system_back());
    assert_eq!(tabs.visit().unwrap().kind, VisitKind::Tab);
    hit(&mut ui, "diary tab");
    assert_eq!(current(&ui).0, leaf.0);
    assert!(ui.system_back());
    assert_eq!(current(&ui).0, detail);
    assert_eq!(tabs.visit().unwrap().path.as_ref(), "/diary/1");
    assert_eq!(tabs.visit().unwrap().kind, VisitKind::Back);
    assert!(ui.system_back());
    assert_eq!(tabs.visit().unwrap().path.as_ref(), "/diary");
    assert!(!ui.system_back());
    assert_eq!(log.releases.get(), 2);
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
    assert_eq!(tabs.visit(), None);
    assert!(!tabs.open_path("/diary/1"));
    assert_eq!(Rc::strong_count(&log), 1);
}

#[test]
fn route_resolution_rejects_unknown_paths_and_reuses_existing_native_pages() {
    let mut ui = Ui::new(Default::default());
    let log = Rc::new(LinksRecord::default());
    ui.mount(linked_shell(log.clone()));
    let tabs = log.tabs.get().unwrap();
    let home = current(&ui).0;
    for path in [
        "/diary/denied",
        "/mismatch",
        "/unknown",
        "/private",
        "/diary/03",
        "//diary/1",
        "/diary/%2e%2e",
        "/diary/1?wrong",
    ] {
        assert!(!tabs.open_path(path), "{path}");
        ui.flush();
        assert_eq!(current(&ui).0, home);
        assert_eq!(log.opens.get(), 0);
    }
    assert!(tabs.open_path("/diary"));
    ui.flush();
    let diary = current(&ui).0;
    hit(&mut ui, "bump diary");
    hit(&mut ui, "open first");
    let detail = current(&ui).0;
    assert_eq!(tabs.visit().unwrap().path.as_ref(), "/diary/1");
    assert_eq!(tabs.visit().unwrap().kind, VisitKind::Push);
    hit(&mut ui, "bump detail");
    assert!(tabs.open_path("/diary/1/more"));
    ui.flush();
    assert_eq!(current(&ui).1.previous, Some(detail));
    assert!(tabs.restore_path("/diary/1"));
    ui.flush();
    assert_eq!(current(&ui).0, detail);
    assert!(ui.renderer().labels().contains(&"entry 1, 1"));
    assert_eq!(log.releases.get(), 1);
    assert!(tabs.restore_path("/diary/2"));
    ui.flush();
    assert_eq!(current(&ui).1.previous, Some(diary));
    assert_eq!(log.releases.get(), 2);
    assert!(tabs.restore_path("/diary"));
    ui.flush();
    assert_eq!(current(&ui).0, diary);
    assert!(ui.renderer().labels().contains(&"Diary count 1"));
    assert_eq!(log.releases.get(), 3);
    assert!(!ui.system_back());
    assert!(tabs.try_select(Item::Bookmarks));
    ui.flush();
    assert!(tabs.visit().is_none());
    ui.unmount();
}

#[test]
fn the_same_path_in_two_windows_has_independent_state() {
    let mut a = Ui::new(Default::default());
    let mut b = Ui::new(Default::default());
    let first = Rc::new(LinksRecord::default());
    let second = Rc::new(LinksRecord::default());
    a.mount(linked_shell(first.clone()));
    b.mount(linked_shell(second.clone()));
    let one = first.tabs.get().unwrap();
    let two = second.tabs.get().unwrap();
    assert!(one.open_path("/diary/1"));
    assert!(two.open_path("/diary/1"));
    a.flush();
    b.flush();
    hit(&mut a, "bump detail");
    assert!(a.renderer().labels().contains(&"entry 1, 1"));
    assert!(b.renderer().labels().contains(&"entry 1, 0"));
    assert!(a.system_back());
    assert_eq!(one.visit().unwrap().path.as_ref(), "/diary");
    assert_eq!(two.visit().unwrap().path.as_ref(), "/diary/1");
    a.unmount();
    assert!(b.system_back());
    b.unmount();
}

#[test]
fn external_urls_are_scoped_to_one_window_and_checked_before_opening() {
    let ports = Connections::default();
    let first = Rc::new(LinksRecord::default());
    let second = Rc::new(LinksRecord::default());
    let (a, _) = ports.open(linked_shell(first.clone()));
    let (b, _) = ports.open(linked_shell(second.clone()));
    let one = first.tabs.get().unwrap();
    let two = second.tabs.get().unwrap();
    for input in [
        "wrong://open/diary/1",
        "notes://another/diary/1",
        "notes://open/diary/denied",
        "notes://open/diary%2F1",
    ] {
        let (handled, commands) = ports.open_url(a, input).unwrap();
        assert!(!handled && commands.is_empty());
    }
    let link = "notes://open/diary/1/more";
    let (handled, commands) = ports.open_url(a, link).unwrap();
    assert!(handled && !commands.is_empty());
    assert_eq!(&*one.visit().unwrap().path, "/diary/1/more");
    assert_eq!(&*two.visit().unwrap().path, "/chat");
    let (handled, commands) = ports.open_url(a, link).unwrap();
    assert!(handled && commands.is_empty());
    assert_eq!(first.opens.get(), 2);
    assert!(ports.system_back(a).is_some());
    let (restored, _) = ports.reconnect(a).unwrap();
    assert_ne!(restored, a);
    assert_eq!(&*one.visit().unwrap().path, "/diary/1");
    assert!(ports.open_url(a, link).is_none());
    assert_eq!(first.opens.get(), 2);
    ports.close(restored);
    assert!(ports.open_url(a, link).is_none());
    assert!(ports.open_url(b, link).unwrap().0);
    ports.close(b);
    assert_eq!(first.releases.get(), 2);
    assert_eq!(second.releases.get(), 2);
    assert_eq!(Rc::strong_count(&first), 1);
    assert_eq!(Rc::strong_count(&second), 1);
}

#[screen]
fn receiving_page(key: u8, attempts: Rc<RefCell<Vec<u8>>>) -> impl View {
    on_open_url(move |url| {
        attempts.borrow_mut().push(key);
        url == "notes://open/accepted"
    });
    text("Listening")
}

#[screen]
fn scoped_links(attempts: Rc<RefCell<Vec<u8>>>) -> impl View {
    let outer = attempts.clone();
    on_open_url(move |_| {
        outer.borrow_mut().push(0);
        true
    });
    let pages = tabs()
        .tab(1, receiving_page(1, attempts.clone()))
        .tab(2, receiving_page(2, attempts));
    let tabs = pages.handle();
    col! {
        button("Next").on_press(move || tabs.select(2)),
        button("First").on_press(move || tabs.select(1)),
        pages,
    }
}

#[test]
fn handlers_skip_hidden_tabs_and_fall_through_to_a_visible_parent() {
    let mut ui = Ui::new(Default::default());
    let attempts = Rc::new(RefCell::new(Vec::new()));
    ui.mount(scoped_links(attempts.clone()));
    assert!(ui.open_url("notes://open/accepted"));
    hit(&mut ui, "Next");
    assert!(ui.open_url("notes://open/parent"));
    hit(&mut ui, "First");
    assert!(ui.open_url("notes://open/accepted"));
    assert_eq!(*attempts.borrow(), [1, 2, 0, 1]);
    ui.unmount();
    assert!(!ui.open_url("notes://open/parent"));
    assert_eq!(Rc::strong_count(&attempts), 1);
}

#[component]
fn wide_panel() -> impl View {
    text("chapter").test_id("chapter").fill()
}

#[screen]
fn stretched() -> impl View {
    wide_panel()
}

#[test]
fn a_page_fills_its_slot_and_the_screen_keeps_its_own_size() {
    use rust_native::Kind;
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(tabs().tab(1, stretched()).dimensions(284, 376));
    let (id, page) = current(&ui);
    let control = |id| {
        ui.renderer()
            .controls()
            .iter()
            .find(|c| c.id == id)
            .unwrap()
    };
    let deck = control(page.container);
    assert_eq!(deck.kind, Kind::Overlay);
    assert!(deck.layout.fixed_width && deck.layout.fixed_height);
    let layer = control(id);
    assert_eq!(layer.parent, Some(page.container));
    assert_eq!(layer.kind, Kind::Overlay);
    assert_eq!(layer.layout.placement, Some(Alignment::Center));
    assert!(layer.layout.fill_width && layer.layout.fill_height);
    let chapter = ui.renderer().with_test_id("chapter").next().unwrap();
    assert_eq!(chapter.parent, Some(id));
    assert_eq!(chapter.layout.placement, Some(Alignment::Center));
    assert!(chapter.layout.fill_width && chapter.layout.fill_height);

    let (ui, _) = fixture();
    let (id, _) = current(&ui);
    let home = ui
        .renderer()
        .controls()
        .iter()
        .find(|control| control.parent == Some(id))
        .unwrap();
    assert_eq!(home.layout.placement, Some(Alignment::Center));
    assert!(!home.layout.fill_width && !home.layout.fill_height);
}

#[screen]
fn shared_bars(record: Rc<Record>, animate: bool) -> impl View {
    let pages = tabs()
        .tab(Item::Diary, diary(record.clone()))
        .tab(Item::Chat, tab("chat entry", record.clone()));
    record.menu.set(Some(pages.handle()));
    tab_scaffold(pages, |key| {
        let label = if *key == Item::Diary {
            "Journal"
        } else {
            "Inbox"
        };
        TabItem::new(label, label, BarIcon::new("icon.png", "book"))
    })
    .animated(animate)
    .fixed_header(true)
    .haptics(true)
    .shell(true)
    .content_width(|| 344)
}

fn has_transition(ui: &mut Ui, deck: ViewId) -> bool {
    ui.renderer_mut().take_changes().iter().any(|change| {
        matches!(change, Change::Configure(id, hook) if *id == deck &&
            hook.get::<rnkit_renderer::PageSwitch>().is_some())
    })
}

#[test]
fn stacks_animate_push_and_back_by_default_but_never_mount() {
    for enabled in [true, false] {
        let mut ui = Runtime::new(TestRenderer::default());
        let stack = navigation_stack(diary(Rc::new(Record::default())));
        ui.mount(if enabled {
            stack
        } else {
            stack.animated(false)
        });
        let deck = current(&ui).1.container;
        assert!(!has_transition(&mut ui, deck));
        hit(&mut ui, "open");
        assert_eq!(has_transition(&mut ui, deck), enabled);
        assert!(ui.system_back());
        assert_eq!(has_transition(&mut ui, deck), enabled);
    }
}

#[test]
fn scaffold_respects_animation_opt_out_on_the_underlying_tabs() {
    #[screen]
    fn shell_without_motion() -> impl View {
        let pages = tabs()
            .tab(Item::Diary, diary(Rc::new(Record::default())))
            .animated(false);
        tab_scaffold(pages, |_| {
            TabItem::new("Diary", "Diary", BarIcon::new("icon.png", "book"))
        })
    }
    let mut ui = Runtime::new(TestRenderer::default());
    ui.mount(shell_without_motion());
    let deck = current(&ui).1.container;
    hit(&mut ui, "open");
    assert!(!has_transition(&mut ui, deck));
}

#[test]
fn shared_bars_keep_each_stack_and_only_animate_committed_visits() {
    for (animate, reduced) in [(false, false), (true, true), (true, false)] {
        let mut ui = Runtime::new(TestRenderer::default());
        let record = Rc::new(Record::default());
        ui.mount_in(
            shared_bars(record.clone(), animate),
            Some(rust_native::WindowSource::new(move |send| {
                send(rust_native::WindowMetrics {
                    reduce_motion: reduced,
                    ..Default::default()
                });
            })),
        );
        let menu = record.menu.get().unwrap();
        // Shell routing moves only the page next to the bars.
        let deck = current(&ui).1.container;
        assert!(!has_transition(&mut ui, deck));
        assert!(!menu.can_go_back());
        hit(&mut ui, "open");
        assert!(menu.can_go_back());
        let detail = current(&ui).0;
        let stale = menu.back_action().unwrap();
        assert_eq!(has_transition(&mut ui, deck), animate && !reduced);
        hit(&mut ui, "Inbox");
        assert!(!menu.can_go_back());
        assert_eq!(has_transition(&mut ui, deck), animate && !reduced);
        let inbox = current(&ui).0;
        stale();
        ui.flush();
        assert_eq!(current(&ui).0, inbox);
        hit(&mut ui, "Inbox");
        assert!(!has_transition(&mut ui, deck));
        hit(&mut ui, "Journal");
        assert_eq!(current(&ui).0, detail);
        has_transition(&mut ui, deck);
        hit(&mut ui, "Back");
        assert_eq!(has_transition(&mut ui, deck), animate && !reduced);
        assert!(menu.detail_title().is_none());
        ui.unmount();
        assert_eq!(ui.live_counts(), LiveCounts::default());
    }
}

#[screen]
fn page_choices() -> impl View {
    let nav = navigation();
    let (inside, above) = (nav.clone(), nav.clone());
    col! {
        text("home"),
        button("default").on_press(move || nav.push(more()).title("Default")),
        button("inside").on_press(move || inside.push(more()).title("Inside").shell(true)),
        button("above").on_press(move || above.push(more()).title("Above").shell(false)),
    }
}

#[screen]
fn choices(shell: bool) -> impl View {
    let pages = tabs().tab(Item::Diary, page_choices());
    tab_scaffold(pages, |_| {
        TabItem::new("Journal", "Journal", BarIcon::new("icon.png", "book"))
    })
    .shell(shell)
}

fn on_screen(ui: &Ui, label: &str) -> bool {
    let controls = ui.renderer().controls().iter();
    controls.filter(|c| c.text == label).any(|c| {
        !ancestors(ui, c.id)
            .into_iter()
            .any(|id| page(ui, id).is_some_and(|p| !p.visible))
    })
}

#[test]
fn a_detail_covers_the_tab_bar_unless_shell_routing_is_chosen() {
    for (scaffold, press, shell) in [
        (false, "default", false),
        (true, "default", true),
        (false, "inside", true),
        (true, "above", false),
    ] {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(choices(scaffold));
        assert!(on_screen(&ui, "home"));
        let bar = id(&ui, "Journal");
        hit(&mut ui, press);
        assert!(!on_screen(&ui, "home"));
        assert_eq!(on_screen(&ui, "Journal"), shell, "{scaffold} {press}");
        assert!(ui.system_back());
        assert!(on_screen(&ui, "home") && on_screen(&ui, "Journal"));
        // The bar was only covered. It keeps its native controls.
        assert_eq!(id(&ui, "Journal"), bar);
        ui.unmount();
        assert_eq!(ui.live_counts(), LiveCounts::default());
    }
}

#[screen]
fn opener() -> impl View {
    let nav = navigation();
    let (up, still) = (nav.clone(), nav.clone());
    col! {
        button("default").on_press(move || nav.push(more())),
        button("up").on_press(move || up.push(more()).transition(Transition::slide_up())),
        button("still").on_press(move || still.push(more()).transition(Transition::none())),
    }
}

#[test]
fn a_detail_closes_with_the_transition_it_opened_with() {
    let played = |ui: &mut Ui| {
        ui.renderer_mut().take_changes().iter().find_map(|change| {
            let Change::Configure(_, hook) = change else {
                return None;
            };
            hook.get::<rnkit_renderer::PageSwitch>().copied()
        })
    };
    for (press, expected) in [
        ("default", Some(Transition::fade())),
        ("up", Some(Transition::slide_up())),
        ("still", None),
    ] {
        let mut ui = Runtime::new(TestRenderer::default());
        ui.mount(navigation_stack(opener()).transition(Transition::fade()));
        assert!(played(&mut ui).is_none());
        hit(&mut ui, press);
        let open = played(&mut ui);
        assert_eq!(open.map(|v| v.transition), expected, "{press}");
        assert!(ui.system_back());
        let close = played(&mut ui);
        assert_eq!(close.map(|v| v.transition), expected, "{press}");
        assert!(close.is_none_or(|v| v.kind == rust_native::VisitKind::Back));
    }
}
