//! Optional decorations on native containers. Combine with pressable to
//! design a custom action while retaining native focus and accessibility.
use crate::{
    Attributes, Hook, IntoColor, IntoLength, IntoRadius, NativeHook, Overlay, Prop, Stack,
    SurfaceExt,
};
mod padding;
use padding::Padding;
use rnkit_layout::{ContentLayout, Insets, Position};
use rnkit_style::{Color, Decoration, LinearGradient};

pub trait IntoGradient {
    #[doc(hidden)]
    fn into_gradient(self) -> Prop<Option<LinearGradient>>;
}
impl IntoGradient for LinearGradient {
    fn into_gradient(self) -> Prop<Option<LinearGradient>> {
        Prop::Fixed(Some(self))
    }
}
impl<F, T> IntoGradient for F
where
    F: Fn() -> T + 'static,
    T: Into<Option<LinearGradient>>,
{
    fn into_gradient(self) -> Prop<Option<LinearGradient>> {
        Prop::Dynamic(Box::new(move || self().into()))
    }
}

/// The width of a border. It moves the content and the corners inside it.
#[derive(Clone)]
enum Stroke {
    Fixed(u16),
    Dynamic(std::rc::Rc<dyn Fn() -> u16>),
}
impl Stroke {
    fn read(&self) -> u16 {
        match self {
            Self::Fixed(width) => *width,
            Self::Dynamic(read) => read(),
        }
    }
    fn dynamic(&self) -> bool {
        matches!(self, Self::Dynamic(_))
    }
}

#[derive(Default)]
pub(crate) struct Layers {
    padding: Option<Padding>,
    safe: Option<SafePadding>,
    /// The app chose the horizontal and vertical padding itself.
    padded: [bool; 2],
    gap: Option<Box<dyn Fn() -> u16>>,
    align: Position,
    border: Option<(Stroke, Prop<Color>)>,
    gradient: Option<Prop<Option<LinearGradient>>>,
    elevation: Option<Prop<u16>>,
    pub(crate) corners: Option<[u16; 4]>,
    continuous: bool,
    shadow: Option<rnkit_style::SurfaceShadow>,
    clip: bool,
}

impl Stack {
    /// Space between adjacent children. A bound gap leaves each native
    /// control (and an active editor's selection) in place.
    pub fn gap(mut self, value: impl IntoLength) -> Self {
        match value.into_length() {
            Prop::Fixed(n) => {
                self.attributes.layout.gap = n;
                if let Some(layers) = self.attributes.layers.as_mut() {
                    layers.gap = None;
                }
            }
            Prop::Dynamic(get) => {
                self.attributes.layout.gap = 0;
                self.attributes
                    .layers
                    .get_or_insert_with(Default::default)
                    .gap = Some(get);
            }
        }
        self
    }
    pub fn padding(mut self, value: impl IntoLength) -> Self {
        self.attributes.set_padding(value.into_length());
        self
    }

    /// For a column, Start and End follow the reading direction. For a row
    /// they mean top and bottom. Grow weights still apply on the main axis.
    pub fn align(mut self, value: Position) -> Self {
        self.attributes
            .layers
            .get_or_insert_with(Default::default)
            .align = value;
        self
    }
}

// Resolve once per container, in logical start/end order. A safe edge is
// a minimum, so padding(16).safe_bottom() does not add 16 to a 34pt inset.
struct SafePadding {
    window: crate::Environment,
    top: bool,
    bottom: bool,
    horizontal: bool,
}

impl SafePadding {
    fn of(attrs: &mut Attributes) -> &mut Self {
        crate::screen::take_edges();
        attrs.places_edges = true;
        attrs
            .layers
            .get_or_insert_with(Default::default)
            .safe
            .get_or_insert_with(|| Self {
                window: crate::environment(),
                top: false,
                bottom: false,
                horizontal: false,
            })
    }

    fn apply(&self, p: &mut Insets) {
        crate::screen::take_edges();
        self.window
            .clear_of_bars([self.top, self.bottom, self.horizontal], p);
    }
}

