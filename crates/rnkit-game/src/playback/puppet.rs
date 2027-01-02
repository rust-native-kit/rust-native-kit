//! Figures of parts. Only scenes with one do anything here.
use super::*;
use crate::scene::{LocalTransform, Puppet, PuppetClip, SceneError};

#[derive(Component, Clone, Debug)]
pub(super) struct ScenePuppet;
pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Puppet, _, _>(Puppet::KEY, Puppet::validate, |_, e, _| {
            e.insert(ScenePuppet);
        })
        .expect("reserved puppet component");
}
#[derive(Debug)]
pub(super) struct Figure {
    root: NodeId,
    /// The object with the character, itself or above it.
    hero: Option<NodeId>,
    settings: Puppet,
    clips: BTreeMap<String, PuppetClip>,
    parts: Vec<(String, NodeId, LocalTransform)>,
    size: Vec3,
    now: String,
    time: f32,
    last: Option<(String, f32)>,
    /// Part of the fade that is over.
    faded: f32,
    /// A clip that the game started, until it ends.
    once: bool,
    left: bool,
}
impl Figure {
    pub(super) fn read(doc: &SceneDocument) -> SceneResult<Vec<Self>> {
        let mut all = Vec::new();
        for (root, node) in doc.nodes() {
            let Some(settings) = node.read::<Puppet>(Puppet::KEY)? else {
                continue;
            };
            let parts = settings.parts(doc, root)?;
            let parts = parts
                .into_iter()
                .map(|(name, id)| Ok((name, id, doc.node(id)?.local)))
                .collect::<SceneResult<_>>()?;
            let mut above = Some(root);
            let hero = loop {
                let Some(id) = above else { break None };
                let node = doc.node(id)?;
                if node.components.contains_key(crate::scene::Character::KEY) {
                    break Some(id);
                }
                above = node.parent();
            };
            all.push(Self {
                root,
                hero,
                clips: settings
                    .read()
                    .map_err(|e| SceneError::Component(root, e))?,
                size: node.local.scale,
                settings,
                parts,
                now: "idle".into(),
                time: 0.,
                last: None,
                faded: 1.,
                once: false,
                left: false,
            });
        }
        Ok(all)
    }
    fn change(&mut self, name: &str) {
        if self.now != name {
            let old = std::mem::replace(&mut self.now, name.into());
            self.last = Some((old, self.time));
            self.time = 0.;
            self.faded = 0.;
        }
    }
    fn pose(&self, part: &str) -> (Vec3, f32, Vec2) {
        let at = |name: &str, time| {
            let clip = self.clips.get(name);
            clip.map_or((Vec3::ZERO, 0., Vec2::ONE), |clip| clip.pose(part, time))
        };
        let now = at(&self.now, self.time);
        match &self.last {
            Some((name, time)) if self.faded < 1. => {
                let (old, t) = (at(name, *time), self.faded);
                (
                    old.0.lerp(now.0, t),
                    old.1 + (now.1 - old.1) * t,
                    old.2.lerp(now.2, t),
                )
            }
            _ => now,
        }
    }
}

impl ScenePlayer {
    /// Play a clip of a figure, such as `hit`. A clip without `loop` plays
    /// once, and then the figure follows its character again.
    pub fn play_puppet(&mut self, id: NodeId, clip: &str) -> SceneResult<()> {
        let figure = self.figures.iter_mut().find(|f| f.root == id);
        let figure =
            figure.ok_or_else(|| SceneError::Component(id, "Attach a puppet first.".into()))?;
        let Some(found) = figure.clips.get(clip) else {
            let known: Vec<_> = figure.clips.keys().map(String::as_str).collect();
            let known = known.join(", ");
            let why = format!("There is no clip {clip}. Known clips are {known}.");
            return Err(SceneError::Component(id, why));
        };
        figure.once = !found.repeat;
        if figure.now == clip {
            figure.time = 0.;
        }
        figure.change(clip);
        Ok(())
    }
    /// The clip that a figure plays.
    pub fn puppet_clip(&self, id: NodeId) -> Option<&str> {
        let figure = self.figures.iter().find(|f| f.root == id)?;
        Some(&figure.now)
    }
    pub(super) fn step_puppets(&mut self, input: Input) {
        let dt = self.tick_rate().delta();
        let mut figures = std::mem::take(&mut self.figures);
        for figure in &mut figures {
            figure.time += dt;
            if let Some((_, time)) = &mut figure.last {
                *time += dt;
            }
            figure.faded = if figure.settings.fade > 0. {
                (figure.faded + dt / figure.settings.fade).min(1.)
            } else {
                1.
            };
            let ended = figure.clips.get(&figure.now);
            if figure.once && ended.is_none_or(|clip| figure.time >= clip.seconds) {
                figure.once = false;
            }
            let hero = figure.hero.and_then(|id| self.character(id));
            if let Some(hero) = hero.filter(|_| figure.settings.auto) {
                let state = hero.state();
                let way = state.velocity;
                let local = hero.settings().control == crate::scene::CharacterControl::Local;
                let push = if local { input.direction.x } else { way.x };
                if push.abs() > 0.1 && hero.settings().mode != crate::scene::CharacterMode::Walker {
                    figure.left = push < 0.;
                }
                let flat = hero.settings().mode != crate::scene::CharacterMode::Platformer;
                let speed = Vec2::new(
                    way.x,
                    if flat {
                        way.y.abs().max(way.z.abs())
                    } else {
                        0.
                    },
                );
                let free = hero.settings().mode == crate::scene::CharacterMode::TopDown;
                let wanted = if state.climbing.is_some() {
                    "climb"
                } else if state.swimming {
                    "swim"
                } else if !state.grounded && !free {
                    if way.y > 0. { "jump" } else { "fall" }
                } else if speed.length() > 0.2 {
                    "walk"
                } else {
                    "idle"
                };
                // Without its own clip it does what comes nearest.
                let near = match wanted {
                    "fall" => "jump",
                    "climb" | "swim" => "walk",
                    _ => "idle",
                };
                let known = [wanted, near, "idle"];
                let found = known
                    .into_iter()
                    .find(|name| figure.clips.contains_key(*name));
                if let Some(name) = found.filter(|_| !figure.once) {
                    figure.change(name);
                }
            }
            for (name, id, rest) in &figure.parts {
                let (way, turn, size) = figure.pose(name);
                let mut pose = *rest;
                pose.translation += way;
                pose.rotation *= Quat::from_rotation_z(turn.to_radians());
                pose.scale *= size.extend(1.);
                let _ = self.queue_local(*id, pose);
            }
            if figure.settings.mirror && figure.hero.is_some() && figure.hero != Some(figure.root) {
                // A part can be the root as well.
                if let Ok(mut pose) = self.next_local(figure.root) {
                    let side = if figure.left { -1. } else { 1. };
                    let wide = pose.scale.x.abs().max(figure.size.x.abs() * 1e-3);
                    if pose.scale.x != wide * side {
                        pose.scale.x = wide * side;
                        let _ = self.queue_local(figure.root, pose);
                    }
                }
            }
        }
        self.figures = figures;
    }
}
