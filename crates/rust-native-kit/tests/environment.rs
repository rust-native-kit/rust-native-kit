use rnkit_test::{Change, TestRenderer};
use rust_native::{
    Command, Connections, LiveCounts, Runtime, Stats, WindowMetrics, WindowReport, WindowSource,
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

const A: Color = Color::rgb(47, 85, 230);
const B: Color = Color::rgb(193, 209, 255);
const C: Color = Color::rgb(18, 33, 44);
const D: Color = Color::WHITE;
const ACCENT: ColorToken = Token::new(A, B).high_contrast(C, D);

#[derive(Clone, Default)]
struct Mock {
    signals: Rc<RefCell<Vec<WindowReport>>>,
    disposed: Rc<Cell<usize>>,
}
struct Detach(Rc<Cell<usize>>);
impl Drop for Detach {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1)
    }
}
impl Mock {
    fn source(&self, initial: WindowMetrics) -> WindowSource {
        let copy = self.clone();
        WindowSource::new(move |send| {
            send(initial);
            copy.signals.borrow_mut().push(send);
            Detach(copy.disposed)
        })
    }
    fn send(&self, index: usize, metrics: WindowMetrics) {
        let send = self.signals.borrow()[index].clone();
        send(metrics)
    }
}
fn metrics(width: f32, dark: bool) -> WindowMetrics {
    WindowMetrics {
        size: WindowSize {
            width,
            height: 730.,
        },
        appearance: Appearance {
            scheme: if dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            },
            high_contrast: false,
        },
        ..Default::default()
    }
}

#[component]
fn label() -> impl View {
    let e = environment();
    text(move || if e.compact() { "compact" } else { "wide" }).foreground(ACCENT)
}

#[screen]
fn panel() -> impl View {
    let e = environment();
    col! {
        label(),
        text(move||format!("{}pt",e.width())),
        text("fixed").foreground(A),
        text(move||if e.reduce_motion(){"instant"}else{"animated"}),
    }
}

fn ui() -> Runtime<TestRenderer> {
    Runtime::new(TestRenderer::default())
}

#[test]
fn source_is_lazy_shared_and_released_exactly_once() {
    let mock = Mock::default();
    let mut ui = ui();
    ui.mount_in(button("plain"), Some(mock.source(metrics(430., true))));
    assert!(mock.signals.borrow().is_empty());
    ui.mount_in(panel(), Some(mock.source(metrics(430., true))));
    assert_eq!(mock.signals.borrow().len(), 1);
    assert_eq!(
        ui.renderer().labels(),
        ["compact", "430pt", "fixed", "animated"]
    );
    assert_eq!(
        ui.renderer().controls()[1].paint.unwrap().foreground,
        Some(B)
    );
    let before = ui.live_counts();
    ui.take_stats();
    ui.renderer_mut().take_changes();
    mock.send(0, metrics(430., true));
    ui.flush();
    assert_eq!(ui.take_stats(), Stats::default());
    mock.send(0, metrics(431., true));
    ui.flush();
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    mock.send(0, metrics(601., true));
    ui.flush();
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 2,
            writes: 2,
            ..Default::default()
        }
    );
    assert_eq!(ui.renderer().labels()[0], "wide");
    ui.renderer_mut().take_changes();
    mock.send(0, metrics(601., false));
    ui.flush();
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    assert!(
        matches!(ui.renderer_mut().take_changes().as_slice(),[Change::Paint(_,paint)] if paint.foreground==Some(A))
    );
    assert_eq!(ui.live_counts(), before);
    ui.unmount();
    assert_eq!(mock.disposed.get(), 1);
    mock.send(0, metrics(980., false));
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn replacement_preserves_handles_and_old_callbacks_cannot_touch_surviving_windows() {
    let mock = Mock::default();
    let windows = Connections::default();
    let (key, _) = windows.open_in(panel(), Some(mock.source(metrics(392., false))), |_| {});
    windows.disconnect_window(key);
    assert_eq!(mock.disposed.get(), 1);
    mock.send(0, metrics(980., true));
    assert!(windows.flush(key).unwrap().is_empty());
    let (key, restored) = windows
        .reconnect_in(key, Some(mock.source(metrics(640., true))))
        .unwrap();
    assert_eq!(mock.signals.borrow().len(), 2);
    assert!(
        restored
            .iter()
            .any(|op| matches!(op,Command::Text(_,s) if s.as_ref()=="wide"))
    );
    assert!(
        restored
            .iter()
            .any(|op| matches!(op,Command::Paint(_,paint) if paint.foreground==Some(B)))
    );
    mock.send(0, metrics(400., false));
    assert!(windows.flush(key).unwrap().is_empty());
    mock.send(1, metrics(660., true));
    assert_eq!(windows.flush(key).unwrap().len(), 1);
    windows.close(key);
    assert_eq!(mock.disposed.get(), 2);
    mock.send(1, metrics(850., true));
}

