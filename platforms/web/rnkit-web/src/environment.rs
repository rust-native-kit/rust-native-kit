//! Observe the host window, independent of the content size of the rendered controls.
use super::*;
use rnkit_layout::{
    Appearance, ColorScheme, Locale, SafeArea, WindowMetrics, WindowReport, WindowSize,
};
use web_sys::{MediaQueryList, MutationObserver, MutationObserverInit, Window};

struct Queries {
    dark: Option<MediaQueryList>,
    contrast: Option<MediaQueryList>,
    forced: Option<MediaQueryList>,
    motion: Option<MediaQueryList>,
}
impl Queries {
    fn new(window: &Window) -> Self {
        let ask = |query: &str| window.match_media(query).ok().flatten();
        Self {
            dark: ask("(prefers-color-scheme: dark)"),
            contrast: ask("(prefers-contrast: more)"),
            forced: ask("(forced-colors: active)"),
            motion: ask("(prefers-reduced-motion: reduce)"),
        }
    }
    fn list(&self) -> impl Iterator<Item = &MediaQueryList> {
        [&self.dark, &self.contrast, &self.forced, &self.motion]
            .into_iter()
            .flatten()
    }
}

struct Sample {
    window: Window,
    root: Element,
    html: Element,
    safe: Element,
    queries: Queries,
    report: WindowReport,
}
impl Sample {
    fn publish(&self) {
        let style = |n: &Element| self.window.get_computed_style(n).ok().flatten();
        let html = style(&self.html);
        let env = style(&self.safe);
        let read = |style: &Option<web_sys::CssStyleDeclaration>, key: &str| {
            style
                .as_ref()
                .and_then(|css| css.get_property_value(key).ok())
                .unwrap_or_default()
        };
        let pixels = |v: String| v.trim_end_matches("px").parse::<f32>().unwrap_or(0.);
        let pad = |key: &str| pixels(read(&env, key));
        let matches = |q: &Option<MediaQueryList>| q.as_ref().is_some_and(MediaQueryList::matches);
        let size = WindowSize {
            width: self.html.client_width() as f32,
            height: self.html.client_height() as f32,
        };
        let q = &self.queries;
        (self.report)(WindowMetrics {
            size,
            text_scale: pixels(read(&html, "font-size")) / 16.,
            scale: self.window.device_pixel_ratio() as f32,
            safe_area: SafeArea {
                top: pad("padding-top"),
                left: pad("padding-left"),
                bottom: pad("padding-bottom"),
                right: pad("padding-right"),
            },
            appearance: Appearance {
                // A page that names one scheme decides. Its style is observed.
                scheme: if match read(&html, "color-scheme").as_str() {
                    "light" => false,
                    "dark" => true,
                    _ => matches(&q.dark),
                } {
                    ColorScheme::Dark
                } else {
                    ColorScheme::Light
                },
                high_contrast: matches(&q.contrast) || matches(&q.forced),
            },
            reduce_motion: matches(&q.motion),
            right_to_left: read(&style(&self.root), "direction") == "rtl",
            // A page in a tab behind another, or in a minimized window.
            active: self.window.document().is_none_or(|document| {
                document.visibility_state() == web_sys::VisibilityState::Visible
            }),
            locale: self
                .window
                .navigator()
                .language()
                .map_or_else(Locale::default, |name| Locale::new(&name)),
        });
    }
}
impl Drop for Sample {
    fn drop(&mut self) {
        self.safe.remove();
    }
}

pub(super) struct Watch {
    sample: Rc<Sample>,
    callback: Closure<dyn Fn()>,
    observer: Option<MutationObserver>,
}
impl Watch {
    pub fn install(root: Element, report: WindowReport) -> Option<Self> {
        let document = root.owner_document()?;
        let html = document.document_element()?;
        let window = document.default_view()?;
        let safe = document.create_element("div").ok()?;
        safe.set_attribute("aria-hidden", "true").ok()?;
        safe.set_attribute("style","position:fixed;inset:0 auto auto 0;visibility:hidden;pointer-events:none;contain:strict;width:0;height:0;padding:env(safe-area-inset-top, 0px) env(safe-area-inset-right, 0px) env(safe-area-inset-bottom, 0px) env(safe-area-inset-left, 0px)").ok()?;
        document.body()?.append_child(&safe).ok()?;
        let queries = Queries::new(&window);
        let sample = Rc::new(Sample {
            window,
            root,
            html,
            safe,
            queries,
            report,
        });
        let capture = sample.clone();
        let callback = Closure::<dyn Fn()>::own_aborting(move || capture.publish());
        let listener = callback.as_ref().unchecked_ref();
        let _ = sample
            .window
            .add_event_listener_with_callback("resize", listener);
        let _ = sample
            .window
            .add_event_listener_with_callback("languagechange", listener);
        if let Some(document) = sample.window.document() {
            let _ = document.add_event_listener_with_callback("visibilitychange", listener);
        }
        for query in sample.queries.list() {
            let _ = query.add_event_listener_with_callback("change", listener);
        }
        let observer = MutationObserver::new(listener).ok();
        if let Some(observer) = &observer {
            let options = MutationObserverInit::new();
            options.set_attributes(true);
            let fields = ["dir", "class", "style"]
                .into_iter()
                .map(JsValue::from)
                .collect::<js_sys::Array>();
            options.set_attribute_filter(&fields);
            let mut n = Some(sample.root.clone());
            while let Some(node) = n.take() {
                let _ = observer.observe_with_options(&node, &options);
                n = node.parent_element();
            }
        }
        sample.publish();
        Some(Self {
            sample,
            callback,
            observer,
        })
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(observer) = &self.observer {
            observer.disconnect();
        }
        let listener = self.callback.as_ref().unchecked_ref();
        for query in self.sample.queries.list() {
            let _ = query.remove_event_listener_with_callback("change", listener);
        }
        let window = &self.sample.window;
        let _ = window.remove_event_listener_with_callback("resize", listener);
        let _ = window.remove_event_listener_with_callback("languagechange", listener);
        if let Some(document) = window.document() {
            let _ = document.remove_event_listener_with_callback("visibilitychange", listener);
        }
    }
}
