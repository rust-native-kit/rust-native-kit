//! Native overlay sizing shared by AppKit and UIKit.
#[cfg(target_os = "ios")]
use objc2::MainThreadOnly;
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_app_kit::NSView as View;
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSLayoutConstraint, NSLayoutGuide as LayoutGuide};
use objc2_foundation::MainThreadMarker;
#[cfg(target_os = "ios")]
use objc2_ui_kit::{NSLayoutConstraint, UILayoutGuide as LayoutGuide, UIView as View};
use rnkit_layout::{Alignment, Insets, Position};

/// Persistent constraints keep AppKit's hit-test and accessibility frames
/// in sync when a view moves, even across a subsequent layout pass.
#[cfg(target_os = "macos")]
pub struct Anchors {
    x: Retained<NSLayoutConstraint>,
    y: Retained<NSLayoutConstraint>,
    origin: (f64, f64),
    direction: f64,
}

#[cfg(target_os = "macos")]
impl Anchors {
    pub fn translate(&self, value: rnkit_layout::Point) {
        self.x
            .setConstant(self.origin.0 + self.direction * f64::from(value.x()));
        self.y.setConstant(self.origin.1 + f64::from(value.y()));
    }
}

// A uniform constant inset is folded into each child's original constraints.
// In other cases a single guide owns the content rectangle. Its four edge
// constants can be updated without rebuilding constraints or moving subviews.
struct Content {
    guide: Retained<LayoutGuide>,
    edges: [Retained<NSLayoutConstraint>; 4],
}

impl Content {
    fn new(view: &View) -> Self {
        #[cfg(target_os = "macos")]
        let guide = LayoutGuide::new();
        #[cfg(target_os = "ios")]
        let guide = LayoutGuide::new(view.mtm());
        view.addLayoutGuide(&guide);
        let edges = [
            guide
                .leadingAnchor()
                .constraintEqualToAnchor(&view.leadingAnchor()),
            guide.topAnchor().constraintEqualToAnchor(&view.topAnchor()),
            view.trailingAnchor()
                .constraintEqualToAnchor(&guide.trailingAnchor()),
            view.bottomAnchor()
                .constraintEqualToAnchor(&guide.bottomAnchor()),
        ];
        for edge in &edges {
            edge.setActive(true);
        }
        for dimension in [guide.widthAnchor(), guide.heightAnchor()] {
            dimension
                .constraintGreaterThanOrEqualToConstant(0.)
                .setActive(true);
        }
        Self { guide, edges }
    }

    fn update(&self, padding: Insets) {
        for (edge, length) in
            self.edges
                .iter()
                .zip([padding.start, padding.top, padding.end, padding.bottom])
        {
            let length = f64::from(length);
            if edge.constant() != length {
                edge.setConstant(length);
            }
        }
    }
}

pub struct Overlay {
    pub view: Retained<View>,
    fitted: bool,
    inset: Insets,
    content: Option<Box<Content>>,
}

impl Overlay {
    pub fn new(mtm: MainThreadMarker, padding: u16) -> Self {
        Self::with_layout(
            mtm,
            rnkit_layout::Layout {
                padding,
                ..Default::default()
            },
        )
    }
    pub fn with_layout(mtm: MainThreadMarker, layout: rnkit_layout::Layout) -> Self {
        let padding = layout.padding;
        let view = crate::passive::Passive::create(mtm, layout.passive);
        let inset = f64::from(padding);
        // Choose the smallest size satisfying the children's intrinsic sizes,
        // container minima and padding. Empty overlays still own their padding.
        for dimension in [view.widthAnchor(), view.heightAnchor()] {
            if inset > 0. {
                dimension
                    .constraintGreaterThanOrEqualToConstant(2. * inset)
                    .setActive(true);
            }
            let fit = dimension.constraintEqualToConstant(2. * inset);
            fit.setPriority(1.);
            fit.setActive(true);
        }
        Self {
            view,
            fitted: layout.fit.is_some(),
            inset: Insets::all(padding),
            content: None,
        }
    }

    /// The first call precedes child attachment. Further updates can come
    /// from any binding while the overlay stays mounted.
    pub fn set_content_insets(&mut self, padding: Insets) {
        debug_assert_eq!(self.inset, Insets::default());
        self.content
            .get_or_insert_with(|| Box::new(Content::new(&self.view)))
            .update(padding);
    }