#[screen]
fn preview() -> impl View {
    let override_value = state(|| None);
    let theme = Theme::preference(override_value);
    let fixed = Theme::fixed(Appearance {
        scheme: ColorScheme::Light,
        high_contrast: true,
    });
    col! {
        text("adaptive").foreground(theme.bind(ACCENT)),
        text("preview").foreground(fixed.bind(ACCENT)),
        button("dark").on_press(move||override_value.set(Some(Appearance{scheme:ColorScheme::Dark,high_contrast:false}))),
        button("auto").on_press(move||override_value.set(None)),
    }
}
#[test]
fn preferences_can_override_the_system_and_high_contrast_can_change_independently() {
    let mock = Mock::default();
    let mut ui = ui();
    ui.mount_in(preview(), Some(mock.source(metrics(320., false))));
    let colors = |ui: &Runtime<TestRenderer>| {
        ui.renderer().controls()[1..3]
            .iter()
            .map(|v| v.paint.unwrap().foreground.unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(colors(&ui), [A, C]);
    let dark = ui.renderer().buttons("dark").next().unwrap();
    let auto = ui.renderer().buttons("auto").next().unwrap();
    assert!(ui.press(dark));
    assert_eq!(colors(&ui), [B, C]);
    ui.take_stats();
    let mut high = metrics(320., true);
    high.appearance.high_contrast = true;
    mock.send(0, high);
    ui.flush();
    assert_eq!(ui.take_stats(), Stats::default());
    assert!(ui.press(auto));
    assert_eq!(colors(&ui), [D, C]);
}

#[test]
fn invalid_sizes_are_normalized_and_each_window_owns_its_changes() {
    let mut a = ui();
    let mut b = ui();
    let mock = Mock::default();
    a.mount_in(panel(), Some(mock.source(metrics(600., true))));
    b.mount_in(panel(), Some(mock.source(metrics(920., false))));
    let mut invalid = metrics(f32::NAN, true);
    invalid.scale = f32::INFINITY;
    invalid.text_scale = -1.;
    invalid.reduce_motion = true;
    mock.send(0, invalid);
    a.flush();
    b.flush();
    assert_eq!(
        a.renderer().labels(),
        ["compact", "0pt", "fixed", "instant"]
    );
    assert_eq!(
        b.renderer().labels(),
        ["wide", "920pt", "fixed", "animated"]
    );
    assert_eq!(invalid.normalized().scale, 1.);
    assert_eq!(invalid.normalized().text_scale, 1.);
}

#[test]
fn a_detached_root_accepts_its_first_physical_window_later() {
    let mock = Mock::default();
    let mut ui = ui();
    ui.mount(panel());
    let before = ui.live_counts();
    ui.take_stats();
    assert_eq!(ui.renderer().labels()[1], "0pt");
    ui.replace_window_source(Some(mock.source(metrics(600., true))));
    assert_eq!(ui.renderer().labels()[0], "wide");
    assert_eq!(ui.renderer().labels()[1], "600pt");
    let updates = ui.take_stats();
    assert_eq!(
        (
            updates.screen_builds,
            updates.component_builds,
            updates.created,
            updates.removed
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(ui.live_counts(), before);
    mock.send(0, metrics(570., false));
    ui.flush();
    assert_eq!(ui.renderer().labels()[0], "compact");
    ui.replace_window_source(None);
    assert_eq!(mock.disposed.get(), 1);
    mock.send(0, metrics(800., true));
    ui.flush();
    assert_eq!(ui.renderer().labels()[1], "570pt");
}

#[screen]
fn posture_panel() -> impl View {
    let e = environment();
    col! {
        text(move || format!("width {}", e.width())),
        text(move || format!("folds {}",e.folds().len())),
        text(move || e.fold().map(|f|format!("{:?} {:?} {} {}", f.axis, f.posture, f.separating, f.occluding))
            .unwrap_or_else(|| "regular".into())),
    }
}

fn crease() -> WindowFold {
    WindowFold {
        x: 300.,
        y: 0.,
        width: 0.,
        height: 600.,
        axis: Axis::Vertical,
        posture: FoldPosture::Flat,
        separating: false,
        occluding: false,
    }
}

#[test]
fn folds_are_window_local_and_independent_of_size_and_insets() {
    let mock = Mock::default();
    let signals = Rc::new(RefCell::new(None));
    let with_folds = || {
        let signals = signals.clone();
        let disposed = mock.disposed.clone();
        mock.source(metrics(600., false)).with_folds(move |send| {
            send(vec![crease()]);
            signals.replace(Some(send));
            Detach(disposed)
        })
    };
    let mut ui = ui();
    ui.mount_in(button("plain"), Some(with_folds()));
    assert!(signals.borrow().is_none());
    ui.mount_in(posture_panel(), Some(with_folds()));
    assert_eq!(
        ui.renderer().labels(),
        ["width 600", "folds 1", "Vertical Flat false false"]
    );
    let send = signals.borrow().clone().unwrap();
    ui.take_stats();
    let bad = WindowFold {
        x: f32::NAN,
        ..crease()
    };
    send(vec![bad, crease()]);
    ui.flush();
    assert_eq!(ui.take_stats(), Stats::default());
    let hinge = WindowFold {
        x: 0.,
        y: 290.,
        width: 600.,
        height: 20.,
        axis: Axis::Horizontal,
        posture: FoldPosture::HalfOpen,
        separating: true,
        occluding: true,
    };
    send(vec![crease(), hinge]);
    ui.flush();
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 2,
            writes: 2,
            ..Default::default()
        }
    );
    assert_eq!(
        ui.renderer().labels(),
        ["width 600", "folds 2", "Horizontal HalfOpen true true"]
    );
    mock.send(0, metrics(700., true));
    ui.flush();
    assert_eq!(
        ui.take_stats(),
        Stats {
            calculations: 1,
            writes: 1,
            ..Default::default()
        }
    );
    send(vec![]);
    ui.flush();
    assert_eq!(ui.renderer().labels(), ["width 700", "folds 0", "regular"]);
    ui.unmount();
    assert_eq!(mock.disposed.get(), 2);
    send(vec![hinge]);
    assert_eq!(ui.live_counts(), LiveCounts::default());
}

#[test]
fn replacing_activity_discards_the_previous_hinge_and_ignores_late_reports() {
    let previous = Rc::new(RefCell::new(None));
    let signals = previous.clone();
    let mock = Mock::default();
    let source = mock.source(metrics(520., false)).with_folds(move |send| {
        send(vec![crease()]);
        signals.replace(Some(send));
    });
    let windows = Connections::default();
    let (key, _) = windows.open_in(posture_panel(), Some(source), |_| {});
    windows.disconnect_window(key);
    let (key, restored) = windows
        .reconnect_in(key, Some(mock.source(metrics(520., false))))
        .unwrap();
    assert!(
        restored
            .iter()
            .any(|op| matches!(op,Command::Text(_,s) if s.as_ref()=="regular"))
    );
    previous.borrow().as_ref().unwrap()(vec![crease()]);
    assert!(windows.flush(key).unwrap().is_empty());
    windows.close(key);
}

#[screen]
fn status() -> impl View {
    let e = environment();
    col! {
        text(move || if e.active() { "in front" } else { "behind" }),
        text(move || format!("{} of {}", e.locale().language(), e.locale())),
    }
}

#[test]
fn a_screen_follows_whether_the_app_is_in_front_and_the_language() {
    let mock = Mock::default();
    let mut ui = ui();
    ui.mount_in(status(), Some(mock.source(metrics(430., false))));
    assert_eq!(ui.renderer().labels(), ["in front", "en of en"]);
    ui.take_stats();
    mock.send(
        0,
        WindowMetrics {
            active: false,
            ..metrics(430., false)
        },
    );
    ui.flush();
    assert_eq!(ui.renderer().labels(), ["behind", "en of en"]);
    // Only the text that reads the changed value is calculated again.
    assert_eq!(ui.take_stats().calculations, 1);
    mock.send(
        0,
        WindowMetrics {
            locale: Locale::new("ko_KR.UTF-8"),
            ..metrics(430., false)
        },
    );
    ui.flush();
    assert_eq!(ui.renderer().labels(), ["in front", "ko of ko-KR"]);
}

#[test]
fn a_locale_takes_the_names_that_systems_give() {
    for (name, tag, language, region) in [
        ("ko-KR", "ko-KR", "ko", Some("KR")),
        ("ko_KR", "ko-KR", "ko", Some("KR")),
        ("en_US.UTF-8", "en-US", "en", Some("US")),
        ("zh-hant-tw", "zh-Hant-TW", "zh", Some("TW")),
        ("es-419", "es-419", "es", Some("419")),
        ("sr_RS@latin", "sr-RS", "sr", Some("RS")),
        ("FR", "fr", "fr", None),
        ("fil-PH", "fil-PH", "fil", Some("PH")),
        ("C", "en", "en", None),
        ("", "en", "en", None),
        ("한국어", "en", "en", None),
        ("ar-EG-u-nu-latn", "ar-EG", "ar", Some("EG")),
        (
            "de-DE-1996-and-a-very-long-variant",
            "de-DE-1996-and",
            "de",
            Some("DE"),
        ),
    ] {
        let locale = Locale::new(name);
        assert_eq!(
            (locale.tag(), locale.language(), locale.region()),
            (tag, language, region),
            "{name}"
        );
    }
    assert_eq!(Locale::default().to_string(), "en");
}

#[component]
fn safe_controls() -> impl View {
    col! { button("Save"), row! {text("Nested")} }
        .padding_edges(12, 8, 12, 16)
        .safe_area()
}

#[screen]
fn edge_to_edge() -> impl View {
    switch_view(|| 0, |_| safe_controls())
}

#[test]
fn rotating_a_page_updates_only_its_safe_padding() {
    let mock = Mock::default();
    let mut ui = ui();
    let mut initial = metrics(402., false);
    initial.safe_area.top = 61.5;
    initial.safe_area.bottom = 34.;
    ui.mount_in(edge_to_edge(), Some(mock.source(initial)));
    let controls = ui.renderer().controls();
    assert_eq!(controls[0].kind, rust_native::Kind::Overlay);
    for c in &controls[..2] {
        assert!(c.layout.fill_width && c.layout.fill_height);
    }
    for c in &controls[2..] {
        assert!(!c.layout.fill_width && !c.layout.fill_height);
    }
    let ids = |ui: &Runtime<TestRenderer>| {
        ui.renderer()
            .controls()
            .iter()
            .map(|c| c.id)
            .collect::<Vec<_>>()
    };
    let padding = |ui: &Runtime<TestRenderer>| {
        ui.renderer().controls()[1]
            .hooks
            .iter()
            .find_map(|h| h.get::<rnkit_renderer::ContentLayout>())
            .unwrap()
            .padding
    };
    let before = ids(&ui);
    assert_eq!(
        padding(&ui),
        rust_native::Insets {
            start: 12,
            top: 62,
            end: 12,
            bottom: 34
        }
    );
    let mut landscape = metrics(874., false);
    landscape.size.height = 402.;
    landscape.safe_area.left = 60.;
    landscape.safe_area.right = 18.;
    landscape.right_to_left = true;
    ui.take_stats();
    mock.send(0, landscape);
    ui.flush();
    assert_eq!(
        padding(&ui),
        rust_native::Insets {
            start: 18,
            top: 8,
            end: 60,
            bottom: 16
        }
    );
    assert_eq!(ids(&ui), before);
    assert_eq!(ui.take_stats().created, 0);
    let mut resized = metrics(912., false);
    resized.safe_area = landscape.safe_area;
    resized.right_to_left = true;
    mock.send(0, resized);
    ui.flush();
    assert_eq!(ui.take_stats(), Stats::default());
}

#[test]
fn root_sizing_keeps_explicit_axes_and_nested_scroll_bounds() {
    let mut ui = ui();
    ui.mount(col! {scroll_view(text("inner"))}.height(96));
    let nodes = ui.renderer().controls();
    let root = nodes[0].layout;
    assert!(root.fill_width && root.fixed_height && !root.fill_height);
    assert_eq!(root.min_height, 96);
    let nested = nodes[1].layout;
    assert_eq!((nested.min_width, nested.min_height), (300, 192));
    ui.mount(stack! {button("Fit")}.intrinsic());
    let root = ui.renderer().controls()[0].layout;
    assert!(!root.fill_width && !root.fill_height);
    ui.mount(scroll_view(text("root")).min_height(130));
    let root = ui.renderer().controls()[0].layout;
    assert!(root.fill_width && root.fill_height);
    assert_eq!((root.min_width, root.min_height), (1, 130));
    ui.mount(scroll_view(text("bounded")).viewport(260, 120));
    let root = ui.renderer().controls()[0].layout;
    assert!(!root.fill_width && !root.fill_height);
    assert_eq!((root.min_width, root.min_height), (260, 120));
}

#[test]
fn a_native_resize_during_host_work_is_applied_before_the_next_input() {
    let source = Mock::default();
    let host = rust_native::Host::new(|_| TestRenderer::default());
    host.with_runtime(|ui| {
        ui.mount_in(panel(), Some(source.source(metrics(320., false))));
    });
    host.with_runtime(|ui| {
        // An SDK layout callback can arrive while the host still borrows
        // its runtime, including after the renderer's last property write.
        source.send(0, metrics(510., false));
        source.send(0, metrics(840., false));
        assert!(ui.renderer().labels().contains(&"320pt"));
    });
    host.with_runtime(|ui| {
        assert!(ui.renderer().labels().contains(&"840pt"));
        assert!(
            !ui.renderer_mut()
                .take_changes()
                .iter()
                .any(|write| matches!(write, Change::Text(_, value) if value == "510pt"))
        );
    });
    host.close();
    source.send(0, metrics(450., true));
    assert!(host.with_runtime(|ui| ui.renderer().controls().is_empty()));
}
