//! Runs the authored animation states on the fixed clock. Presentation only
//! asks which poses to mix, so every display rate shows the same animation.
use super::*;
use crate::scene::{AnimatorGraph, AnimatorRepeat, AnimatorTest, SceneError};
use std::sync::Arc;

/// Something an animation passed in the most recent tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnimationEvent {
    pub node: NodeId,
    pub name: Arc<str>,
}
/// One of the poses shown at the same time. Weights add up to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseLayer {
    pub clip: u16,
    /// Position in the clip.
    pub seconds: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug)]
struct Layer {
    state: usize,
    /// Rounds played since entering the state. Stays above 1 for a loop.
    phase: f64,
    weight: f32,
    before: (f64, f32),
}
#[derive(Component, Clone, Debug)]
pub struct SceneAnimator {
    settings: Arc<AnimatorGraph>,
    names: Box<[Arc<str>]>,
    values: Box<[f32]>,
    /// The current state is the last layer. The others fade out.
    layers: Vec<Layer>,
    fade: f32,
    /// Seconds per round of a sprite state. Models carry their own lengths.
    frames: Option<f32>,
    entered: u64,
    /// Bone and animator of each body part, with values of their own.
    parts: Vec<(Arc<str>, SceneAnimator)>,
}
/// More than this at once cannot be told apart.
const LAYERS: usize = 8;

impl SceneAnimator {
    fn new(settings: &AnimatorGraph) -> Self {
        let names: Box<[Arc<str>]> = settings.values().into_iter().map(Into::into).collect();
        Self {
            values: vec![0.; names.len()].into(),
            names,
            layers: (!settings.states.is_empty())
                .then(|| Layer::new(0, 1.))
                .into_iter()
                .collect(),
            settings: Arc::new(settings.clone()),
            fade: 0.,
            frames: None,
            entered: 0,
            parts: (0..settings.parts.len())
                .filter_map(|i| {
                    let bone = settings.parts[i].bone.as_str().into();
                    Some((bone, Self::new(&settings.part_graph(i)?)))
                })
                .collect(),
        }
    }
    /// The animator of a body part, by its name in the settings.
    pub fn part(&self, name: &str) -> Option<&Self> {
        let i = self.settings.parts.iter().position(|p| p.name == name)?;
        self.parts.get(i).map(|p| &p.1)
    }
    /// Go to a state of a body part from code, without a transition.
    pub fn play_part(&mut self, part: &str, state: &str, fade: f32) -> Result<(), String> {
        let i = self.settings.parts.iter().position(|p| p.name == part);
        match i.and_then(|i| self.parts.get_mut(i)) {
            Some((_, animator)) => animator.play(state, fade),
            None => Err(format!("The animator has no body part called {part:?}.")),
        }
    }
    pub fn settings(&self) -> &AnimatorGraph {
        &self.settings
    }
    /// Name of the state that plays or fades in. Empty without any states.
    pub fn state(&self) -> &str {
        self.layers
            .last()
            .map_or("", |l| &self.settings.states[l.state].name)
    }
    /// Rounds played in this state. 0.5 is the middle of the first, 1 its end.
    pub fn progress(&self) -> f32 {
        self.layers.last().map_or(0., |l| l.phase as f32)
    }
    /// Tick at which the current state was entered.
    pub fn entered(&self) -> u64 {
        self.entered
    }
    /// The last known value of a condition or mix.
    pub fn value(&self, name: &str) -> Option<f32> {
        Some(self.values[self.find(name)?])
    }
    pub fn values(&self) -> impl Iterator<Item = (&str, f32)> {
        self.names
            .iter()
            .zip(&self.values)
            .map(|(name, v)| (&**name, *v))
    }
    fn find(&self, name: &str) -> Option<usize> {
        self.names.binary_search_by(|v| (**v).cmp(name)).ok()
    }
    /// Set the value of a condition or mix. It stays until changed.
    pub fn set(&mut self, name: &str, value: f32) -> Result<(), String> {
        if !value.is_finite() {
            return Err(format!("Use a finite number for {name:?}."));
        }
        let i = self
            .find(name)
            .ok_or_else(|| format!("No transition or mix uses {name:?}. Check the spelling."))?;
        self.put(i, value);
        Ok(())
    }
    /// Each body part keeps its own copy, so that one trigger reaches all.
    fn put(&mut self, i: usize, value: f32) {
        self.values[i] = value;
        for (_, part) in &mut self.parts {
            if let Some(k) = part.find(&self.names[i]) {
                part.values[k] = value;
            }
        }
    }
    /// Let the next transition that waits for this trigger happen.
    pub fn trigger(&mut self, name: &str) -> Result<(), String> {
        self.set(name, 1.)
    }
    /// Go to a state from code, without a transition.
    pub fn play(&mut self, state: &str, fade: f32) -> Result<(), String> {
        let i = self
            .settings
            .state(state)
            .ok_or_else(|| format!("The animator has no state called {state:?}."))?;
        if !(0. ..=60.).contains(&fade) {
            return Err("Use a fade from 0 to 60 seconds.".into());
        }
        self.enter(i, fade);
        Ok(())
    }
    fn enter(&mut self, state: usize, fade: f32) {
        if fade <= 0. || self.frames.is_some() {
            self.layers.clear();
        } else if self.layers.len() == LAYERS {
            let faint = (0..LAYERS - 1)
                .min_by(|&a, &b| self.layers[a].weight.total_cmp(&self.layers[b].weight))
                .unwrap_or(0);
            self.layers.remove(faint);
        }
        let weight = if self.layers.is_empty() { 1. } else { 0. };
        self.layers.push(Layer::new(state, weight));
        self.fade = fade;
        self.entered = u64::MAX;
    }

