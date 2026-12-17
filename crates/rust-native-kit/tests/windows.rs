use rnkit_test::TestRenderer;
use rust_native::{LiveCounts, Runtime, WindowLease, WindowRequest, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

type Ui = Runtime<TestRenderer>;

fn click(ui: &mut Ui, label: &str) {
    let id = ui.renderer().buttons(label).next().unwrap();
    assert!(ui.press(id), "{label}");
}

#[derive(Default)]
struct Capture {
    source: RefCell<Option<Navigator>>,
    owner: RefCell<Option<Updater>>,
    handle: RefCell<Option<WindowHandle>>,
    error: Cell<Option<WindowError>>,
    mounted: Cell<usize>,
    closed: Cell<usize>,
}

#[screen]
fn child(capture: Rc<Capture>) -> impl View {
    capture.mounted.set(capture.mounted.get() + 1);
    on_dispose(move || capture.closed.set(capture.closed.get() + 1));
    let counter = state(|| 0u32);
    col! {
        text(move || format!("child {}", counter.get())),
        button("count").on_press(move || counter.inc()),
    }
}

#[component]
fn open_button(capture: Rc<Capture>) -> impl View {
    capture.source.replace(Some(navigation()));
    capture.owner.replace(Some(updater()));
    button("new").on_press(move || {
        match open_window(child(capture.clone()))
            .title("사진")
            .size(480, 360)
            .send()
        {
            Ok(handle) => {
                capture.handle.replace(Some(handle));
            }
            Err(error) => capture.error.set(Some(error)),
        }
    })
}

#[screen]
fn front(capture: Rc<Capture>) -> impl View {
    open_button(capture)
}

#[screen]
fn archive() -> impl View {
    text("archive")
}

#[screen]
fn home(capture: Rc<Capture>) -> impl View {
    let counter = state(|| 0u32);
    let pages = tabs().tab(0, front(capture.clone())).tab(1, archive());
    let menu = pages.handle();
    col! {
        text(move || format!("home {}", counter.get())),
        button("count").on_press(move || counter.inc()),
        button("hide").on_press(move || menu.select(1)),
        button("show").on_press(move || menu.select(0)),
        button("open action").on_press(move || open_window(child(capture.clone())).title("사진").size(480,360)),
        pages,
    }
}

#[test]
fn fresh_windows_retain_their_own_state_and_stale_handles_are_inert() {
    let record = Rc::new(Capture::default());
    let children = Rc::new(RefCell::new(Vec::new()));
    let opened = children.clone();
    let mut ui = Ui::new(TestRenderer::default());
    ui.set_window_opener(move |request: WindowRequest| {
        assert_eq!(request.title.as_deref(), Some("사진"));
        assert_eq!(request.size, Some((480, 360)));
        let mut child = Ui::new(TestRenderer::default());
        child.mount(request.content);
        let child = Rc::new(RefCell::new(child));
        let target = Rc::downgrade(&child);
        let lease = WindowLease::new(
            || true,
            move || {
                let Some(child) = target.upgrade() else {
                    return false;
                };
                child.borrow_mut().unmount();
                true
            },
        );
        let handle = lease.handle();
        opened.borrow_mut().push((child, lease));
        Ok(handle)
    });
    ui.mount(home(record.clone()));
    click(&mut ui, "count");
    click(&mut ui, "new");
    click(&mut ui, "open action");
    assert_eq!(record.mounted.get(), 2);
    let first = children.borrow()[0].0.clone();
    let second = children.borrow()[1].0.clone();
    click(&mut first.borrow_mut(), "count");
    assert_ne!(ui.window(), first.borrow().window());
    assert_ne!(first.borrow().window(), second.borrow().window());
    assert_eq!(ui.renderer().labels(), ["home 1"]);
    assert_eq!(first.borrow().renderer().labels(), ["child 1"]);
    assert_eq!(second.borrow().renderer().labels(), ["child 0"]);
    ui.unmount();
    assert_eq!(ui.live_counts(), LiveCounts::default());
    let handle = record.handle.take().unwrap();
    assert!(handle.is_open() && handle.focus());
    assert!(handle.close());
    drop(children.borrow_mut().remove(0));
    assert_eq!(first.borrow().live_counts(), LiveCounts::default());
    assert_eq!(record.closed.get(), 1);
    assert!(!handle.is_open() && !handle.close() && !handle.focus());
    click(&mut second.borrow_mut(), "count");
    assert_eq!(second.borrow().renderer().labels(), ["child 1"]);
    second.borrow_mut().unmount();
    assert_eq!(record.closed.get(), 2);
}

#[test]
fn unsupported_and_denied_windows_never_build_the_screen() {
    let record = Rc::new(Capture::default());
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(home(record.clone()));
    click(&mut ui, "new");
    assert_eq!(record.error.take(), Some(WindowError::Unsupported));
    ui.unmount();
    ui.set_window_opener(|_| Err(WindowError::Denied));
    ui.mount(home(record.clone()));
    click(&mut ui, "new");
    assert_eq!(record.error.take(), Some(WindowError::Denied));
    let source = record.source.take().unwrap();
    for request in [
        source.open_window(child(record.clone())).size(0, 1),
        source.open_window(child(record.clone())).min_size(1, 0),
        source.open_window(child(record.clone())).max_size(0, 1024),
        source
            .open_window(child(record.clone()))
            .min_size(500, 300)
            .max_size(499, 600),
        source
            .open_window(child(record.clone()))
            .size(640, 500)
            .max_size(900, 499),
        source
            .open_window(child(record.clone()))
            .size(400, 500)
            .min_size(401, 200),
        source.open_window(child(record.clone())).title("a\0b"),
    ] {
        assert_eq!(request.send().unwrap_err(), WindowError::InvalidOptions);
    }
    assert_eq!(record.mounted.get(), 0);
}

#[test]
fn window_limits_reach_the_host_before_mounting_content() {
    let record = Rc::new(Capture::default());
    let mut ui = Ui::new(TestRenderer::default());
    ui.set_window_opener(|request| {
        let options = request.options();
        assert_eq!(options.size, Some((640, 480)));
        assert_eq!(options.min_size, Some((640, 320)));
        assert_eq!(options.max_size, Some((960, 480)));
        assert!(!options.resizable);
        Err(WindowError::Denied)
    });
    ui.mount(home(record.clone()));
    let request = record
        .source
        .take()
        .unwrap()
        .open_window(child(record.clone()))
        .resizable(false)
        .max_size(960, 480)
        .size(640, 480)
        .min_size(640, 320);
    assert_eq!(request.send().unwrap_err(), WindowError::Denied);
    assert_eq!(record.mounted.get(), 0);
}

#[test]
fn a_hidden_or_disposed_origin_cannot_create_an_independent_window() {
    let record = Rc::new(Capture::default());
    let mut ui = Ui::new(TestRenderer::default());
    ui.set_window_opener(|_| Err(WindowError::Denied));
    ui.mount(home(record.clone()));
    let nav = record.source.take().unwrap();
    let owner = record.owner.take().unwrap();
    let open = || nav.open_window(text("late")).send().unwrap_err();
    assert_eq!(open(), WindowError::Denied);
    let pending = owner.run(|| open_window(text("pending"))).unwrap();
    click(&mut ui, "hide");
    assert_eq!(open(), WindowError::Inactive);
    assert_eq!(pending.send().unwrap_err(), WindowError::Inactive);
    assert_eq!(
        owner.run(|| open_window(text("hidden")).send().unwrap_err()),
        Some(WindowError::Inactive)
    );
    click(&mut ui, "show");
    assert_eq!(open(), WindowError::Denied);
    ui.mount(home(record));
    assert_eq!(open(), WindowError::Inactive);
    assert_eq!(
        open_window(text("outside")).send().unwrap_err(),
        WindowError::Inactive
    );
}

#[screen]
fn rows(record: Rc<Capture>) -> impl View {
    list(0..10_u64)
        .key(|i| *i)
        .row_height(48)
        .render(move |_| open_button(record.clone()))
}

#[screen]
fn grouped(record: Rc<Capture>) -> impl View {
    let pages = tabs().tab(0, rows(record)).tab(1, archive());
    let menu = pages.handle();
    col! {
        button("hide").on_press(move || menu.select(1)),
        button("show").on_press(move || menu.select(0)),
        pages,
    }
}

#[test]
fn recycled_cells_must_check_both_their_page_and_their_own_lifetime() {
    use rnkit_list::{Source, bind_row, unbind_row};
    let record = Rc::new(Capture::default());
    let mut ui = Ui::new(TestRenderer::default());
    ui.set_window_opener(|_| Err(WindowError::Denied));
    ui.mount(grouped(record.clone()));
    let mount = ui
        .renderer()
        .controls()
        .iter()
        .find_map(|control| {
            let rust_native::Kind::Native(hook) = &control.kind else {
                return None;
            };
            hook.get::<Source>().map(Source::mount)
        })
        .expect("mounted list");
    let slot = bind_row(mount.token(), 0, |row| {
        let mut cell = Ui::new(TestRenderer::default());
        cell.mount(row);
        click(&mut cell, "new");
        Some(Box::new(move || cell.unmount()))
    });
    assert_ne!(slot, 0);
    assert_eq!(record.error.take(), Some(WindowError::Denied));
    let nav = record.source.take().unwrap();
    let open = || nav.open_window(text("late")).send().unwrap_err();
    click(&mut ui, "hide");
    assert_eq!(open(), WindowError::Inactive);
    click(&mut ui, "show");
    assert_eq!(open(), WindowError::Denied);
    unbind_row(mount.token(), slot);
    assert_eq!(open(), WindowError::Inactive);
}
