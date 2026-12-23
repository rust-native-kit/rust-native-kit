use rnkit_test::TestRenderer;
use rust_native::{
    Command, Connections, Kind, LiveCounts, PresentationStyle, Runtime, encode, prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    future::{Future, IntoFuture},
    rc::Rc,
    task::{Context, Poll, Waker},
};

#[screen(result=u32)]
fn choose() -> impl View {
    let nav = navigation();
    let cancel = nav.clone();
    let nested = nav.clone();
    col! {
        button("choose").on_press(move||nav.finish(27)),
        button("close").on_press(move||cancel.back()),
        button("nested").on_press(move||nested.present(sheet(choose()).title("Inner"))),
    }
}

type Saved = Rc<RefCell<Option<Navigator>>>;
#[screen]
fn page(saved: Saved, calls: Rc<Cell<usize>>) -> impl View {
    let nav = navigation();
    saved.replace(Some(nav.clone()));
    let result = state(|| 0u32);
    col! {
        button("open").on_press(move||{
            let count=calls.clone();
            nav.present(modal(choose()).title("제목")).on_result(move|r|{
                count.set(count.get()+1);
                result.set(r.unwrap_or(19))
            })
        }),
        text(move||result.get().to_string()),
        text_field(),
        slider("height")
    }
}

type Ui = Runtime<TestRenderer>;
fn button_id(ui: &Ui, label: &str) -> rust_native::ViewId {
    ui.renderer().buttons(label).last().unwrap()
}

#[test]
fn previous_controls_are_preserved_and_only_the_front_screen_accepts_events() {
    let saved = Saved::default();
    let calls = Rc::new(Cell::new(0));
    let mut ui = Ui::new(Default::default());
    ui.mount(page(saved.clone(), calls.clone()));
    let baseline = ui.live_counts();
    let open = button_id(&ui, "open");
    let field = ui.renderer().controls()[3].id;
    let level = ui.renderer().controls()[4].id;
    let parent = saved.take().unwrap();
    assert!(!parent.back().send());
    drop(parent.present(choose()));
    ui.flush();
    assert_eq!(ui.live_counts(), baseline);
    assert!(ui.press(open));
    let dialog = ui.active_presentation().unwrap();
    let choose = button_id(&ui, "choose");
    assert!(!ui.press(open));
    assert!(!ui.edit(field, rust_native::Edit::Commit("hidden".into())));
    assert!(!ui.adjust(level, 53));
    assert!(!parent.present(crate::choose()).send());
    let nested = button_id(&ui, "nested");
    assert!(ui.press(nested));
    let child = ui.active_presentation().unwrap();
    assert!(dialog != child);
    assert!(!ui.dismiss(dialog));
    assert!(!ui.press(choose));
    assert!(ui.dismiss(child));
    assert!(!ui.dismiss(child));
    assert_eq!(ui.active_presentation(), Some(dialog));
    assert!(ui.press(choose));
    assert!(!ui.press(choose));
    assert_eq!(calls.get(), 1);
    assert_eq!(ui.renderer().labels(), ["27"]);
    assert_eq!(ui.live_counts(), baseline);
    assert!(ui.press(open));
    let close = button_id(&ui, "close");
    assert!(ui.press(close));
    assert_eq!(calls.get(), 2);
    assert_eq!(ui.renderer().labels(), ["19"]);
    assert_eq!(ui.live_counts(), baseline);
    ui.unmount();
    assert!(!parent.present(crate::choose()).send());
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn one_transition_per_batch_stale_handles_cannot_dismiss_new_destinations() {
    let saved = Saved::default();
    let mut ui = Ui::new(Default::default());
    ui.mount(page(saved.clone(), Rc::default()));
    let nav = saved.take().unwrap();
    ui.batch(|ui| {
        assert!(nav.present(sheet(choose()).dismissible(false)).send());
        assert!(!nav.present(choose()).send());
        assert!(ui.active_presentation().is_none());
    });
    let id = ui.active_presentation().unwrap();
    assert!(!ui.dismiss(id));
    assert!(!ui.press(id));
    let close = button_id(&ui, "close");
    assert!(ui.press(close));
    assert!(nav.present(choose()).send());
    ui.flush();
    assert!(!ui.dismiss(id));
    assert!(!ui.press(close));
    assert!(ui.active_presentation().is_some());
    ui.mount(text("new"));
    assert!(ui.active_presentation().is_none());
    assert!(!nav.present(choose()).send());
}

#[test]
fn completion_future_reports_success_cancel_and_invalid_owner() {
    let saved = Saved::default();
    let mut ui = Ui::new(Default::default());
    ui.mount(page(saved.clone(), Rc::default()));
    let nav = saved.take().unwrap();
    let mut cx = Context::from_waker(Waker::noop());
    let mut first = Box::pin(nav.present(choose()).into_future());
    ui.flush();
    assert!(first.as_mut().poll(&mut cx).is_pending());
    let confirm = button_id(&ui, "choose");
    assert!(ui.press(confirm));
    assert_eq!(first.as_mut().poll(&mut cx), Poll::Ready(Ok(Some(27))));
    let mut cancel = Box::pin(nav.present(choose()).into_future());
    ui.flush();
    assert!(ui.dismiss(ui.active_presentation().unwrap()));
    assert_eq!(cancel.as_mut().poll(&mut cx), Poll::Ready(Ok(None)));
    ui.unmount();
    let mut invalid = Box::pin(nav.present(choose()).into_future());
    assert_eq!(
        invalid.as_mut().poll(&mut cx),
        Poll::Ready(Err(NavigationError::Unavailable))
    );
}

#[test]
fn reconnect_shows_only_after_all_controls_and_rejects_old_dismissals() {
    let ports = Connections::default();
    let calls = Rc::new(Cell::new(0));
    let (key, initial) = ports.open(page(Saved::default(), calls.clone()));
    let open = initial
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::Button, _)))
        .unwrap()
        .id();
    let commands = ports.press(key, open).unwrap();
    let Command::Create(id, 0, Kind::Presentation(spec), _) = commands[0] else {
        panic!()
    };
    assert_eq!(spec.style, PresentationStyle::Modal);
    let packet = encode(&commands);
    assert_eq!((packet[0], packet[9], packet[22]), (15, 21, 5));
    assert_eq!(&packet[packet.len() - 10..], &encode(&[Command::Show(id)]));
    let (next, snapshot) = ports.reconnect(key).unwrap();
    assert_eq!(snapshot.last(), Some(&Command::Show(id)));
    assert!(ports.press(key, id).is_none());
    assert!(ports.press(next, open).is_none());
    let changes = ports.press(next, id).unwrap();
    assert!(changes.contains(&Command::Remove(id)));
    assert!(
        changes
            .iter()
            .any(|op| matches!(op,Command::Text(_,s) if s.as_ref()=="19"))
    );
    assert_eq!(calls.get(), 1);
    assert!(ports.close(next));
}