    /// Rounds per second at the current values.
    fn rate(&self, state: usize) -> f64 {
        let s = &self.settings.states[state];
        let seconds = if let Some(cell) = self.frames {
            f32::from(s.frames.max(1)) * cell
        } else if let Some((a, b, t)) = s.neighbors(self.value(&s.mix_by).unwrap_or(0.)) {
            // Steps of different lengths stay together at a common pace.
            a.seconds + (b.seconds - a.seconds) * t
        } else {
            s.seconds
        };
        if seconds > 0. {
            f64::from(s.speed * self.settings.speed) / f64::from(seconds)
        } else {
            0.
        }
    }

    fn advance(&mut self, node: NodeId, dt: f32, tick: u64, events: &mut Vec<AnimationEvent>) {
        for (_, part) in &mut self.parts {
            part.advance(node, dt, tick, events);
        }
        if self.layers.is_empty() {
            return;
        }
        for layer in &mut self.layers {
            layer.before = (layer.phase, layer.weight);
        }
        if let Some((to, fade)) = self.next() {
            self.enter(to, fade);
        }
        if self.entered == u64::MAX {
            self.entered = tick;
        }
        for i in 0..self.layers.len() {
            self.layers[i].phase += self.rate(self.layers[i].state) * f64::from(dt);
        }
        // The rest shrinks in proportion, so interrupting a fade never jumps.
        let keep = if self.fade > dt {
            1. - dt / self.fade
        } else {
            0.
        };
        self.fade = (self.fade - dt).max(0.);
        let (current, others) = self.layers.split_last_mut().expect("a state");
        let mut rest = 0.;
        for layer in others {
            layer.weight *= keep;
            rest += layer.weight;
        }
        current.weight = 1. - rest;
        let current = *current;
        if keep == 0. {
            self.layers.drain(..self.layers.len() - 1);
        }
        let state = &self.settings.states[current.state];
        for event in &state.events {
            let at = f64::from(event.at);
            let count = if state.repeat == AnimatorRepeat::Once {
                usize::from(current.before.0 <= at && at < current.phase)
            } else {
                // How many rounds put this moment into the step.
                ((current.phase - at).ceil() - (current.before.0 - at).ceil()).max(0.) as usize
            };
            for _ in 0..count.min(8) {
                events.push(AnimationEvent {
                    node,
                    name: event.name.as_str().into(),
                });
            }
        }
    }
    /// The first transition whose conditions are met. Uses up its triggers.
    fn next(&mut self) -> Option<(usize, f32)> {
        let settings = self.settings.clone();
        let current = self.layers.last()?;
        let here = &settings.states[current.state].name;
        let found = settings.transitions.iter().find(|t| {
            let from = if t.from.is_empty() {
                t.to != *here
            } else {
                t.from == *here
            };
            from && current.phase >= f64::from(t.after)
                && t.when.iter().all(|c| {
                    let v = self.value(&c.value).unwrap_or(0.);
                    match c.is {
                        AnimatorTest::Above => v > c.than,
                        AnimatorTest::Below => v <= c.than,
                        AnimatorTest::Triggered => v != 0.,
                    }
                })
        })?;
        for c in found
            .when
            .iter()
            .filter(|c| c.is == AnimatorTest::Triggered)
        {
            if let Some(i) = self.find(&c.value) {
                self.values[i] = 0.;
            }
        }
        Some((settings.state(&found.to)?, found.fade))
    }
    fn round(&self, layer: &Layer, alpha: f32) -> f64 {
        let phase = layer.before.0 + (layer.phase - layer.before.0) * f64::from(alpha);
        match self.settings.states[layer.state].repeat {
            AnimatorRepeat::Once => phase.min(1.),
            // Exactly the end of a round is the start of the next.
            AnimatorRepeat::Loop => phase.rem_euclid(1.),
        }
    }
    /// Cell of the sheet for a sprite.
    fn cell(&self, alpha: f32) -> Option<u32> {
        let layer = self.layers.last()?;
        let s = &self.settings.states[layer.state];
        let n = u32::from(s.frames.max(1));
        let i = (self.round(layer, alpha) * f64::from(n) + 1e-6) as u32;
        Some(u32::from(s.clip) + i.min(n - 1))
    }
    fn poses(&self, alpha: f32, out: &mut Vec<PoseLayer>) {
        for layer in &self.layers {
            let weight = layer.before.1 + (layer.weight - layer.before.1) * alpha;
            if weight <= 0. {
                continue;
            }
            let s = &self.settings.states[layer.state];
            if s.empty {
                continue;
            }
            let round = self.round(layer, alpha) as f32;
            let mut add = |clip: u16, seconds: f32, share: f32| {
                if share > 0. {
                    // A clip can be in two layers. The renderer plays it once.
                    match out.iter_mut().find(|p| p.clip == clip) {
                        Some(same) => {
                            if weight * share > same.weight {
                                same.seconds = round * seconds;
                            }
                            same.weight += weight * share;
                        }
                        None => out.push(PoseLayer {
                            clip,
                            seconds: round * seconds,
                            weight: weight * share,
                        }),
                    }
                }
            };
            match s.neighbors(self.value(&s.mix_by).unwrap_or(0.)) {
                Some((a, b, t)) => {
                    add(a.clip, a.seconds, 1. - t);
                    add(b.clip, b.seconds, t);
                }
                None => add(s.clip, s.seconds, 1.),
            }
        }
    }
}
impl Layer {
    fn new(state: usize, weight: f32) -> Self {
        Self {
            state,
            phase: 0.,
            weight,
            before: (0., weight),
        }
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<AnimatorGraph, _, _>(
            AnimatorGraph::KEY,
            AnimatorGraph::validate,
            |settings, e, _| {
                e.insert(SceneAnimator::new(settings));
            },
        )
        .expect("reserved animator component");
}

#[derive(Resource, Default)]
pub(super) struct Animators {
    actors: Vec<Actor>,
    events: Vec<AnimationEvent>,
}
struct Actor {
    id: NodeId,
    entity: Entity,
    /// From the node up to the root.
    chain: Box<[Entity]>,
    /// What moves it, if that is a character or body.
    mover: Option<Entity>,
    last: Option<Vec3>,
}

pub(super) fn install(player: &mut ScenePlayer, indices: &[usize]) {
    let mut actors = Vec::new();
    for &i in indices {
        let mut chain = Vec::new();
        let mut current = Some(i);
        while let Some(i) = current {
            chain.push(player.poses[i].entity);
            current = player.poses[i].parent;
        }
        let world = player.world();
        let mover = chain
            .iter()
            .copied()
            .find(|e| world.get::<SceneCharacter>(*e).is_some())
            .or_else(|| {
                chain.iter().copied().find(|e| {
                    world
                        .get::<SceneBody>(*e)
                        .is_some_and(|b| b.settings().kind == crate::scene::BodyKind::Dynamic)
                })
            });
        let entity = chain[0];
        let frames = world.get::<SceneSprite>(entity).map(|s| {
            // Zero frames per second holds the first cell.
            f32::from(s.0.fps).recip().min(1e9)
        });
        if let Some(mut animator) = player.sim.world_mut().get_mut::<SceneAnimator>(entity) {
            animator.frames = frames;
        }
        actors.push(Actor {
            id: player.frame[i].id,
            entity,
            chain: chain.into(),
            mover,
            last: None,
        });
    }
    player.sim.configure(|world, schedule| {
        world.insert_resource(Animators {
            actors,
            events: Vec::new(),
        });
        schedule.add_systems(advance.in_set(TickStage::AfterPhysics));
    });
}

fn advance(world: &mut World) {
    world.resource_scope(|world, mut all: Mut<Animators>| {
        let time = *world.resource::<TickTime>();
        let dt = time.delta();
        let Animators { actors, events } = &mut *all;
        events.clear();
        for actor in actors {
            let (velocity, grounded, flat) = motion(world, actor, dt);
            let climbing = f32::from(u8::from(actor.chain.iter().any(|&e| {
                let character = world.get::<SceneCharacter>(e);
                character.is_some_and(|c| c.state().climbing.is_some())
                    || world
                        .get::<patrol::ScenePatrol>(e)
                        .is_some_and(|p| p.intent().link.is_some())
            })));
            let swimming = f32::from(u8::from(actor.chain.iter().any(|&e| {
                let character = world.get::<SceneCharacter>(e);
                character.is_some_and(|c| c.state().swimming)
            })));
            let Some(mut animator) = world.get_mut::<SceneAnimator>(actor.entity) else {
                continue;
            };
            let ground = if flat {
                Vec3::ZERO.with_x(velocity.x).with_y(velocity.y)
            } else {
                velocity.with_y(0.)
            };
            for (name, value) in AnimatorGraph::BUILT_IN.iter().zip([
                ground.length(),
                velocity.y,
                f32::from(u8::from(grounded)),
                climbing,
                swimming,
            ]) {
                if let Some(i) = animator.find(name) {
                    animator.put(i, value);
                }
            }
            animator.advance(actor.id, dt, time.index, events);
        }
    });
}

/// World velocity, whether it stands on something, and whether up and down is
/// also walking, as seen from above.
fn motion(world: &World, actor: &mut Actor, dt: f32) -> (Vec3, bool, bool) {
    if let Some(mover) = actor.mover {
        if let Some(character) = world.get::<SceneCharacter>(mover) {
            let state = character.state();
            let above = character.settings().mode == crate::scene::CharacterMode::TopDown;
            return (state.velocity, state.grounded || above, above);
        }
        if let Some(body) = world.get::<SceneBody>(mover) {
            return (body.velocity().linear, true, false);
        }
    }
    let place = actor.chain.iter().rev().fold(Transform::IDENTITY, |at, e| {
        world
            .get::<Transform>(*e)
            .map_or(at, |local| at.mul_transform(*local))
    });
    let last = actor.last.replace(place.translation);
    let moved = last.map_or(Vec3::ZERO, |v| place.translation - v);
    (moved / dt, true, false)
}

impl ScenePlayer {
    pub fn animator(&self, id: NodeId) -> Option<&SceneAnimator> {
        self.world().get(self.instance.entity(id)?)
    }
    /// Control an animator, for example `player.animator_mut(hero)?.trigger("attack")`.
    pub fn animator_mut(&mut self, id: NodeId) -> SceneResult<Mut<'_, SceneAnimator>> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneAnimator>(entity)
            .ok_or_else(|| SceneError::Component(id, "Attach an animator first.".into()))
    }
    /// Set a value that transitions and mixes use. It stays until changed.
    pub fn set_animation_value(&mut self, id: NodeId, name: &str, value: f32) -> SceneResult<()> {
        self.animator_mut(id)?
            .set(name, value)
            .map_err(|e| SceneError::Component(id, e))
    }
    /// Start an action once, for example an attack.
    pub fn trigger_animation(&mut self, id: NodeId, name: &str) -> SceneResult<()> {
        self.set_animation_value(id, name, 1.)
    }
    /// Moments that animations passed in the most recent tick.
    pub fn animation_events(&self) -> &[AnimationEvent] {
        self.world()
            .get_resource::<Animators>()
            .map_or(&[], |a| &a.events)
    }
    /// Poses to mix for the model of this node, at the displayed moment.
    /// Empty without an animator.
    pub fn poses(&self, id: NodeId, out: &mut Vec<PoseLayer>) {
        out.clear();
        if let Some(animator) = self.animator(id) {
            animator.poses(self.alpha, out);
        }
    }
    /// Bone and poses of each body part. Their weights add up to how much the
    /// part covers the rest of the body, from 0 to 1.
    pub fn part_poses(&self, id: NodeId, mut each: impl FnMut(&str, &[PoseLayer])) {
        let Some(animator) = self.animator(id) else {
            return;
        };
        let mut poses = Vec::new();
        for (bone, part) in &animator.parts {
            poses.clear();
            part.poses(self.alpha, &mut poses);
            each(bone, &poses);
        }
    }
    pub(crate) fn sprite_cell(&self, i: usize) -> Option<u32> {
        let entity = self.poses[i].entity;
        if let Some(cell) = self
            .has_animators
            .then(|| self.world().get::<SceneAnimator>(entity))
            .flatten()
            .and_then(|a| a.cell(self.alpha))
        {
            return Some(cell);
        }
        let sprite = self.sprite_at(i)?;
        Some(sprite.frame_at(self.ticks(), self.tick_rate().hz()))
    }
}