/// Internal spacing in logical units. The last setting on each edge wins.
pub trait PaddingExt: SurfaceExt {
    /// Keep content inside the window's safe area on all edges. Use on
    /// the outer container, once per edge. Backgrounds stay edge to edge.
    ///
    /// The outermost container of a screen does this on its own, as long as
    /// nothing in that screen uses this or another `safe_` method, reads
    /// `environment().safe_area()` or is `edge_to_edge`.
    fn safe_area(self) -> Self {
        self.safe_top().safe_bottom().safe_horizontal()
    }
    /// Use at least the status bar / cutout inset as top padding.
    fn safe_top(mut self) -> Self {
        SafePadding::of(self.attributes()).top = true;
        self
    }
    /// Use at least the home indicator inset as bottom padding.
    fn safe_bottom(mut self) -> Self {
        SafePadding::of(self.attributes()).bottom = true;
        self
    }
    /// Keep both sides clear of cutouts, including in landscape.
    fn safe_horizontal(mut self) -> Self {
        SafePadding::of(self.attributes()).horizontal = true;
        self
    }
    fn padding_x(mut self, amount: impl IntoLength) -> Self {
        self.attributes().set_axis(0, amount.into_length());
        self
    }
    fn padding_y(mut self, amount: impl IntoLength) -> Self {
        self.attributes().set_axis(1, amount.into_length());
        self
    }
    /// Start and end are logical edges. Top and bottom are physical edges.
    fn padding_edges(
        mut self,
        start: impl IntoLength,
        top: impl IntoLength,
        end: impl IntoLength,
        bottom: impl IntoLength,
    ) -> Self {
        let layers = self
            .attributes()
            .layers
            .get_or_insert_with(Default::default);
        layers.padded = [true; 2];
        layers.padding = Some(Padding::edges(
            start.into_length(),
            top.into_length(),
            end.into_length(),
            bottom.into_length(),
        ));
        self
    }
}
impl PaddingExt for Stack {}
impl PaddingExt for Overlay {}

/// On containers, padding starts inside the border. Use a decorated view
/// as the content of a custom pressable instead of restyling an OS button.
pub trait DecorationExt: SurfaceExt {
    /// Physical corners in clockwise order, starting at the top left.
    fn radius_edges(
        mut self,
        top_left: u16,
        top_right: u16,
        bottom_right: u16,
        bottom_left: u16,
    ) -> Self {
        let a = self.attributes();
        a.radius = None;
        a.layers.get_or_insert_with(Default::default).corners =
            Some([top_left, top_right, bottom_right, bottom_left]);
        self
    }
    /// Prefer continuous corner curves where supported by the host.
    fn continuous_corners(mut self) -> Self {
        self.attributes()
            .layers
            .get_or_insert_with(Default::default)
            .continuous = true;
        self
    }
    /// A shadow in logical units. Positive offsets point right and down.
    fn shadow(mut self, color: impl Into<rnkit_style::Rgba>, blur: u16, x: i16, y: i16) -> Self {
        self.attributes()
            .layers
            .get_or_insert_with(Default::default)
            .shadow = Some(rnkit_style::SurfaceShadow {
            argb: color.into().argb(),
            blur,
            x,
            y,
        });
        self
    }

    /// A stroke inside the box. Both values can follow a state. A changing
    /// width also moves the content, so animate the color where that is enough.
    fn border(mut self, width: impl IntoLength, color: impl IntoColor) -> Self {
        let stroke = match width.into_length() {
            Prop::Fixed(0) => None,
            Prop::Fixed(width) => Some(Stroke::Fixed(width)),
            Prop::Dynamic(read) => Some(Stroke::Dynamic(read.into())),
        };
        self.attributes()
            .layers
            .get_or_insert_with(Default::default)
            .border = stroke.map(|stroke| (stroke, color.into_color()));
        self
    }
    /// A dynamic gradient may return None to reveal the solid background.
    fn gradient(mut self, fill: impl IntoGradient) -> Self {
        self.attributes().set_gradient(fill.into_gradient());
        self
    }
    /// Logical elevation. Native shadow shape, blur and clipping follow
    /// the host. Reserve room inside a clipping ancestor when needed.
    fn elevation(mut self, height: impl IntoRadius) -> Self {
        self.attributes()
            .layers
            .get_or_insert_with(Default::default)
            .elevation = Some(height.into_radius());
        self
    }
    /// Cut everything inside at the edge of the box, with its radius. Without
    /// it a child can reach over the edge. Apple platforms cut the shadow of
    /// the same box as well, so put `elevation` on a box around it.
    fn clip(mut self) -> Self {
        self.attributes()
            .layers
            .get_or_insert_with(Default::default)
            .clip = true;
        self
    }
}
impl DecorationExt for Stack {}
impl DecorationExt for Overlay {}

