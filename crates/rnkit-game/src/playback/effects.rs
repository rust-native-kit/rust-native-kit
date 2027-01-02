//! Authored emitters. One component per source, never one entity per particle.
//! Fixed-tick systems can request bursts before the final world pose is known.
use super::*;
use crate::particles::{Effect, EffectPlayer, ParticleSample};

#[derive(Component, Debug)]
pub struct SceneEmitter {
    preset: Effect,
    /// Disable automatic emission while allowing existing particles to drain.
    pub enabled: bool,
    restart: bool,
    requested: usize,
}

impl SceneEmitter {
    pub fn preset(&self) -> &Effect {
        &self.preset
    }
    /// Rewind the visual stream on the next fixed tick.
    pub fn restart(&mut self) {
        self.restart = true;
        self.requested = 0;
        self.enabled = true;
    }
    /// Request a burst at this tick's final world transform. The pool caps
    /// work even if many systems request bursts in the same tick.
    pub fn trigger(&mut self, count: usize) {
        self.requested = self.requested.saturating_add(count);
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Effect, _, _>(
            Effect::KEY,
            |effect| effect.validate().map_err(|e| e.to_string()),
            |effect, entity, _| {
                entity.insert(SceneEmitter {
                    preset: *effect,
                    enabled: true,
                    restart: false,
                    requested: 0,
                });
            },
        )
        .expect("reserved particle type");
}

pub(super) struct Source {
    pub(super) index: usize,
    pub(super) player: EffectPlayer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneParticleStats {
    pub emitters: usize,
    pub capacity: usize,
    pub active: usize,
    pub visible: usize,
    pub dropped: u64,
}

impl ScenePlayer {
    pub(super) fn step_particles(&mut self) {
        if self.effects.is_empty() {
            return;
        }
        let dt = self.tick_rate().delta();
        for source in &mut self.effects {
            let pose = &self.poses[source.index];
            let node = &self.frame[source.index];
            let Some(mut control) = self.sim.world_mut().get_mut::<SceneEmitter>(pose.entity)
            else {
                source.player.step(dt, None);
                continue;
            };
            if control.restart {
                source.player.restart();
                control.restart = false;
            }
            let world = node.visible.then_some(node.world);
            source.player.step(dt, world.filter(|_| control.enabled));
            if control.requested > 0 {
                if let Some(world) = world {
                    source.player.spawn(control.requested, world);
                }
                control.requested = 0;
            }
        }
    }

    pub fn has_emitters(&self) -> bool {
        !self.effects.is_empty()
    }

    /// Visible samples at the same interpolation point as the scene.
    pub fn particles(&self) -> impl Iterator<Item = ParticleSample> + '_ {
        self.effects
            .iter()
            .filter(|source| self.frame[source.index].visible)
            .flat_map(|source| source.player.samples(self.alpha))
    }
    pub fn particle_stats(&self) -> SceneParticleStats {
        let mut stats = SceneParticleStats::default();
        for source in &self.effects {
            let pool = source.player.particles();
            stats.emitters += 1;
            stats.capacity += usize::from(source.player.preset().capacity);
            stats.active += pool.len();
            if self.frame[source.index].visible {
                stats.visible += pool.len();
            }
            stats.dropped = stats.dropped.saturating_add(pool.dropped());
        }
        stats
    }

    #[cfg(all(feature = "window", feature = "3d"))]
    pub(crate) fn particle_frame(&self) -> (Stamp, u64, u32) {
        (self.stamp(), self.ticks(), self.alpha.to_bits())
    }
}
