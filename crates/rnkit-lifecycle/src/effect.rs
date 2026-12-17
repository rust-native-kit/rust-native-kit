//! Post-commit work declared in a component or screen builder.
use std::panic::Location;

type Cleanup = Box<dyn FnOnce()>;

/// Return either `()` or a closure that releases the previous subscription.
#[doc(hidden)]
pub trait EffectOutput<Tag> {
    fn into_cleanup(self) -> Option<Cleanup>;
}

impl EffectOutput<()> for () {
    fn into_cleanup(self) -> Option<Cleanup> {
        None
    }
}

impl<F: FnOnce() + 'static> EffectOutput<fn()> for F {
    fn into_cleanup(self) -> Option<Cleanup> {
        Some(Box::new(self))
    }
}

#[doc(hidden)]
pub struct Effect {
    run: Box<dyn FnMut() -> Option<Cleanup>>,
    cleanup: Option<Cleanup>,
    pub caller: &'static Location<'static>,
}

impl Effect {
    pub fn cleanup(&mut self) {
        if let Some(previous) = self.cleanup.take() {
            previous();
        }
    }

    pub fn run(&mut self) {
        self.cleanup = (self.run)();
    }
}

impl Drop for Effect {
    fn drop(&mut self) {
        self.cleanup();
    }
}

/// Run after native properties and commands have been applied, then again
/// when a state read by the last run changes. A returned cleanup runs before
/// the next call or when the owner goes away. Cleanup reads are untracked.
/// Declare effects during construction, once per screen or component.
#[track_caller]
pub fn effect<T: EffectOutput<Tag>, Tag>(mut run: impl FnMut() -> T + 'static) {
    let caller = Location::caller();
    super::register(|hooks| {
        assert!(
            !hooks.built,
            "declare effect() in the component or screen builder at {caller}"
        );
        hooks.effects.push(Effect {
            run: Box::new(move || run().into_cleanup()),
            cleanup: None,
            caller,
        });
    });
}
