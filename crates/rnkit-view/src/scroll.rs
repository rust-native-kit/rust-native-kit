use super::{Attributes, Node, SizeExt, View};
use rnkit_layout::{
    AndroidScroll, Axis, IosScroll, MacScroll, PULLED, Refreshing, ScrollSpec, ScrollTarget,
    WindowsScroll,
};
use rnkit_reactive::{State, state};
use std::cell::OnceCell;

/// Position and available travel on the active axis in logical units.
/// Overscroll is clamped to the nearest edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollMetrics {
    pub offset: u32,
    pub max_offset: u32,
}

impl ScrollMetrics {
    /// A value in 0..=1 for a custom indicator on either axis.
    pub fn progress(self) -> f32 {
        if self.max_offset == 0 {
            0.
        } else {
            self.offset.min(self.max_offset) as f32 / self.max_offset as f32
        }
    }
}

#[doc(hidden)]
#[derive(Default)]
pub struct ScrollEvents {
    change: Option<Box<dyn Fn(ScrollMetrics)>>,
    start: Option<Box<dyn Fn()>>,
    end: Option<Box<dyn Fn()>>,
    pulled: Option<Box<dyn Fn()>>,
    previous: Option<ScrollMetrics>,
}
impl ScrollEvents {
    pub fn observed(&self) -> bool {
        self.change.is_some() || self.start.is_some() || self.end.is_some() || self.pulled.is_some()
    }

    pub fn receive(&mut self, offset: u32, max_offset: u32) {
        // Not a position: the person pulled the content down.
        if (offset, max_offset) == (PULLED, PULLED) {
            if let Some(pulled) = &self.pulled {
                pulled();
            }
            return;
        }
        let current = ScrollMetrics {
            offset: offset.min(max_offset),
            max_offset,
        };
        let old = self.previous.replace(current);
        if old == Some(current) {
            return;
        }
        if let Some(change) = &self.change {
            change(current);
        }
        // Entering an edge fires once. A bounce or a second report while
        // pinned there must not start another page load.
        if max_offset == 0 {
            return;
        }
        if current.offset == 0
            && old.is_some_and(|v| v.offset > 0)
            && let Some(start) = &self.start
        {
            start();
        }
        if current.offset == max_offset
            && old.is_none_or(|v| v.max_offset == 0 || v.offset < v.max_offset)
            && let Some(end) = &self.end
        {
            end();
        }
    }
}

/// Copyable, scoped command handle. Repeating a command after a manual
/// scroll works even if the last requested destination was identical.
#[derive(Clone, Copy)]
pub struct ScrollHandle(pub(crate) State<Option<ScrollTarget>>);
impl ScrollHandle {
    pub fn scroll_to_start(self) {
        self.scroll_to(0);
    }
    pub fn scroll_to_end(self) {
        let _ = self.0.try_set(Some(ScrollTarget::End));
    }
    pub fn scroll_to(self, offset: u32) {
        let _ = self.0.try_set(Some(ScrollTarget::Offset(offset)));
    }
}

#[must_use]
pub struct ScrollView {
    content: Box<Node>,
    spec: ScrollSpec,
    handle: OnceCell<ScrollHandle>,
    events: ScrollEvents,
    attributes: Attributes,
}

/// Scroll one already-composed child. Use list() for large data sets.
#[cfg_attr(debug_assertions, track_caller)]
pub fn scroll_view(content: impl View) -> ScrollView {
    ScrollView {
        content: Box::new(content.into_node()),
        spec: ScrollSpec {
            axis: Axis::Vertical,
            indicators: true,
            observe: false,
            ios: Default::default(),
            android: Default::default(),
            macos: Default::default(),
            windows: Default::default(),
        },
        handle: OnceCell::new(),
        events: ScrollEvents::default(),
        attributes: Attributes::at_caller(),
    }
    .viewport(300, 192)
}

impl super::SurfaceExt for ScrollView {}

impl ScrollView {
    pub fn ios(mut self, f: impl FnOnce(IosScroll) -> IosScroll) -> Self {
        self.spec.ios = f(self.spec.ios);
        self
    }
    pub fn android(mut self, f: impl FnOnce(AndroidScroll) -> AndroidScroll) -> Self {
        self.spec.android = f(self.spec.android);
        self
    }
    pub fn macos(mut self, f: impl FnOnce(MacScroll) -> MacScroll) -> Self {
        self.spec.macos = f(self.spec.macos);
        self
    }
    pub fn windows(mut self, f: impl FnOnce(WindowsScroll) -> WindowsScroll) -> Self {
        self.spec.windows = f(self.spec.windows);
        self
    }

