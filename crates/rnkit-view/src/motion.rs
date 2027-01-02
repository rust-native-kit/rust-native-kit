//! Motion is opt-in. An ordinary view allocates no motion state.
use crate::{Attributes, NativeHook, PressState, Prop, button_style::When};
use rnkit_animation::{Animatable, Animation, Property};

pub trait IntoScalar {
    fn into_scalar(self) -> Prop<f32>;
    #[doc(hidden)]
    fn driver(&self) -> Option<Animatable> {
        None
    }
}
impl IntoScalar for Animatable {
    fn into_scalar(self) -> Prop<f32> {
        Prop::Dynamic(Box::new(move || self.get()))
    }
    fn driver(&self) -> Option<Animatable> {
        Some(*self)
    }
}
impl IntoScalar for f32 {
    fn into_scalar(self) -> Prop<f32> {
        Prop::Fixed(self)
    }
}
impl<F: Fn() -> f32 + 'static> IntoScalar for F {
    fn into_scalar(self) -> Prop<f32> {
        Prop::Dynamic(Box::new(self))
    }
}

#[doc(hidden)]
pub struct Track {
    pub property: Property,
    base: Prop<f32>,
    pub driver: Option<Animatable>,
    states: Vec<(When, Prop<f32>)>,
    pub animation: Animation,
}
impl Track {
    fn new(property: Property) -> Self {
        Self {
            property,
            base: Prop::Fixed(property.initial()),
            driver: None,
            states: Vec::new(),
            animation: Animation::instant(),
        }
    }
    pub fn interactive(&self) -> bool {
        !self.states.is_empty()
    }
    pub fn literal(&self) -> Option<f32> {
        if let Prop::Fixed(value) = self.base
            && self.states.is_empty()
        {
            Some(value)
        } else {
            None
        }
    }
    pub fn resolve(&self, enabled: bool, state: PressState) -> f32 {
        let source = self
            .states
            .iter()
            .find_map(|(condition, value)| condition.matches(enabled, state).then_some(value))
            .unwrap_or(&self.base);
        self.property.normalize(match source {
            Prop::Fixed(x) => *x,
            Prop::Dynamic(f) => f(),
        })
    }
}

#[derive(Default)]
#[doc(hidden)]
pub struct Tracks {
    handle: Option<rnkit_animation::ViewHandle>,
    fields: Vec<Track>,
    animations: Vec<Animation>,
}
impl Tracks {
    pub(crate) fn has_fields(&self) -> bool {
        !self.fields.is_empty() || self.handle.is_some_and(|h| h.has_tracks())
    }
    pub(crate) fn moves(&self, property: Property) -> bool {
        // A handle may move anything.
        self.handle.is_some() || self.fields.iter().any(|f| f.property == property)
    }
    pub(crate) fn handle(&mut self) -> rnkit_animation::ViewHandle {
        *self
            .handle
            .get_or_insert_with(rnkit_animation::ViewHandle::for_view)
    }
    pub(crate) fn use_handle(&mut self, handle: rnkit_animation::ViewHandle) {
        assert!(
            self.handle.is_none(),
            "use a single motion handle per control"
        );
        self.handle = Some(handle);
    }
    fn track(&mut self, property: Property) -> &mut Track {
        if let Some(i) = self.fields.iter().position(|v| v.property == property) {
            return &mut self.fields[i];
        }
        self.fields.push(Track::new(property));
        self.fields.last_mut().unwrap()
    }
    pub(crate) fn set(&mut self, p: Property, v: impl IntoScalar) {
        let t = self.track(p);
        t.driver = v.driver();
        t.base = v.into_scalar()
    }
    /// Make each conditional value an ordinary one that reads its condition.
    pub(crate) fn settle(&mut self, read: impl Fn() -> (bool, PressState) + Clone + 'static) {
        for field in &mut self.fields {
            if !field.interactive() {
                continue;
            }
            let whole = std::mem::replace(field, Track::new(field.property));
            let read = read.clone();
            field.base = Prop::Dynamic(Box::new(move || {
                let (enabled, state) = read();
                whole.resolve(enabled, state)
            }));
        }
    }
    pub(crate) fn animate(&mut self, a: Animation) {
        self.animations.push(a)
    }
    pub(crate) fn variant(&mut self, when: When, other: Self) {
        for f in other.fields {
            self.track(f.property).states.push((when, f.base))
        }
    }
    pub fn compile(mut self) -> Vec<Track> {
        if let Some(handle) = self.handle {
            for (p, x) in Property::ALL.into_iter().zip(handle.take_tracks()) {
                if let Some(x) = x {
                    self.set(p, x)
                }
            }
        }
        for f in &mut self.fields {
            if let Some(rule) = self
                .animations
                .iter()
                .rev()
                .find(|rule| rule.applies_to(f.property))
            {
                f.animation = *rule;
            }
        }
        self.fields
    }
}

impl Attributes {
    pub(crate) fn motion(&mut self) -> &mut Tracks {
        let i = self
            .native
            .iter()
            .position(|h| matches!(h, NativeHook::Motion(_)))
            .unwrap_or_else(|| {
                self.native.push(NativeHook::Motion(Box::default()));
                self.native.len() - 1
            });
        let NativeHook::Motion(m) = &mut self.native[i] else {
            unreachable!()
        };
        m
    }
}
