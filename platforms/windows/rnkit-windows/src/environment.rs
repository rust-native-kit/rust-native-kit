//! Observe the actual XAML host. UI settings notifications may come from a
//! system thread. Marshal those updates to the panel's own DispatcherQueue.
use crate::Local;
use rnkit_layout::{
    Appearance, ColorScheme, Locale, WindowMetrics, WindowReport, WindowSize, WindowSource,
};
use rnkit_windows_sdk::Microsoft::UI::{
    Dispatching::DispatcherQueueHandler,
    Xaml::{
        Controls::Panel, DependencyPropertyChangedCallback, ElementTheme, FlowDirection,
        FrameworkElement, XamlRoot,
    },
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
    sync::Arc,
};
use windows::{
    Foundation::TypedEventHandler,
    System::UserProfile::GlobalizationPreferences,
    UI::ViewManagement::{AccessibilitySettings, UISettings},
};
use windows_core::EventRevoker;

/// Whether a window of this app is the one in front. The host owns its
/// windows, so ask the system which window is in front and whose it is.
mod front {
    use super::Monitor;
    use std::{
        cell::{Cell, RefCell},
        ffi::c_void,
        rc::{Rc, Weak},
    };

    type Changed = unsafe extern "system" fn(*mut c_void, u32, *mut c_void, i32, i32, u32, u32);
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWinEventHook(
            first: u32,
            last: u32,
            module: *mut c_void,
            changed: Changed,
            process: u32,
            thread: u32,
            flags: u32,
        ) -> *mut c_void;
        fn UnhookWinEvent(hook: *mut c_void) -> i32;
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(window: *mut c_void, process: *mut u32) -> u32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    /// EVENT_SYSTEM_FOREGROUND: a window asked for the front. The system
    /// tells this also about a window that it then keeps behind.
    const FOREGROUND: u32 = 3;

    thread_local! {
        // An app starts while it comes to the front. It is in front until
        // the system names a window of another app.
        static ACTIVE: Cell<bool> = const { Cell::new(true) };
        static WATCHING: RefCell<Vec<Weak<Monitor>>> = const { RefCell::new(Vec::new()) };
        static AGAIN: Cell<Option<crate::pointer::Timer>> = const { Cell::new(None) };
    }
    pub(super) fn active() -> bool {
        ACTIVE.get()
    }

    /// Ask the system which window is in front, and tell the screens if
    /// that changed. `settled` is false right after a change, while there
    /// can be no window in front for a moment.
    fn look(settled: bool) {
        let mut process = 0;
        // SAFETY: These take no memory of ours but the place of the number.
        let ours = unsafe {
            let window = GetForegroundWindow();
            if window.is_null() && !settled {
                return;
            }
            !window.is_null() && {
                GetWindowThreadProcessId(window, &mut process);
                process == GetCurrentProcessId()
            }
        };
        if ACTIVE.replace(ours) != ours {
            let all = WATCHING.with_borrow(|all| all.clone());
            for monitor in all.iter().filter_map(Weak::upgrade) {
                monitor.refresh();
            }
        }
    }

    // The system calls this on the thread that asked, between its messages.
    // It can come before the front has changed, so look once more after it.
    unsafe extern "system" fn changed(
        _: *mut c_void,
        _: u32,
        _: *mut c_void,
        _: i32,
        _: i32,
        _: u32,
        _: u32,
    ) {
        look(false);
        AGAIN.set(crate::pointer::Timer::once(300, || look(true)).ok());
    }

    pub(super) struct Hook(*mut c_void);
    impl Hook {
        pub(super) fn new(monitor: &Rc<Monitor>) -> Self {
            WATCHING.with_borrow_mut(|all| {
                all.retain(|old| old.strong_count() > 0);
                all.push(Rc::downgrade(monitor));
            });
            // SAFETY: The function lives as long as the program. Without a
            // module the system calls it in this process, on this thread.
            Self(unsafe {
                SetWinEventHook(
                    FOREGROUND,
                    FOREGROUND,
                    std::ptr::null_mut(),
                    changed,
                    0,
                    0,
                    0,
                )
            })
        }
    }
    impl Drop for Hook {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: This hook was set on this thread and is removed once.
                unsafe { UnhookWinEvent(self.0) };
            }
        }
    }
}

/// The first of the languages that the person chose, in their order.
fn locale() -> Locale {
    GlobalizationPreferences::Languages()
        .and_then(|all| all.GetAt(0))
        .map_or_else(
            |_| Locale::default(),
            |name| Locale::new(&name.to_string_lossy()),
        )
}

struct Monitor {
    panel: Panel,
    ui: Option<UISettings>,
    access: Option<AccessibilitySettings>,
    root: RefCell<Option<(XamlRoot, EventRevoker)>>,
    send: WindowReport,
}