    #[cfg(target_os = "ios")]
    pub fn bounces(self, enabled: bool) -> Self {
        self.ios(|s| s.bounces(enabled))
    }
    #[cfg(target_os = "ios")]
    pub fn delays_content_touches(self, enabled: bool) -> Self {
        self.ios(|s| s.delays_content_touches(enabled))
    }
    #[cfg(target_os = "ios")]
    pub fn can_cancel_content_touches(self, enabled: bool) -> Self {
        self.ios(|s| s.can_cancel_content_touches(enabled))
    }
    #[cfg(target_os = "ios")]
    pub fn directional_lock(self, enabled: bool) -> Self {
        self.ios(|s| s.directional_lock(enabled))
    }
    #[cfg(target_os = "android")]
    pub fn over_scroll_mode(self, mode: rnkit_layout::OverScrollMode) -> Self {
        self.android(|s| s.over_scroll_mode(mode))
    }
    #[cfg(target_os = "android")]
    pub fn nested_scrolling(self, enabled: bool) -> Self {
        self.android(|s| s.nested_scrolling(enabled))
    }
    #[cfg(target_os = "macos")]
    pub fn elasticity(self, enabled: bool) -> Self {
        self.macos(|s| s.elasticity(enabled))
    }
    #[cfg(windows)]
    pub fn chaining(self, enabled: bool) -> Self {
        self.windows(|s| s.chaining(enabled))
    }

    pub fn horizontal(mut self) -> Self {
        self.spec.axis = Axis::Horizontal;
        self
    }
    pub fn vertical(mut self) -> Self {
        self.spec.axis = Axis::Vertical;
        self
    }
    pub fn indicators(mut self, visible: bool) -> Self {
        self.spec.indicators = visible;
        self
    }
    /// Bounded viewport in logical units. The platform measures the content.
    pub fn viewport(mut self, width: u16, height: u16) -> Self {
        assert!(width > 0 && height > 0, "scroll viewport cannot be empty");
        self.attributes.layout.fill_width = false;
        self.attributes.layout.fill_height = false;
        self.attributes.layout.min_width = width;
        self.attributes.layout.min_height = height;
        self
    }
    /// Call during a screen or component build. Only requested handles
    /// allocate a state slot and command subscription.
    pub fn handle(&self) -> ScrollHandle {
        *self.handle.get_or_init(|| ScrollHandle(state(|| None)))
    }
    pub fn on_scroll(mut self, f: impl Fn(ScrollMetrics) + 'static) -> Self {
        self.events.change = Some(Box::new(f));
        self
    }
    pub fn on_reach_start(mut self, f: impl Fn() + 'static) -> Self {
        self.events.start = Some(Box::new(f));
        self
    }
    pub fn on_reach_end(mut self, f: impl Fn() + 'static) -> Self {
        self.events.end = Some(Box::new(f));
        self
    }
    /// The pull alone, for a view that brings the hook of [`Self::refresh`]
    /// in its own attributes, as a list does.
    #[doc(hidden)]
    pub fn on_pull(mut self, load: impl Fn() + 'static) -> Self {
        self.events.pulled = Some(Box::new(load));
        self.spec.android.refresh = true;
        self
    }
    /// Let the person pull the content down to load it again. `load` runs
    /// when they do. The platform shows its own sign of work for as long as
    /// `refreshing` is true, so set that state when the load starts and
    /// clear it when the load ends.
    ///
    /// ```ignore
    /// let loading = state(|| false);
    /// scroll_view(content).refresh(
    ///     move || loading.get(),
    ///     move || {
    ///         loading.set(true);
    ///         task(async move {
    ///             fetch().await;
    ///             loading.set(false);
    ///         });
    ///     },
    /// )
    /// ```
    ///
    /// iOS shows its refresh control and Android the swipe-to-refresh
    /// layout of AndroidX. A desktop and a browser have no such gesture and
    /// never call `load`.
    pub fn refresh(
        mut self,
        refreshing: impl Fn() -> bool + 'static,
        load: impl Fn() + 'static,
    ) -> Self {
        self.events.pulled = Some(Box::new(load));
        self.spec.android.refresh = true;
        self.attributes
            .native
            .push(super::NativeHook::bound(refreshing, |on| {
                rnkit_core::Hook::new(Refreshing(*on))
            }));
        self
    }
}

impl SizeExt for ScrollView {
    fn attributes(&mut self) -> &mut Attributes {
        &mut self.attributes
    }
}
impl View for ScrollView {
    fn into_node(mut self) -> Node {
        let layout = &mut self.attributes.layout;
        layout.min_width = layout.min_width.max(1);
        layout.min_height = layout.min_height.max(1);
        Node::Scroll {
            content: self.content,
            spec: ScrollSpec {
                observe: self.events.observed(),
                ..self.spec
            },
            events: self.events,
            request: self.handle.into_inner().map(|handle| handle.0),
            attributes: self.attributes,
        }
    }
}