fn dynamic<T>(p: &Option<Prop<T>>) -> bool {
    matches!(p, Some(Prop::Dynamic(_)))
}
fn resolve<T: Copy>(p: &Prop<T>) -> T {
    match p {
        Prop::Fixed(x) => *x,
        Prop::Dynamic(read) => read(),
    }
}

/// Space around the title of a button that has a background, border, gradient
/// or shadow, unless the app sets its own.
const BUTTON_PADDING: [u16; 2] = [16, 10];

impl Attributes {
    #[doc(hidden)]
    pub fn pad(&mut self, amount: impl IntoLength) {
        self.set_padding(amount.into_length());
        self.layers.get_or_insert_with(Default::default).padded = [true; 2];
    }

    /// A drawn button needs room around its title. A side that has an exact
    /// size keeps it: padding there could only cut the title off.
    pub(crate) fn button_padding(&mut self) {
        let drawn = self.background.is_some()
            || self.layers.as_ref().is_some_and(|layers| {
                layers.border.is_some()
                    || layers.gradient.is_some()
                    || layers.elevation.is_some()
                    || layers.corners.is_some()
                    || layers.continuous
                    || layers.shadow.is_some()
                    || layers.clip
            });
        if !drawn {
            return;
        }
        let mut sized = [
            self.layout.fixed_width,
            self.layout.fixed_height || self.layout.fill_height,
        ];
        for hook in &self.native {
            if let NativeHook::Bound(read) = hook
                && let Some(size) = rnkit_reactive::untracked(read).get::<rnkit_layout::BoundSize>()
            {
                sized[0] = true;
                sized[1] |= size.height.is_some();
            }
        }
        let padded = self.layers.as_ref().map_or([false; 2], |l| l.padded);
        for (axis, amount) in BUTTON_PADDING.into_iter().enumerate() {
            if !padded[axis] && !sized[axis] {
                self.set_axis(axis, Prop::Fixed(amount));
            }
        }
    }

    pub(crate) fn set_gradient(&mut self, fill: Prop<Option<LinearGradient>>) {
        self.layers.get_or_insert_with(Default::default).gradient = Some(fill);
    }

    /// A field with a border or background needs room around its words, also
    /// when its width is given.
    #[doc(hidden)]
    pub fn field_padding(&mut self) {
        let drawn = self.background.is_some()
            || self
                .layers
                .as_ref()
                .is_some_and(|layers| layers.border.is_some() || layers.gradient.is_some());
        if !drawn {
            return;
        }
        let tall = self.layout.fixed_height || self.layout.fill_height;
        let padded = self.layers.as_ref().map_or([false; 2], |l| l.padded);
        for (axis, amount) in [12, 10].into_iter().enumerate() {
            if !padded[axis] && !(axis == 1 && tall) {
                self.set_axis(axis, Prop::Fixed(amount));
            }
        }
    }

    /// A fill that can be absent.
    pub(crate) fn optional_fill(&mut self, read: impl Fn() -> Option<LinearGradient> + 'static) {
        let layers = self.layers.get_or_insert_with(Default::default);
        if layers.gradient.is_none() {
            layers.gradient = Some(Prop::Dynamic(Box::new(read)));
        }
    }

    /// Take what is drawn around the content of a button, and its padding. The
    /// result fills the button. Size, motion and the rest stay behind.
    pub(crate) fn take_surface(&mut self) -> Option<Self> {
        let padding = std::mem::take(&mut self.layout.padding);
        if self.layers.is_none()
            && self.background.is_none()
            && self.radius.is_none()
            && padding == 0
        {
            return None;
        }
        let mut surface = Self {
            #[cfg(all(feature = "live", debug_assertions))]
            caller: self.caller,
            layers: self.layers.take(),
            background: self.background.take(),
            radius: self.radius.take(),
            ..Default::default()
        };
        surface.layout.padding = padding;
        surface.layout.stretch_width();
        surface.layout.stretch_height();
        surface.decorate();
        Some(surface)
    }

