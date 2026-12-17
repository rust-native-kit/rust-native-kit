use super::ButtonTarget;
use rnkit_core::ViewId;
use rnkit_reactive::Tracker;
use rnkit_renderer::{Hook, Paint, Point, Renderer};
use std::collections::HashMap;

pub(super) struct Computed<T> {
    read: Box<dyn Fn() -> T>,
    last: Option<T>,
}

impl<T: PartialEq> Computed<T> {
    pub fn new(read: Box<dyn Fn() -> T>) -> Self {
        Self { read, last: None }
    }

    pub(super) fn remember(&mut self, value: T) {
        self.last = Some(value);
    }
    fn changed(&mut self, tracker: &mut Tracker) -> Option<&T> {
        // Dependencies must be reconciled even for an unchanged result.
        let value = tracker.evaluate(&self.read);
        if self.last.as_ref() == Some(&value) {
            return None;
        }
        Some(self.last.insert(value))
    }
}

pub(super) enum Property {
    Commands(rnkit_view::CommandReceiver),
    Motion(Box<super::motion::Channel>),
    Region(Box<super::region::Region>),
    Text(Computed<String>),
    Field(rnkit_input::Editor),
    Level(Computed<u16>),
    Paint(Computed<Paint>),
    ButtonPaint(Box<rnkit_view::ButtonRules>, Option<Paint>),
    Translation(Computed<Point>),
    Scroll(rnkit_reactive::State<Option<rnkit_renderer::ScrollTarget>>),
    Enabled(Computed<bool>),
    /// The slot of a hook that follows state.
    Native(usize, Computed<Hook>),
}

pub(super) struct Binding {
    pub view: ViewId,
    pub tracker: Tracker,
    pub property: Property,
}

impl Binding {
    pub fn refresh(
        &mut self,
        host: &mut impl Renderer,
        buttons: &mut HashMap<ViewId, ButtonTarget>,
    ) -> bool {
        match &mut self.property {
            Property::Motion(channel) => {
                return channel.apply(&mut self.tracker, self.view, buttons.get(&self.view), host);
            }
            Property::Commands(_) => unreachable!("commands run after property changes"),
            Property::Region(_) => unreachable!("regions are refreshed by the runtime"),
            Property::Scroll(request) => {
                let Some(target) = self.tracker.evaluate(|| request.get()) else {
                    return false;
                };
                host.scroll_to(self.view, target);
            }
            Property::Translation(value) => {
                let Some(&new) = value.changed(&mut self.tracker) else {
                    return false;
                };
                host.set_translation(self.view, new);
            }
            Property::ButtonPaint(rules, last) => {
                let button = &buttons[&self.view];
                let state = button.interaction.as_ref().unwrap().state;
                let paint = self
                    .tracker
                    .evaluate(|| rules.resolve(button.enabled, state));
                if *last == Some(paint) {
                    return false;
                }
                *last = Some(paint);
                host.set_paint(self.view, paint);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::paint(self.view, paint);
            }
            Property::Paint(value) => {
                let Some(&new) = value.changed(&mut self.tracker) else {
                    return false;
                };
                host.set_paint(self.view, new);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::paint(self.view, new);
            }
            Property::Level(value) => {
                let Some(&new) = value.changed(&mut self.tracker) else {
                    return false;
                };
                if let Some(level) = buttons.get_mut(&self.view).and_then(|b| b.level.as_mut()) {
                    level.displayed = new;
                }
                host.set_level(self.view, new);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::level(self.view, new);
            }
            Property::Field(editor) => {
                let Some(value) = editor.refresh(&mut self.tracker) else {
                    return false;
                };
                host.set_text(self.view, value);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::text(self.view, value);
            }
            Property::Text(value) => {
                let Some(new) = value.changed(&mut self.tracker) else {
                    return false;
                };
                host.set_text(self.view, new);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::text(self.view, new);
            }
            Property::Enabled(value) => {
                let Some(&new) = value.changed(&mut self.tracker) else {
                    return false;
                };
                buttons
                    .get_mut(&self.view)
                    .expect("missing button")
                    .enable(new);
                host.set_enabled(self.view, new);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::enabled(self.view, new);
            }
            Property::Native(slot, value) => {
                let Some(new) = value.changed(&mut self.tracker) else {
                    return false;
                };
                host.configure(self.view, *slot, new);
                #[cfg(all(feature = "live", debug_assertions))]
                crate::look::configure(self.view, new);
            }
        }
        true
    }
}