#[test]
fn repeated_closes_release_child_scopes_and_subscriptions() {
    let mut ui = Ui::new(Default::default());
    let saved = Saved::default();
    ui.mount(page(saved, Rc::default()));
    let baseline = ui.live_counts();
    let open = button_id(&ui, "open");
    for _ in 0..128 {
        assert!(ui.press(open));
        let select = button_id(&ui, "choose");
        assert!(ui.press(select));
        assert_eq!(ui.live_counts(), baseline);
    }
    assert_eq!(ui.take_stats().screen_builds, 129);
}

#[test]
fn callback_can_present_again_and_the_old_native_close_is_ignored() {
    let mut ui = Ui::new(Default::default());
    let saved = Saved::default();
    ui.mount(page(saved.clone(), Rc::default()));
    let nav = saved.take().unwrap();
    let next = nav.clone();
    let count = Rc::new(Cell::new(0));
    let calls = count.clone();
    assert!(
        nav.present(choose())
            .on_result(move |value| {
                assert_eq!(value, Some(27));
                calls.set(calls.get() + 1);
                assert!(next.present(sheet(choose())).send());
            })
            .title("first")
            .send()
    );
    ui.flush();
    let first = ui.active_presentation().unwrap();
    let pick = button_id(&ui, "choose");
    assert!(ui.press(pick));
    let second = ui.active_presentation().unwrap();
    assert_ne!(first, second);
    assert!(!ui.dismiss(first));
    assert!(!ui.press(pick));
    assert!(ui.dismiss(second));
    assert_eq!(count.get(), 1);
    assert!(ui.active_presentation().is_none());
}

