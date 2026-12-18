//! Declarative bundled and network images. The frame reserves its space before I/O.
mod pool;
pub use pool::{ImageCache, ImageCacheStats, Lease, Pool, freshness};
use rnkit_core::Hook;
use rnkit_view::{Attributes, IntoText, NativeHook, Node, Prop, SizeExt, View};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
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
#[derive(Debug)]
pub struct Source(pub String);

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Request {
    pub url: String,
    pub width: u32,
    pub height: u32,
    pub fit: ImageFit,
}

impl Frame {
    /// Bound thumbnail dimensions, including on very high density displays.
    pub fn request(&self, source: &Source, scale: f64) -> Option<Request> {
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
    attributes: Attributes,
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
        let source = match self.source {
            Prop::Fixed(s) => NativeHook::Once(Hook::new(Source(s))),
            Prop::Dynamic(read) => NativeHook::bound(read, |s| Hook::new(Source((*s).clone()))),
        };
        self.attributes.native.insert(0, source);
        Node::Native {
            create: Hook::new(frame),
            tinted: self.tint,
            attributes: self.attributes,
        }
    }
}
