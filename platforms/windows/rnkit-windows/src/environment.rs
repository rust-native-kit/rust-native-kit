//! Observe the actual XAML host. UI settings notifications may come from a
//! system thread. Marshal those updates to the panel's own DispatcherQueue.
use crate::Local;
use rnkit_layout::{
    Appearance, ColorScheme, WindowMetrics, WindowReport, WindowSize, WindowSource,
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
    UI::ViewManagement::{AccessibilitySettings, UISettings},
};
use windows_core::EventRevoker;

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
        m.refresh();
        Self {
            events,
            remove,
            _monitor: m,
        }
    }
}
pub(super) fn source(root: &Panel) -> WindowSource {
    let panel = root.clone();
    WindowSource::new(move |report| Watch::install(panel, report))
}
