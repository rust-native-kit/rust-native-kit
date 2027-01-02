//! Declarative bundled and network images. The frame reserves its space before I/O.
mod pool;
pub mod status;
pub use pool::{ImageCache, ImageCacheStats, Lease, Pool, freshness};
use rnkit_core::Hook;
use rnkit_view::{Alignment, Attributes, IntoText, Layer, NativeHook, Node, Prop, SizeExt, View};
#[cfg(not(rnkit_vm_guest))]
use std::cell::RefCell;
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
}

/// Immutable creation parameters of the native control.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Frame {
    pub width: u16,
    pub height: u16,
    pub fit: ImageFit,
    pub alt: String,
    /// Only the shape counts. The foreground color fills it.
    pub tint: bool,
}

/// An update is a separate native property so the view survives source changes.
/// The number is from [`status::token`] when the view wants to hear that
/// the picture arrived, and zero otherwise.
#[derive(Debug)]
pub struct Source(pub String, pub u64);

#[derive(Clone, Debug)]
pub struct Request {
    pub url: String,
    pub width: u32,
    pub height: u32,
    pub fit: ImageFit,
    /// The number of the source. Loads of one picture are shared whoever
    /// waits, so it is no part of what makes two requests equal.
    pub watch: u64,
}
impl PartialEq for Request {
    fn eq(&self, other: &Self) -> bool {
        (&self.url, self.width, self.height, self.fit)
            == (&other.url, other.width, other.height, other.fit)
    }
}
impl Eq for Request {}
impl std::hash::Hash for Request {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (&self.url, self.width, self.height, self.fit).hash(state)
    }
}