#[test]
fn pending_destination_is_cancelled_if_its_owner_leaves_in_the_same_batch() {
    let saved = Saved::default();
    let mut ui = Ui::new(Default::default());
    ui.mount(page(saved.clone(), Rc::default()));
    let nav = saved.take().unwrap();
    let mut cx = Context::from_waker(Waker::noop());
    let mut first = Box::pin(nav.present(choose()).into_future());
    let mut duplicate = Box::pin(nav.present(choose()).into_future());
    assert!(first.as_mut().poll(&mut cx).is_pending());
    assert_eq!(
        duplicate.as_mut().poll(&mut cx),
        Poll::Ready(Err(NavigationError::Unavailable))
    );
    ui.unmount();
    assert_eq!(
        first.as_mut().poll(&mut cx),
        Poll::Ready(Err(NavigationError::Unavailable))
    );
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[screen]
fn configured_dialog() -> impl View {
    let nav = navigation();
    button("open").on_press(move || {
        nav.present(
            sheet(choose())
                .height(320)
                .max_height(SheetHeight::Percent(80))
                .max_width(390)
                .background(Color::rgb(23, 23, 26))
                .radius(26)
                .grabber(true)
                .title("Login")
                .dismissible(false),
        )
    })
}

#[test]
fn sheet_settings_survive_a_reconnect_and_do_not_change_dismissal() {
    let ports = Connections::default();
    let (key, initial) = ports.open(configured_dialog());
    let open = initial
        .iter()
        .find(|op| matches!(op, Command::Create(_, _, Kind::Button, _)))
        .unwrap()
        .id();
    let commands = ports.press(key, open).unwrap();
    let Command::Create(id, 0, Kind::Presentation(spec), _) = commands[0] else {
        panic!()
    };
    assert_eq!(spec.flags(), 2);
    let sheet = spec.sheet_options().unwrap();
    assert_eq!(sheet.height, Some(SheetHeight::Points(320)));
    assert_eq!(sheet.max_height, Some(SheetHeight::Percent(80)));
    assert_eq!(sheet.max_width, Some(390));
    assert_eq!(sheet.background, Some(0xff17171a));
    assert_eq!(sheet.radius, Some(26));
    assert_eq!(sheet.grabber, Some(rnkit_core::SheetGrabber::System));
    let (next, snapshot) = ports.reconnect(key).unwrap();
    assert!(snapshot.contains(&commands[0]));
    assert!(ports.press(next, id).is_none());
    assert!(ports.close(next));
}

#[test]
fn sheet_heights_stay_in_the_available_viewport() {
    use SheetHeight::*;
    assert_eq!(Content.resolve(300, 201), 201);
    assert_eq!(Content.resolve(300, 421), 300);
    assert_eq!(Points(320).resolve(400, 50), 320);
    assert_eq!(Points(320).resolve(200, 500), 200);
    assert_eq!(Percent(60).resolve(501, 360), 301);
    assert_eq!(Percent(120).resolve(500, 200), 500);
    assert_eq!(Percent(0).resolve(500, 200), 5);
    assert_eq!(Points(0).resolve(0, 0), 0);
}

#[screen]
fn opener(seen: Rc<RefCell<Vec<bool>>>) -> impl View {
    let nav = navigation();
    button("open")
        .on_interaction(move |now| seen.borrow_mut().push(now.pressed))
        .on_press(move || nav.present(sheet(choose()).title("Inner")))
}

#[test]
fn a_button_that_opens_a_sheet_hears_that_the_finger_left() {
    use rust_native::PressChange::{Down, Enter, Up};
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut ui = Ui::new(Default::default());
    ui.mount(opener(seen.clone()));
    let open = button_id(&ui, "open");
    assert!(ui.interaction(open, Down));
    assert!(ui.press(open));
    assert!(ui.active_presentation().is_some());
    assert!(ui.interaction(open, Up));
    assert_eq!(*seen.borrow(), [true, false]);
    // Nothing new starts below the sheet.
    assert!(!ui.interaction(open, Down) && !ui.interaction(open, Enter));
    assert!(!ui.press(open));
}