    /// Split a native button into its own part and a frame for the border,
    /// gradient and shadow. Padding stays on the button, which keeps it in the
    /// press area. A frame without any of these is None.
    #[doc(hidden)]
    pub fn button_frame(&mut self) -> Option<Self> {
        self.button_padding();
        let mut layers = self.layers.take();
        let padding = layers.as_mut().and_then(|layers| layers.padding.take());
        let base = Insets::all(std::mem::take(&mut self.layout.padding));
        match padding {
            Some(padding) if padding.dynamic() => self.native.insert(
                0,
                NativeHook::bound(
                    move || ContentLayout {
                        padding: padding.read(),
                        ..Default::default()
                    },
                    |s| Hook::new(*s),
                ),
            ),
            fixed => {
                let padding = fixed.as_ref().map_or(base, Padding::read);
                if padding != Insets::default() {
                    self.native.insert(
                        0,
                        NativeHook::Once(Hook::new(ContentLayout {
                            padding,
                            ..Default::default()
                        })),
                    );
                }
            }
        }
        let layers = layers.filter(|layers| {
            layers.border.is_some()
                || layers.gradient.is_some()
                || layers.elevation.is_some()
                || layers.corners.is_some()
                || layers.continuous
                || layers.shadow.is_some()
                || layers.clip
        })?;
        // Both the frame and the button need the corners.
        let stroke = layers
            .border
            .as_ref()
            .map_or(Stroke::Fixed(0), |(width, _)| width.clone());
        let (outer, inner) = match self.radius.take() {
            None => (None, None),
            Some(Prop::Fixed(n)) if !stroke.dynamic() => (
                Some(Prop::Fixed(n)),
                Some(Prop::Fixed(n.saturating_sub(stroke.read()))),
            ),
            Some(radius) => {
                let radius = std::rc::Rc::new(radius);
                let same = radius.clone();
                (
                    Some(Prop::Dynamic(
                        Box::new(move || resolve(&radius)) as Box<dyn Fn() -> u16>
                    )),
                    Some(Prop::Dynamic(Box::new(move || {
                        resolve(&same).saturating_sub(stroke.read())
                    })
                        as Box<dyn Fn() -> u16>)),
                )
            }
        };
        self.radius = inner;
        self.layers = Some(layers);
        let background = self.background.take();
        let content = std::mem::take(&mut self.native);
        let (moving, own): (Vec<_>, Vec<_>) = content
            .into_iter()
            .partition(|hook| matches!(hook, NativeHook::Motion(_)));
        self.native = own;
        let mut frame = Self {
            #[cfg(all(feature = "live", debug_assertions))]
            caller: self.caller,
            layers: self.layers.take(),
            layout: std::mem::take(&mut self.layout),
            allocated: std::mem::take(&mut self.allocated),
            radius: outer,
            native: moving,
            ..Default::default()
        };
        self.background = background;
        self.layout.stretch_width();
        self.layout.stretch_height();
        frame.decorate();
        Some(frame)
    }

    /// Take the size and everything that is drawn around a native editor.
    /// None when the app set nothing to draw. The rest stays on the editor,
    /// which then fills the returned container.
    #[doc(hidden)]
    pub fn surface(&mut self) -> Option<Self> {
        if self.layers.is_none()
            && self.background.is_none()
            && self.radius.is_none()
            && self.layout.padding == 0
        {
            return None;
        }
        let (outer, inner) = std::mem::take(&mut self.native)
            .into_iter()
            .partition(|hook| match hook {
                NativeHook::Motion(_) | NativeHook::Pointer(_) => true,
                // A bound size belongs to the box that the app can see.
                NativeHook::Bound(read) => rnkit_reactive::untracked(read)
                    .get::<rnkit_layout::BoundSize>()
                    .is_some(),
                _ => false,
            });
        self.native = inner;
        let mut frame = Self {
            #[cfg(all(feature = "live", debug_assertions))]
            caller: self.caller,
            layers: self.layers.take(),
            layout: std::mem::take(&mut self.layout),
            background: self.background.take(),
            radius: self.radius.take(),
            native: outer,
            ..Default::default()
        };
        self.layout.stretch_width();
        self.layout.stretch_height();
        frame.decorate();
        Some(frame)
    }