impl Frame {
    /// Bound thumbnail dimensions, including on very high density displays.
    pub fn request(&self, source: &Source, scale: f64) -> Option<Request> {
        let request = self.valid(source, scale);
        if request.is_none() {
            // A source that no platform can load has failed already.
            status::settle(source.1, false);
        }
        request
    }
    fn valid(&self, source: &Source, scale: f64) -> Option<Request> {
        let url = source.0.trim();
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        let url = if url.starts_with("assets/") || url.starts_with(rnkit_asset::PACKAGE) {
            rnkit_asset::image_path(url)?
        } else if supported(url) {
            url.to_owned()
        } else {
            return None;
        };
        let factor = scale.min(4096.0 / f64::from(self.width.max(self.height)));
        let pixels = |v| (f64::from(v) * factor).round().max(1.0) as u32;
        Some(Request {
            url,
            width: pixels(self.width),
            height: pixels(self.height),
            fit: self.fit,
            watch: source.1,
        })
    }
}
fn supported(url: &str) -> bool {
    if url.chars().any(|c| c.is_ascii_control() || c == '\\') {
        return false;
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    if url.starts_with("blob:") {
        return true;
    }
    let Some((scheme, rest)) = url.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    scheme == "https"
        || (scheme == "http"
            && matches!(authority.split(':').next(), Some("127.0.0.1" | "localhost")))
}

/// Name an image that ships inside the library package calling this macro.
/// List the same path under `[package.metadata.rnkit] images` in that
/// package's Cargo.toml. Every app that depends on it then bundles the file.
///
/// ```
/// # use rnkit_image::{asset, image};
/// let star = image(asset!("assets/star.png"));
/// ```
#[macro_export]
macro_rules! asset {
    ($path:literal) => {
        concat!("crate:", env!("CARGO_PKG_NAME"), "/", $path)
    };
}

#[must_use]
pub struct Image {
    source: Prop<String>,
    fit: ImageFit,
    alt: String,
    tint: bool,
    loaded: Option<Rc<dyn Fn(bool)>>,
    attributes: Attributes,
}

/// One image that tells its screen when a picture has arrived.
struct Watch {
    /// The number of the load that is on its way.
    token: Cell<u64>,
    // The answer of a host comes to a guest in a turn of its own.
    #[cfg(rnkit_vm_guest)]
    told: Rc<dyn Fn(bool)>,
    #[cfg(rnkit_vm_guest)]
    owner: Option<rnkit_lifecycle::Updater>,
    // A picture from the cache arrives while the screen is being drawn. The
    // screen hears of it in the next turn of the UI thread.
    #[cfg(not(rnkit_vm_guest))]
    arrived: Rc<RefCell<Vec<bool>>>,
    #[cfg(not(rnkit_vm_guest))]
    later: rnkit_dispatch::Subscription,
}
impl Watch {
    fn new(told: Rc<dyn Fn(bool)>) -> Rc<Self> {
        let owner = rnkit_lifecycle::try_updater();
        #[cfg(not(rnkit_vm_guest))]
        let arrived = Rc::new(RefCell::new(Vec::new()));
        Rc::new(Self {
            #[cfg(not(rnkit_vm_guest))]
            later: {
                let arrived = arrived.clone();
                rnkit_dispatch::Subscription::new(move || {
                    for loaded in arrived.take() {
                        tell(&owner, &told, loaded);
                    }
                })
            },
            #[cfg(not(rnkit_vm_guest))]
            arrived,
            #[cfg(rnkit_vm_guest)]
            told,
            #[cfg(rnkit_vm_guest)]
            owner,
            token: Cell::new(0),
        })
    }
    /// A source is on its way to the platform. Give it a number to answer.
    fn begin(self: &Rc<Self>) -> u64 {
        self.end();
        let watch = Rc::downgrade(self);
        let hear = move |token: u64, loaded: bool| {
            if let Some(watch) = watch.upgrade()
                && watch.token.get() == token
            {
                watch.token.set(0);
                #[cfg(not(rnkit_vm_guest))]
                {
                    watch.arrived.borrow_mut().push(loaded);
                    watch.later.waker().wake();
                }
                #[cfg(rnkit_vm_guest)]
                tell(&watch.owner, &watch.told, loaded);
            }
        };
        // The pool of the platform answers. A development guest has none:
        // its host has, and answers through the device channel.
        #[cfg(not(rnkit_vm_guest))]
        let token = {
            let token = status::token();
            status::wait(token, move |loaded| hear(token, loaded));
            token
        };
        #[cfg(rnkit_vm_guest)]
        let token = {
            use rnkit_platform::device::{Response, guest};
            let slot = Rc::new(Cell::new(0));
            let own = slot.clone();
            let token = guest::expect(Box::new(move |response| {
                hear(own.get(), response == Response::Done)
            }));
            slot.set(token);
            token
        };
        self.token.set(token);
        token
    }
    fn end(&self) {
        let token = self.token.replace(0);
        #[cfg(not(rnkit_vm_guest))]
        status::forget(token);
        #[cfg(rnkit_vm_guest)]
        rnkit_platform::device::guest::forget(token);
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        self.end();
    }
}
/// Keep the answer inside the screen that asked, and draw its changes.
fn tell(owner: &Option<rnkit_lifecycle::Updater>, told: &Rc<dyn Fn(bool)>, loaded: bool) {
    match owner {
        Some(owner) => drop(owner.run(|| told(loaded))),
        None => told(loaded),
    }
}

/// A square of 48 logical units by default. A reactive source may switch
/// between network URLs and images listed in the app manifest, such as
/// `image("assets/cover.png")`.
#[cfg_attr(debug_assertions, track_caller)]
pub fn image(source: impl IntoText) -> Image {
    Image {
        source: source.into_text(),
        fit: ImageFit::default(),
        alt: String::new(),
        tint: false,
        loaded: None,
        attributes: Attributes::at_caller(),
    }
    .size(48)
}

/// An image of one color, 24 logical units on each side by default. Only its
/// shape counts: it takes the color of the button around it, or the one that
/// `foreground` sets.
#[cfg_attr(debug_assertions, track_caller)]
pub fn icon(source: impl IntoText) -> Image {
    Image {
        tint: true,
        fit: ImageFit::Contain,
        ..image(source)
    }
    .size(24)
}
impl Image {
    pub fn size(self, size: u16) -> Self {
        self.dimensions(size, size)
    }
    pub fn dimensions(mut self, width: u16, height: u16) -> Self {
        self.attributes.layout.fill_width = false;
        self.attributes.layout.fill_height = false;
        self.attributes.layout.min_width = width.max(1);
        self.attributes.layout.min_height = height.max(1);
        self
    }
    /// The color of an [`icon`]. A picture keeps its own colors.
    pub fn foreground(mut self, color: impl rnkit_view::IntoColor) -> Self {
        if self.tint {
            self.attributes.foreground = Some(color.into_color());
        }
        self
    }
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }
    pub fn alt(mut self, description: impl Into<String>) -> Self {
        self.alt = description.into();
        self
    }
    /// Hear when the picture has arrived (`true`) or could not be loaded
    /// (`false`): no network, no such file, not a picture. It is told once
    /// for each source, also for a picture that was loaded before.
    ///
    /// ```ignore
    /// let loaded = state(|| None);
    /// image(url).on_load(move |ok| loaded.set(Some(ok)))
    /// ```
    pub fn on_load(mut self, told: impl Fn(bool) + 'static) -> Self {
        self.loaded = Some(Rc::new(told));
        self
    }
}
impl rnkit_view::SurfaceExt for Image {}
impl SizeExt for Image {
    fn bind_dimensions(mut self, read: impl Fn() -> (u16, u16) + 'static) -> Self {
        // Reserve space and request the right initial thumbnail before the
        // reactive hook runs. Avoid replacing the image source on resize.
        let (w, h) = read();
        self = self.dimensions(w, h);
        if rnkit_view::LIVE_SIZING {
            self.attributes.native.push(NativeHook::bound(read, |size| {
                Hook::new(rnkit_view::BoundSize {
                    width: size.0.max(1),
                    height: Some(size.1.max(1)),
                })
            }));
        }
        self
    }
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for Image {
    fn into_node(mut self) -> Node {
        let frame = Frame {
            width: self.attributes.layout.min_width.max(1),
            height: self.attributes.layout.min_height.max(1),
            fit: self.fit,
            alt: self.alt,
            tint: self.tint,
        };
        let source = match (self.source, self.loaded.map(Watch::new)) {
            (Prop::Fixed(s), None) => NativeHook::Once(Hook::new(Source(s, 0))),
            (Prop::Dynamic(read), None) => {
                NativeHook::bound(read, |s| Hook::new(Source((*s).clone(), 0)))
            }
            // The hook keeps the watch for as long as the image lives.
            (Prop::Fixed(s), Some(watch)) => {
                NativeHook::bound(|| (), move |_| Hook::new(Source(s.clone(), watch.begin())))
            }
            (Prop::Dynamic(read), Some(watch)) => NativeHook::bound(read, move |s| {
                Hook::new(Source((*s).clone(), watch.begin()))
            }),
        };
        let around = self.attributes.rounded();
        self.attributes.native.insert(0, source);
        let view = Node::Native {
            create: Hook::new(frame),
            tinted: self.tint,
            attributes: self.attributes,
        };
        match around {
            Some(attributes) => Node::Overlay {
                children: vec![Layer::from(view)],
                alignment: Alignment::Center,
                attributes,
            },
            None => view,
        }
    }
}
