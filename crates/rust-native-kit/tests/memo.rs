use rnkit_test::TestRenderer;
use rust_native::{Runtime, prelude::*};
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

type Ui = Runtime<TestRenderer>;
fn tap(ui: &mut Ui, name: &str) {
    let id = ui.renderer().buttons(name).next().unwrap();
    assert!(ui.press(id));
}

#[test]
fn a_shared_projection_runs_once_per_batch_and_equal_results_stop_at_the_projection() {
    #[screen]
    fn sample(calls: Rc<Cell<u32>>, notices: Rc<Cell<u32>>) -> impl View {
        let count = state(|| 0u32);
        let parity = memo(move || {
            calls.set(calls.get() + 1);
            count.get() % 2
        });
        effect(move || {
            parity.get();
            notices.set(notices.get() + 1);
        });
        col! {
            text(move||parity.get().to_string()),
            text(move||format!("again {}",parity.get())),
            button("inc").on_press(move||count.inc())
        }
    }
    let calls = Rc::new(Cell::new(0));
    let notices = Rc::new(Cell::new(0));
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(sample(calls.clone(), notices.clone()));
    assert_eq!((calls.get(), notices.get()), (1, 1));
    assert_eq!(
        (ui.live_counts().subscriptions, ui.live_counts().bindings),
        (4, 4)
    );
    ui.take_stats();
    ui.batch(|ui| {
        for _ in 0..100 {
            tap(ui, "inc");
        }
    });
    assert_eq!((calls.get(), notices.get()), (2, 1));
    let stats = ui.take_stats();
    assert_eq!((stats.calculations, stats.writes), (1, 0));
    tap(&mut ui, "inc");
    assert_eq!(ui.renderer().labels(), ["1", "again 1"]);
    assert_eq!((calls.get(), notices.get()), (3, 2));
    ui.unmount();
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn a_diamond_is_glitch_free_when_inputs_are_written_in_either_order() {
    type PathValues = (i32, i32, i32, i32);
    #[screen]
    fn diamond(rows: Rc<RefCell<Vec<PathValues>>>) -> impl View {
        let a = state(|| 1);
        let b = state(|| 10);
        let left = memo(move || a.get() * 2);
        let right = memo(move || a.get() * 3);
        let pair = memo(move || (left.get(), right.get()));
        let combined = memo(move || {
            let base = b.get();
            let (l, r) = pair.get();
            (base, l, r, left.get() + r)
        });
        effect(move || rows.borrow_mut().push(combined.get()));
        col! {
            button("both").on_press(move||{b.set(20);a.set(2);}),
            button("both reverse").on_press(move||{a.set(3);b.set(30);}),
            button("read").on_press(move||{
                a.set(4);
                assert_eq!(combined.get(),(30,8,12,20));
                a.set(5);
                assert_eq!(combined.get(),(30,10,15,25));
                b.set(50);
                assert_eq!(combined.get(),(50,10,15,25));
            })
        }
    }
    let events = Rc::new(RefCell::new(vec![]));
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(diamond(events.clone()));
    tap(&mut ui, "both");
    tap(&mut ui, "both reverse");
    tap(&mut ui, "read");
    assert_eq!(
        events.take(),
        [
            (10, 2, 3, 5),
            (20, 4, 6, 10),
            (30, 6, 9, 15),
            (50, 10, 15, 25)
        ]
    );
    assert_eq!(ui.live_counts().pending, 0);
}

#[test]
fn identical_values_still_rewire_the_inputs_and_inactive_memos_stay_lazy() {
    #[screen]
    fn branch(calls: Rc<Cell<usize>>, saved: Rc<Cell<Option<Memo<String>>>>) -> impl View {
        let left = state(|| "same");
        let right = state(|| "same");
        let show = state(|| true);
        let select = state(|| true);
        let label = memo(move || {
            calls.set(calls.get() + 1);
            let name = if select.get() {
                left.get()
            } else {
                right.get()
            };
            name.to_owned()
        });
        saved.set(Some(label));
        let _unused = memo(move || -> usize { panic!("unobserved selector ran") });
        col! {
            button("swap").on_press(move||select.set(false)),
            button("old").on_press(move||left.set("old")),
            button("next").on_press(move||right.set("changed")),
            button("hide").on_press(move||show.set(false)),
            when(move||show.get(),move||text(move||label.get()))
        }
    }
    let calls = Rc::new(Cell::new(0));
    let saved = Rc::new(Cell::new(None));
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(branch(calls.clone(), saved.clone()));
    let label = saved.get().unwrap();
    assert_eq!(label.with(String::len), 4);
    assert_eq!(calls.get(), 1);
    tap(&mut ui, "swap");
    tap(&mut ui, "old");
    assert_eq!(calls.get(), 2);
    tap(&mut ui, "hide");
    tap(&mut ui, "next");
    assert_eq!(calls.get(), 2);
    assert_eq!(label.get(), "changed");
    assert_eq!(calls.get(), 3);
    ui.unmount();
    assert!(!label.is_alive());
    assert!(label.try_with(String::len).is_none());
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn memo_fields_follow_a_leased_model_across_sibling_components() {
    #[derive(Copy, Clone)]
    struct Plan {
        value: State<i32>,
        total: Memo<i32>,
    }
    impl Model for Plan {
        fn create() -> Self {
            let value = state(|| 10);
            let total = memo(move || value.get() * 7);
            Self { value, total }
        }
    }
    #[component]
    fn account() -> impl View {
        let plan = scoped_model_by::<Plan>(123);
        col! {
            text(move||plan.total.get().to_string()),
            button("+").on_press(move||plan.value.inc())
        }
    }
    #[screen]
    fn sample() -> impl View {
        let n = state(|| 2);
        col! {
            button("less").on_press(move||n.dec()),
            when(move||n.get()>=2, account),
            when(move||n.get()>=1, account)
        }
    }
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(sample());
    assert_eq!(ui.renderer().labels(), ["70", "70"]);
    tap(&mut ui, "less");
    tap(&mut ui, "+");
    assert_eq!(ui.renderer().labels(), ["77"]);
    tap(&mut ui, "less");
    assert!(ui.renderer().labels().is_empty());
    let live = ui.live_counts();
    assert_eq!(
        (live.states, live.bindings, live.subscriptions, live.pending),
        (1, 2, 2, 0)
    );
}

#[test]
fn failed_calculation_does_not_poison_the_next_attempt_or_keep_a_subscription() {
    #[screen]
    fn sample(saved: Rc<Cell<Option<Memo<i32>>>>, ready: Rc<Cell<bool>>) -> impl View {
        let source = state(|| 3);
        let result = memo(move || {
            assert!(ready.get(), "not yet");
            source.get() * 2
        });
        saved.set(Some(result));
        text("ok")
    }
    let ready = Rc::new(Cell::new(false));
    let saved = Rc::new(Cell::new(None));
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(sample(saved.clone(), ready.clone()));
    let result = saved.get().unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| result.get())).is_err());
    assert_eq!(ui.live_counts().subscriptions, 0);
    ready.set(true);
    assert_eq!(result.get(), 6);
    assert_eq!(ui.live_counts().subscriptions, 1);
    ui.unmount();
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn handle_properties_track_only_their_own_reads_and_keep_native_identity() {
    #[screen]
    fn sample() -> impl View {
        let title = state(|| "Draft");
        let done = state(|| false);
        let color = state(|| Color::rgb(12, 40, 91));
        let gap = state(|| 8_u16);
        let tint = memo(move || {
            done.get()
                .then(|| LinearGradient::new(color.get(), Color::rgb(12, 60, 180)))
        });
        let count = title.map(|s| s.len() as u16);
        let summary = count.map(|n| format!("{n} characters"));
        let editable = memo(move || !done.get());
        let font = memo(move || TextStyle::new().font_size(12 + gap.get()));
        let alpha = state(|| 1.0_f32);
        col! {
            text(title).foreground(color).text_style(font),
            text(summary),
            progress("Characters").value(count).max(40),
            button("Save").enabled(editable).test_id("save").on_press(move || {
                title.set("Wait");
                title.set("Saved!");
                done.set(true);
            }),
            button("Recolor").enabled(done).on_press(move || color.set(Color::rgb(40, 90, 153))),
            view().child(text("Art")).background(color).gradient(tint).radius(gap).opacity(alpha),
        }
        .gap(gap)
    }
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(sample());
    assert_eq!(ui.renderer().labels(), ["Draft", "5 characters", "Art"]);
    let ids = |ui: &Ui| {
        ui.renderer()
            .controls()
            .iter()
            .map(|c| c.id)
            .collect::<Vec<_>>()
    };
    let initial = ids(&ui);
    let subscriptions = ui.live_counts().subscriptions;
    ui.renderer_mut().take_changes();
    tap(&mut ui, "Save");
    assert_eq!(ids(&ui), initial);
    assert_eq!(ui.renderer().labels(), ["Saved!", "6 characters", "Art"]);
    assert!(!ui.renderer().with_test_id("save").next().unwrap().enabled);
    assert!(
        ui.renderer()
            .controls()
            .iter()
            .any(|c| c.text == "Recolor" && c.enabled)
    );
    let changes = ui.renderer_mut().take_changes();
    assert_eq!(
        changes
            .iter()
            .filter(|c| matches!(c, rnkit_test::Change::Text(..)))
            .count(),
        2
    );
    assert_eq!(
        changes
            .iter()
            .filter(|c| matches!(c, rnkit_test::Change::Enabled(..)))
            .count(),
        2
    );
    // The gradient starts reading color and the covered background stops.
    assert_eq!(ui.live_counts().subscriptions, subscriptions);
    tap(&mut ui, "Recolor");
    let decoration = ui
        .renderer()
        .controls()
        .iter()
        .flat_map(|c| &c.hooks)
        .find_map(|h| h.get::<rnkit_renderer::Decoration>())
        .unwrap();
    assert_eq!(decoration.fill, None);
    assert_eq!(
        decoration.gradient,
        Some(LinearGradient::new(
            Color::rgb(40, 90, 153),
            Color::rgb(12, 60, 180)
        ))
    );
    assert_eq!(ids(&ui), initial);
    ui.unmount();
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
fn projections_borrow_non_clone_values_and_filter_equal_results() {
    struct Draft(String);
    #[derive(PartialEq)]
    struct Length(usize);

    #[screen]
    fn compose(calls: Rc<Cell<usize>>, saved: Rc<Cell<Option<Memo<String>>>>) -> impl View {
        let input = state(|| Draft("애".into()));
        let len = input.map(|draft| Length(draft.0.chars().count()));
        let label = len.map(move |len| {
            calls.set(calls.get() + 1);
            format!("{}자", len.0)
        });
        saved.set(Some(label));
        let busy = state(|| false);
        let enabled = memo(move || !busy.get() && len.with(|len| len.0 > 0));
        col! {
            text(label), text(label),
            button("replace").on_press(move || input.set(Draft("랑".into()))),
            button("append").on_press(move || input.update(|s| s.0.push('이'))),
            button("lock").on_press(move || busy.set(true)),
            button("send").enabled(enabled).test_id("send"),
        }
    }
    let calls = Rc::new(Cell::new(0));
    let saved = Rc::new(Cell::new(None));
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(compose(calls.clone(), saved.clone()));
    assert_eq!(ui.renderer().labels(), ["1자", "1자"]);
    tap(&mut ui, "replace");
    assert_eq!(calls.get(), 1);
    tap(&mut ui, "append");
    assert_eq!(ui.renderer().labels(), ["2자", "2자"]);
    assert_eq!(calls.get(), 2);
    assert!(ui.renderer().with_test_id("send").next().unwrap().enabled);
    tap(&mut ui, "lock");
    assert!(!ui.renderer().with_test_id("send").next().unwrap().enabled);
    assert_eq!(calls.get(), 2);
    ui.unmount();
    assert!(saved.get().unwrap().try_with(String::len).is_none());
    assert_eq!(ui.live_counts(), Default::default());
}

#[test]
#[allow(deprecated)]
fn old_prelude_names_interoperate_with_memos() {
    #[screen]
    fn sample() -> impl View {
        let input = state(|| 1u32);
        let old: Derived<u32> = derived(move || input.get() + 1);
        let new: Memo<u32> = old;
        let label: rust_native::Derived<String> = new.map(u32::to_string);
        col! { text(label), button("+").on_press(move || input.inc()) }
    }
    let mut ui = Ui::new(TestRenderer::default());
    ui.mount(sample());
    assert_eq!(ui.renderer().labels(), ["2"]);
    tap(&mut ui, "+");
    assert_eq!(ui.renderer().labels(), ["3"]);
}
