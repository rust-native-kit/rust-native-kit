//! Page changes. WinUI refreshes a page by sliding it up while it fades in. An
//! app's own transition moves the old page as well.
use crate::motion::add;
use rnkit_renderer::{Animation, PagePose, PageSwitch, VisitKind};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Controls::{Canvas, Grid},
        DependencyObject, FrameworkElement,
        Media::{Animation::Storyboard, CompositeTransform, RectangleGeometry, Transform},
        UIElement, Visibility,
    },
    Windows::Foundation::{Point, Rect},
};
use std::{cell::Cell, rc::Rc};
use windows_core::{EventRevoker, Interface, Result};

struct Leaving {
    id: u64,
    tab: usize,
    element: FrameworkElement,
}

/// A change that waits for its next page.
pub(super) struct Swap {
    pub deck: u64,
    switch: PageSwitch,
    leaving: Option<Leaving>,
}

impl Swap {
    pub fn new(deck: u64, switch: PageSwitch) -> Self {
        Self {
            deck,
            switch,
            leaving: None,
        }
    }

    /// Returns whether the old page stays on screen until the transition ends.
    pub fn leave(&mut self, id: u64, tab: usize, element: FrameworkElement) -> bool {
        let stays = self.switch.transition.motion().is_some();
        if stays {
            self.leaving = Some(Leaving { id, tab, element });
        }
        stays
    }

    pub fn play(self, deck: &Grid, page: &FrameworkElement, tab: usize) -> Result<Playing> {
        let kind = self.switch.kind;
        let back = kind == VisitKind::Back;
        let mut pages = Vec::new();
        let mut departing = None;
        let gone = Rc::new(Cell::new(false));
        let story = Storyboard::new()?;
        if let Some(motion) = self.switch.transition.motion() {
            let (arrive, leave) = motion.poses(back);
            let size = (deck.ActualWidth()?, deck.ActualHeight()?);
            let pixels = |pose: PagePose| Place {
                x: f64::from(pose.x) * size.0,
                y: f64::from(pose.y) * size.1,
                opacity: f64::from(pose.opacity),
                scale: f64::from(pose.scale),
            };
            let rule = motion.animation;
            travel(&story, page, pixels(arrive), Place::REST, rule)?;
            pages.push(page.clone());
            if let Some(old) = &self.leaving {
                travel(&story, &old.element, Place::REST, pixels(leave), rule)?;
                old.element.SetIsHitTestVisible(false)?;
                Canvas::SetZIndex(&old.element, if back { 1 } else { -1 })?;
                pages.push(old.element.clone());
                // Another tab's page only hides. A closed page is removed.
                if matches!(kind, VisitKind::Back | VisitKind::Replace) && old.tab == tab {
                    departing = Some((old.id, gone.clone()));
                }
            }
            let clip = RectangleGeometry::new()?;
            clip.SetRect(Rect {
                X: 0.0,
                Y: 0.0,
                Width: size.0 as f32,
                Height: size.1 as f32,
            })?;
            deck.SetClip(&clip)?;
        } else {
            let below = Place {
                y: if back { 0.0 } else { 140.0 },
                opacity: 0.0,
                ..Place::REST
            };
            let rule = Animation::ease_out().duration_ms(if back { 160 } else { 300 });
            travel(&story, page, below, Place::REST, rule)?;
            pages.push(page.clone());
        }
        let running = Rc::new(Running {
            deck: deck.clone(),
            pages,
            old: self.leaving.map(|old| old.element),
            gone,
            story,
            done: Cell::new(false),
        });
        let weak = Rc::downgrade(&running);
        let weak = crate::local::Local::new(weak);
        let ended = running.story.Completed(move |_, _| {
            if let Some(running) = weak.try_get().and_then(|weak| weak.upgrade()) {
                let _ = running.finish();
            }
        })?;
        running.story.Begin()?;
        Ok(Playing {
            running,
            departing,
            _ended: ended,
        })
    }
}

#[derive(Clone, Copy)]
struct Place {
    x: f64,
    y: f64,
    opacity: f64,
    scale: f64,
}
impl Place {
    const REST: Self = Self {
        x: 0.0,
        y: 0.0,
        opacity: 1.0,
        scale: 1.0,
    };
}

fn travel(
    story: &Storyboard,
    page: &FrameworkElement,
    from: Place,
    to: Place,
    rule: Animation,
) -> Result<()> {
    // The final values stay after the timelines stop.
    let transform = CompositeTransform::new()?;
    transform.SetTranslateX(to.x)?;
    transform.SetTranslateY(to.y)?;
    transform.SetScaleX(to.scale)?;
    transform.SetScaleY(to.scale)?;
    page.SetRenderTransformOrigin(Point { X: 0.5, Y: 0.5 })?;
    page.SetRenderTransform(&transform)?;
    page.SetOpacity(to.opacity)?;
    let transform = transform.cast::<DependencyObject>()?;
    for (key, from, to) in [
        ("TranslateX", from.x, to.x),
        ("TranslateY", from.y, to.y),
        ("ScaleX", from.scale, to.scale),
        ("ScaleY", from.scale, to.scale),
    ] {
        add(story, &transform, key, from, to, rule)?;
    }
    let page = page.cast::<DependencyObject>()?;
    add(story, &page, "Opacity", from.opacity, to.opacity, rule)
}

struct Running {
    deck: Grid,
    pages: Vec<FrameworkElement>,
    old: Option<FrameworkElement>,
    gone: Rc<Cell<bool>>,
    story: Storyboard,
    done: Cell<bool>,
}
impl Running {
    fn finish(&self) -> Result<()> {
        if self.done.replace(true) {
            return Ok(());
        }
        self.story.Stop()?;
        self.deck.SetClip(None::<&RectangleGeometry>)?;
        for page in &self.pages {
            page.SetRenderTransform(None::<&Transform>)?;
            page.SetOpacity(1.0)?;
        }
        let Some(old) = &self.old else {
            return Ok(());
        };
        Canvas::SetZIndex(old, 0)?;
        old.SetIsHitTestVisible(true)?;
        if !self.gone.get() {
            return old.SetVisibility(Visibility::Collapsed);
        }
        let children = self.deck.Children()?;
        let mut index = 0;
        if children.IndexOf(&old.cast::<UIElement>()?, &mut index)? {
            children.RemoveAt(index)?;
        }
        Ok(())
    }
}

/// Keeps a transition alive. Dropping it, as for a faster change, ends it.
pub(super) struct Playing {
    running: Rc<Running>,
    /// A closed page whose views leave with it, and whether it was closed.
    pub departing: Option<(u64, Rc<Cell<bool>>)>,
    _ended: EventRevoker,
}
impl Drop for Playing {
    fn drop(&mut self) {
        let _ = self.running.finish();
    }
}