impl Monitor {
    fn refresh(self: &Rc<Self>) {
        let panel = &self.panel;
        let root = panel.XamlRoot().ok();
        if let Some(xaml) = &root
            && self.root.borrow().as_ref().is_none_or(|(v, _)| v != xaml)
        {
            let report = self.direct();
            if let Ok(listener) = xaml.Changed(move |_, _| report()) {
                self.root.replace(Some((xaml.clone(), listener)));
            }
        }
        let scale = root
            .as_ref()
            .and_then(|xaml| xaml.RasterizationScale().ok())
            .unwrap_or(1.);
        let dark = panel.ActualTheme().ok() == Some(ElementTheme::Dark);
        let high_contrast = self
            .access
            .as_ref()
            .and_then(|s| s.HighContrast().ok())
            .unwrap_or(false);
        let reduce_motion =
            self.ui.as_ref().and_then(|s| s.AnimationsEnabled().ok()) == Some(false);
        let text_scale = self
            .ui
            .as_ref()
            .and_then(|s| s.TextScaleFactor().ok())
            .unwrap_or(1.);
        (self.send)(WindowMetrics {
            size: WindowSize {
                width: panel.ActualWidth().unwrap_or(0.) as f32,
                height: panel.ActualHeight().unwrap_or(0.) as f32,
            },
            scale: scale as f32,
            text_scale: text_scale as f32,
            appearance: Appearance {
                scheme: if dark {
                    ColorScheme::Dark
                } else {
                    ColorScheme::Light
                },
                high_contrast,
            },
            right_to_left: panel.FlowDirection().ok() == Some(FlowDirection::RightToLeft),
            reduce_motion,
            active: front::active(),
            locale: locale(),
            ..Default::default()
        });
    }

    fn direct(self: &Rc<Self>) -> impl Fn() + Send + Sync + 'static {
        let weak = Local::new(Rc::downgrade(self));
        move || {
            if let Some(m) = weak.try_get().and_then(|w| w.upgrade()) {
                m.refresh();
            }
        }
    }

    fn queued(self: &Rc<Self>) -> impl Fn() + Send + Sync + 'static {
        let weak: Arc<Local<Weak<Monitor>>> = Arc::new(Local::new(Rc::downgrade(self)));
        let queue = self.panel.DispatcherQueue().ok();
        move || {
            if let Some(queue) = &queue {
                let weak = weak.clone();
                let _ = queue.TryEnqueue(&DispatcherQueueHandler::new(move || {
                    if let Some(m) = weak.try_get().and_then(|w| w.upgrade()) {
                        m.refresh();
                    }
                    Ok(())
                }));
            }
        }
    }
}
struct Watch {
    events: Vec<EventRevoker>,
    remove: Vec<Box<dyn FnOnce()>>,
    _front: front::Hook,
    _monitor: Rc<Monitor>,
}
impl Drop for Watch {
    fn drop(&mut self) {
        self.events.clear();
        for remove in self.remove.drain(..) {
            remove();
        }
    }
}
impl Watch {
    fn install(panel: Panel, send: WindowReport) -> Self {
        let m = Rc::new(Monitor {
            panel: panel.clone(),
            ui: UISettings::new().ok(),
            access: AccessibilitySettings::new().ok(),
            root: RefCell::new(None),
            send,
        });
        let mut events = Vec::new();
        let mut remove: Vec<Box<dyn FnOnce()>> = Vec::new();
        macro_rules! listen {
            ($api:ident) => {
                let report = m.direct();
                if let Ok(ticket) = panel.$api(move |_, _| report()) {
                    events.push(ticket);
                }
            };
        }
        listen!(Loaded);
        listen!(SizeChanged);
        listen!(ActualThemeChanged);
        if let Ok(prop) = FrameworkElement::FlowDirectionProperty() {
            let signal = m.direct();
            let callback = DependencyPropertyChangedCallback::new(move |_, _| {
                signal();
                Ok(())
            });
            if let Ok(key) = panel.RegisterPropertyChangedCallback(&prop, &callback) {
                let view = panel.clone();
                remove.push(Box::new(move || {
                    let _ = view.UnregisterPropertyChangedCallback(&prop, key);
                }));
            }
        }
        macro_rules! watch {
            ($owner:expr,$listen:ident,$release:ident) => {
                if let Some(settings) = &$owner {
                    let report = m.queued();
                    if let Ok(key) = settings.$listen(&TypedEventHandler::new(move |_, _| {
                        report();
                        Ok(())
                    })) {
                        let settings = settings.clone();
                        remove.push(Box::new(move || {
                            let _ = settings.$release(key);
                        }));
                    }
                }
            };
        }
        watch!(
            m.ui,
            AnimationsEnabledChanged,
            RemoveAnimationsEnabledChanged
        );
        watch!(m.ui, TextScaleFactorChanged, RemoveTextScaleFactorChanged);
        watch!(m.access, HighContrastChanged, RemoveHighContrastChanged);
        let front = front::Hook::new(&m);
        m.refresh();
        Self {
            events,
            remove,
            _front: front,
            _monitor: m,
        }
    }
}
pub(super) fn source(root: &Panel) -> WindowSource {
    let panel = root.clone();
    WindowSource::new(move |report| Watch::install(panel, report))
}
