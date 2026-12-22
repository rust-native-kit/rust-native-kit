#![doc = include_str!("../README.md")]
use rust_native::{Native, NativeEvent, NativeProp, SizeExt, api, device, native_view};
use serde::{Deserialize, Serialize};
use std::{fmt, rc::Rc};

mod links;
pub use links::Links;

#[cfg(all(not(rnkit_vm_guest), any(target_os = "macos", target_os = "ios")))]
#[path = "apple.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), target_os = "android"))]
#[path = "android.rs"]
mod target;
#[cfg(all(not(rnkit_vm_guest), windows))]
#[path = "windows.rs"]
mod target;
#[cfg(all(target_arch = "wasm32", target_os = "unknown", not(rnkit_vm_guest)))]
#[path = "web.rs"]
mod target;
#[cfg(not(any(
    rnkit_vm_guest,
    target_os = "macos",
    target_os = "ios",
    target_os = "android",
    windows,
    all(target_arch = "wasm32", target_os = "unknown")
)))]
#[path = "none.rs"]
mod target;

/// What a web view shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WebSource {
    Url(String),
    Html { html: String, base: Option<String> },
}
impl WebSource {
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url(url.into())
    }
    /// A page that the app wrote itself.
    pub fn html(html: impl Into<String>) -> Self {
        Self::Html {
            html: html.into(),
            base: None,
        }
    }
    /// The address that relative links in the HTML start from.
    #[must_use]
    pub fn base(mut self, url: impl Into<String>) -> Self {
        if let Self::Html { base, .. } = &mut self {
            *base = Some(url.into());
        }
        self
    }
}

/// What happened in the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum WebEvent {
    Started {
        url: String,
    },
    /// `back` and `forward` say whether the page has somewhere to go.
    Finished {
        url: String,
        back: bool,
        forward: bool,
    },
    /// The page itself did not load. A missing picture is not reported.
    Failed {
        url: String,
        message: String,
    },
    Title(String),
    /// The page called `rnkit.postMessage(text)`. Check `origin` before you
    /// act on it when the page can lead to addresses that are not yours.
    Message {
        text: String,
        origin: String,
    },
    /// A link that [`Links`] does not keep inside.
    Outside(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum WebError {
    /// The web view of this page is not on the screen, or not ready yet.
    NotShown,
    /// This system does not allow it for this page.
    Unsupported,
    /// What the script threw, where the system reports it.
    Script(String),
}
impl fmt::Display for WebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotShown => f.write_str("the web view is not shown"),
            Self::Unsupported => f.write_str("not supported for this page"),
            Self::Script(message) => write!(f, "script failed: {message}"),
        }
    }
}
impl std::error::Error for WebError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Command {
    Back,
    Forward,
    Reload,
    Stop,
}

/// Counted in the app and not in the screen, whose memory starts again with
/// every hot reload.
#[api]
fn next_page() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
#[api]
fn command(page: u64, command: Command) -> Result<(), WebError> {
    target::command(page, command)
}
#[api]
async fn evaluate(page: u64, code: String) -> Result<String, WebError> {
    let answer = target::evaluate(page, code)?;
    // The view went away before the page answered.
    answer.await.unwrap_or(Err(WebError::NotShown))
}
#[native_view(version = 1)]
fn page_view(
    source: NativeProp<WebSource>,
    page: u64,
    links: Links,
    event: NativeEvent<WebEvent>,
) -> Native {
    target::view(source, page, links, event)
}

/// Controls one [`web_view`]. Copy it into handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WebPage(u64);

/// Create this in the screen that shows the page.
pub fn web_page() -> WebPage {
    WebPage(next_page())
}
impl WebPage {
    pub fn back(self) -> Result<(), WebError> {
        command(self.0, Command::Back)
    }
    pub fn forward(self) -> Result<(), WebError> {
        command(self.0, Command::Forward)
    }
    pub fn reload(self) -> Result<(), WebError> {
        command(self.0, Command::Reload)
    }
    pub fn stop(self) -> Result<(), WebError> {
        command(self.0, Command::Stop)
    }
    /// Run JavaScript in the page. The answer is the last value as JSON, so
    /// a text arrives with its quotes and nothing arrives as `null`.
    pub async fn evaluate(self, code: impl Into<String>) -> Result<String, WebError> {
        evaluate(self.0, code.into()).await
    }
}

type Listener = Rc<dyn Fn(WebEvent)>;

/// A page before it is placed. [`WebView::view`] makes the view.
#[must_use]
pub struct WebView {
    page: WebPage,
    source: Rc<dyn Fn() -> WebSource>,
    links: Links,
    listener: Option<Listener>,
}

/// Show `source`, and load again whenever it changes. Give each view a
/// [`web_page`] of its own.
pub fn web_view(page: WebPage, source: impl Fn() -> WebSource + 'static) -> WebView {
    WebView {
        page,
        source: Rc::new(source),
        links: Links::default(),
        listener: None,
    }
}
impl WebView {
    /// Which links stay inside. All web addresses do unless you say otherwise.
    pub fn links(mut self, links: Links) -> Self {
        self.links = links;
        self
    }
    pub fn on_event(mut self, listener: impl Fn(WebEvent) + 'static) -> Self {
        self.listener = Some(Rc::new(listener));
        self
    }
    /// The native view. A web page has no size of its own, so give it one
    /// with `fill`, `height` or `grow`.
    pub fn view(self) -> Native {
        let Self {
            page,
            source,
            links,
            listener,
        } = self;
        let opens = links.opens_browser();
        let event = NativeEvent::new(move |event: WebEvent| {
            if let WebEvent::Outside(url) = &event
                && opens
                && links::safe_to_open(url)
            {
                device::open_link(url.clone());
            }
            if let Some(listener) = &listener {
                listener(event);
            }
        });
        let source = NativeProp::new(format!("web-page-{}", page.0), move || source());
        page_view(source, page.0, links, event).min_height(1)
    }
}