    /// A hidden page leaves the hierarchy and loses the constraints to
    /// its parent. First presentation and system-back updates can also
    /// reach this method with the page already in place.
    pub fn restore_page(&self, page: &View) {
        #[cfg(target_os = "macos")]
        // SAFETY: Both page and parent are retained by the main-thread
        // renderer during this call. No teardown is in progress.
        let parent = unsafe { page.superview() };
        #[cfg(target_os = "ios")]
        let parent = page.superview();
        if parent.is_none() {
            self.attach(
                page,
                Alignment::Center,
                Insets::default(),
                true,
                true,
                [false; 2],
            );
        }
    }

    pub fn add(&self, child: &View, placement: Alignment, edges: Insets) -> LayerAnchors {
        self.add_sized(child, placement, edges, false, false)
    }

    pub fn add_sized(
        &self,
        child: &View,
        placement: Alignment,
        edges: Insets,
        fill_width: bool,
        fill_height: bool,
    ) -> LayerAnchors {
        self.add_bounded(child, placement, edges, fill_width, fill_height, [false; 2])
    }

    pub fn add_bounded(
        &self,
        child: &View,
        placement: Alignment,
        edges: Insets,
        fill_width: bool,
        fill_height: bool,
        bounded: [bool; 2],
    ) -> LayerAnchors {
        // These low-priority fitting constraints belong to the child
        // itself. They survive removal from its parent, so install them
        // only at creation, never when restoring a retained page.
        for dimension in [child.widthAnchor(), child.heightAnchor()] {
            let fit = dimension.constraintEqualToConstant(0.);
            fit.setPriority(1.);
            fit.setActive(true);
        }
        self.attach(child, placement, edges, fill_width, fill_height, bounded)
    }

    fn attach(
        &self,
        child: &View,
        placement: Alignment,
        edges: Insets,
        fill_width: bool,
        fill_height: bool,
        bounded: [bool; 2],
    ) -> LayerAnchors {
        let parent = &self.view;
        let inset = self.inset;
        parent.addSubview(child);
        macro_rules! anchor {
            ($name:ident) => {
                match &self.content {
                    Some(content) => content.guide.$name(),
                    None => parent.$name(),
                }
            };
        }
        let (start, top, end, bottom) = (
            f64::from(edges.start) + f64::from(inset.start),
            f64::from(edges.top) + f64::from(inset.top),
            f64::from(edges.end) + f64::from(inset.end),
            f64::from(edges.bottom) + f64::from(inset.bottom),
        );
        for (outer, inner, margins, fill, limited) in [
            (
                anchor!(widthAnchor),
                child.widthAnchor(),
                start + end,
                fill_width,
                bounded[0],
            ),
            (
                anchor!(heightAnchor),
                child.heightAnchor(),
                top + bottom,
                fill_height,
                bounded[1],
            ),
        ] {
            if self.fitted {
                continue;
            }
            outer
                .constraintGreaterThanOrEqualToAnchor_constant(&inner, margins)
                .setActive(true);
            if fill {
                let stretch = outer.constraintEqualToAnchor_constant(&inner, margins);
                // A capped child cannot shrink the window. The root tracks
                // live resize at priority 499 on AppKit.
                stretch.setPriority(if limited { 480. } else { 999. });
                stretch.setActive(true);
            }
        }
        #[cfg(target_os = "ios")]
        let rtl = parent.effectiveUserInterfaceLayoutDirection()
            == objc2_ui_kit::UIUserInterfaceLayoutDirection::RightToLeft;
        #[cfg(target_os = "macos")]
        let rtl = parent.userInterfaceLayoutDirection()
            == objc2_app_kit::NSUserInterfaceLayoutDirection::RightToLeft;
        let (left, right) = if rtl { (end, start) } else { (start, end) };
        let x = match placement.horizontal() {
            Position::Start if placement == Alignment::TopLeft => child
                .leftAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(leftAnchor), left),
            Position::Start => child
                .leadingAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(leadingAnchor), start),
            Position::Center => child
                .centerXAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(centerXAnchor), (left - right) * 0.5),
            Position::End => child
                .trailingAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(trailingAnchor), -end),
        };
        let y = match placement.vertical() {
            Position::Start => child
                .topAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(topAnchor), top),
            Position::Center => child
                .centerYAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(centerYAnchor), (top - bottom) * 0.5),
            Position::End => child
                .bottomAnchor()
                .constraintEqualToAnchor_constant(&*anchor!(bottomAnchor), -bottom),
        };
        x.setActive(true);
        y.setActive(true);
        #[cfg(target_os = "macos")]
        {
            let logical =
                placement != Alignment::TopLeft && placement.horizontal() != Position::Center;
            Anchors {
                origin: (x.constant(), y.constant()),
                x,
                y,
                direction: if logical && rtl { -1.0 } else { 1.0 },
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub type LayerAnchors = Anchors;
#[cfg(target_os = "ios")]
pub type LayerAnchors = ();