    /// Corners alone round a picture, which needs a box that cuts it.
    #[doc(hidden)]
    pub fn rounded(&mut self) -> Option<Self> {
        if self.background.is_some() || self.radius.is_none() {
            return self.translucent();
        }
        self.layers.get_or_insert_with(Default::default).clip = true;
        self.boxed()
    }

    /// The size of a picture or drawing is exact, and its own content must not
    /// widen the box.
    fn boxed(&mut self) -> Option<Self> {
        let layout = &mut self.layout;
        layout.fixed_width |= layout.min_width != 0 && !layout.fill_width;
        layout.fixed_height |= layout.min_height != 0 && !layout.fill_height;
        self.surface()
    }

    /// The box around a native view with a translucent background. The view
    /// itself can draw only a plain color.
    #[doc(hidden)]
    pub fn translucent(&mut self) -> Option<Self> {
        let layers = self.layers.as_ref()?;
        layers.gradient.as_ref()?;
        self.boxed()
    }

    #[doc(hidden)]
    pub fn decorate(&mut self) {
        let Some(layers) = self.layers.take() else {
            return;
        };
        let Layers {
            border,
            gradient,
            elevation,
            padding,
            gap,
            align,
            safe,
            padded: _,
            corners,
            continuous,
            shadow,
            clip,
        } = *layers;
        self.layout.shaped_surface = shadow.is_some() || (corners.is_some() && clip);
        let stroke = border
            .as_ref()
            .map_or(Stroke::Fixed(0), |(width, _)| width.clone());
        let tracked = safe.is_some()
            || gap.is_some()
            || stroke.dynamic()
            || padding.as_ref().is_some_and(Padding::dynamic);
        let initial_gap = self.layout.gap;
        let base = Insets::all(self.layout.padding);
        let content = move || ContentLayout {
            align,
            gap: gap.as_ref().map_or(initial_gap, |read| read()),
            padding: {
                let mut padding = padding.as_ref().map_or(base, Padding::read);
                if let Some(safe) = &safe {
                    safe.apply(&mut padding);
                }
                padding.inset(stroke.read())
            },
        };
        let custom = if tracked {
            self.layout.padding = 0;
            self.native
                .insert(0, NativeHook::bound(content, |s| Hook::new(*s)));
            true
        } else {
            let settings = content();
            let padding = settings.padding;
            let custom = padding != Insets::all(padding.start) || align != Position::Center;
            self.layout.padding = if custom { 0 } else { padding.start };
            if custom {
                self.native.insert(0, NativeHook::Once(Hook::new(settings)));
            }
            custom
        };
        if border.is_none()
            && gradient.is_none()
            && elevation.is_none()
            && !clip
            && corners.is_none()
            && !continuous
            && shadow.is_none()
        {
            return;
        }
        let background = self.background.take();
        let uniform = self.radius.take();
        let bound = dynamic(&background)
            || dynamic(&uniform)
            || dynamic(&gradient)
            || dynamic(&elevation)
            || border
                .as_ref()
                .is_some_and(|(width, color)| width.dynamic() || matches!(color, Prop::Dynamic(_)));
        let read = move || {
            let gradient = gradient.as_ref().and_then(resolve);
            Decoration {
                fill: if gradient.is_none() {
                    background.as_ref().map(resolve)
                } else {
                    None
                },
                gradient,
                border: border
                    .as_ref()
                    .map(|(width, color)| (width.read(), resolve(color)))
                    .filter(|(width, _)| *width > 0),
                radius: uniform.as_ref().map_or(0, resolve),
                corners,
                continuous,
                shadow,
                elevation: elevation.as_ref().map_or(0, resolve),
                clip,
            }
        };
        let hook = if bound {
            NativeHook::bound(read, |d| Hook::new(*d))
        } else {
            NativeHook::Once(Hook::new(read()))
        };
        self.native.insert(usize::from(custom), hook);
    }
}
