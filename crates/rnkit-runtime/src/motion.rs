use super::{
    Binding, BindingId, ButtonTarget, InteractionListener, Property, Runtime, ScopeId, Tracker,
    ViewId,
};
use rnkit_animation::{Animation, Motion};
use rnkit_core::Hook;
use rnkit_renderer::Renderer;
use rnkit_view::{Environment, Track, Tracks};
use std::{cell::Cell, rc::Rc};

pub(super) struct Channel {
    slot: usize,
    track: Track,
    environment: Environment,
    requested: Rc<Cell<Option<Animation>>>,
    last: Option<f32>,
    transitioning: bool,
}
impl Channel {
    pub(super) fn apply(
        &mut self,
        tracker: &mut Tracker,
        id: ViewId,
        button: Option<&ButtonTarget>,
        host: &mut impl Renderer,
    ) -> bool {
        let (enabled, state) = button
            .map(|b| {
                (
                    b.enabled,
                    b.interaction.as_ref().map(|s| s.state).unwrap_or_default(),
                )
            })
            .unwrap_or((true, Default::default()));
        let (value, reduced) = tracker.evaluate(|| {
            (
                self.track.resolve(enabled, state),
                self.environment.reduce_motion(),
            )
        });
        let request = self.requested.take();
        let cancel =
            reduced || request.is_some_and(|a| a.is_instant() && a.applies_to(self.track.property));
        if self.last == Some(value) && !(self.transitioning && cancel) {
            return false;
        }
        let rule = if self.last.is_none() || reduced {
            Animation::instant()
        } else {
            request
                .filter(|a| a.applies_to(self.track.property))
                .unwrap_or(self.track.animation)
        };
        self.last = Some(value);
        self.transitioning = !rule.is_instant();
        host.configure(
            id,
            self.slot,
            &Hook::new(Motion::new(self.track.property, value, rule)),
        );
        true
    }
}

impl<R: Renderer> Runtime<R> {
    pub(super) fn motion(
        &mut self,
        owner: ScopeId,
        view: ViewId,
        mut slot: usize,
        tracks: Tracks,
    ) -> usize {
        for track in tracks.compile() {
            let probe = track.driver.map(|driver| driver.probe(track.property));
            if let Some(value) = track.literal() {
                self.renderer.configure(
                    view,
                    slot,
                    &Hook::new(Motion::new(track.property, value, Animation::instant())),
                );
                self.stats.writes += 1;
            } else {
                let id = self.ids.binding();
                #[cfg(all(feature = "live", debug_assertions))]
                rnkit_inspect::binding(id, view, "motion");

                let requested = Rc::new(Cell::new(None));
                let next = requested.clone();
                let schedule = self.notify.clone();
                let notify: Rc<dyn Fn(BindingId)> = Rc::new(move |id| {
                    // Capture the transaction at write time, not at the end of the batch.
                    next.set(rnkit_animation::current());
                    schedule(id);
                });
                if track.interactive() {
                    let interaction = self
                        .buttons
                        .get_mut(&view)
                        .and_then(|b| b.interaction.as_mut())
                        .expect("button state required");
                    let InteractionListener::Paint { motions, .. } = &mut interaction.notify else {
                        unreachable!()
                    };
                    motions.push((id, notify.clone()));
                }
                let environment = self.models.build(rnkit_view::environment);
                self.instance(owner).bindings.push(id);
                self.bindings.insert(
                    id,
                    Binding {
                        view,
                        tracker: Tracker::new(id, notify),
                        property: Property::Motion(Box::new(Channel {
                            slot,
                            track,
                            environment,
                            requested,
                            last: None,
                            transitioning: false,
                        })),
                    },
                );
                self.refresh(id)
            }
            slot += 1;
            if let Some(probe) = probe {
                self.renderer.configure(view, slot, &Hook::new(probe));
                slot += 1;
                self.stats.writes += 1;
            }
        }
        slot
    }
}
