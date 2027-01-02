//! Plays the lines of a cutscene on the fixed clock.
use super::*;
use crate::{
    render::CameraPose,
    scene::{CutLine, CutStep, Cutscene, Ease, LocalTransform, SceneCamera, SceneError},
};

#[derive(Component, Clone, Debug)]
pub(super) struct SceneCutscene(Cutscene);
pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Cutscene, _, _>(Cutscene::KEY, Cutscene::validate, |cut, e, _| {
            e.insert(SceneCutscene(cut.clone()));
        })
        .expect("reserved cutscene component");
}
/// The hero stands still while it plays.
#[derive(Resource)]
pub(super) struct Directed;

/// A view that replaces the camera of the game.
#[derive(Clone, Copy, Debug)]
struct View {
    pose: CameraPose,
    center: Vec2,
    zoom: f32,
    /// 0 is the camera of the game, 1 this view.
    part: f32,
}
impl View {
    fn between(self, next: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            pose: self.pose.between(next.pose, t),
            center: self.center.lerp(next.center, t),
            zoom: mix(self.zoom, next.zoom),
            part: mix(self.part, next.part),
        }
    }
}
#[derive(Debug)]
struct Blend {
    from: View,
    to: Shot,
    start: f32,
    over: f32,
    ease: Ease,
}
#[derive(Clone, Debug)]
enum Shot {
    At {
        node: NodeId,
        look: Option<NodeId>,
        zoom: f32,
    },
    Game,
}
#[derive(Debug)]
struct Glide {
    node: NodeId,
    from: LocalTransform,
    step: CutStep,
    start: f32,
    over: f32,
    ease: Ease,
}
#[derive(Debug)]
pub(super) struct Playing {
    owner: NodeId,
    lines: Vec<CutLine>,
    next: usize,
    ticks: u64,
    view: Option<(View, View)>,
    blend: Option<Blend>,
    glides: Vec<Glide>,
    talk: Option<String>,
    /// Somebody shows the talk, and the time waits for it.
    waiting: bool,
    told: Vec<String>,
}

impl ScenePlayer {
    /// Play the cutscene of an object from its beginning. Another one that is
    /// playing ends first, as if it was skipped.
    pub fn play_cutscene(&mut self, id: NodeId) -> SceneResult<()> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        let Some(SceneCutscene(cut)) = self.world().get(entity) else {
            return Err(SceneError::Component(id, "Attach a cutscene first.".into()));
        };
        let lines = cut.lines().map_err(|e| SceneError::Component(id, e))?;
        self.skip_cutscene();
        self.cutscene = Some(Box::new(Playing {
            owner: id,
            lines,
            next: 0,
            ticks: 0,
            view: None,
            blend: None,
            glides: Vec::new(),
            talk: None,
            waiting: false,
            told: Vec::new(),
        }));
        self.sim.world_mut().insert_resource(Directed);
        Ok(())
    }
    pub fn cutscene(&self) -> Option<NodeId> {
        self.cutscene.as_ref().map(|cut| cut.owner)
    }
    /// Seconds since it began, without the time of its talks.
    pub fn cutscene_time(&self) -> Option<f32> {
        let cut = self.cutscene.as_ref()?;
        Some(cut.ticks as f32 * self.tick_rate().delta())
    }
    /// Everything that is still to come happens at once, so the game goes on
    /// in the same place as after watching. Talks are left out.
    pub fn skip_cutscene(&mut self) {
        let Some(mut cut) = self.cutscene.take() else {
            return;
        };
        for glide in std::mem::take(&mut cut.glides) {
            self.glide(&glide, f32::INFINITY);
        }
        while let Some(line) = cut.lines.get(cut.next).cloned() {
            cut.next += 1;
            if matches!(line.step, CutStep::End) {
                break;
            }
            if let Some(glide) = self.direct(&line, &mut cut, 0.) {
                self.glide(&glide, f32::INFINITY);
            }
        }
        self.cut_told.append(&mut cut.told);
        self.sim.world_mut().remove_resource::<Directed>();
    }
    /// The words of `tell` in cutscenes since the last call.
    pub fn take_cutscene_told(&mut self) -> Vec<String> {
        std::mem::take(&mut self.cut_told)
    }
    /// The talk that a cutscene wants to show now. Call `cutscene_goes_on`
    /// when it is over. `TalkBox::follow` does both.
    pub fn take_cutscene_talk(&mut self) -> Option<String> {
        let cut = self.cutscene.as_mut()?;
        let talk = cut.talk.take()?;
        cut.waiting = true;
        Some(talk)
    }
    pub fn cutscene_goes_on(&mut self) {
        if let Some(cut) = &mut self.cutscene {
            cut.waiting = false;
        }
    }

    fn glide(&mut self, glide: &Glide, time: f32) {
        let t = if glide.over > 0. {
            glide.ease.at((time - glide.start) / glide.over)
        } else {
            1.
        };
        let mut pose = glide.from;
        match glide.step {
            CutStep::Move(_, way) => pose.translation += way * t,
            CutStep::Turn(_, turn) => {
                let turn = turn * t * std::f32::consts::PI / 180.;
                pose.rotation *= Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z);
            }
            _ => return,
        }
        // Something that is moved by physics stays where it is.
        let _ = self.queue_local(glide.node, pose);
    }
    /// Begin a line. Returns a movement that goes on.
    fn direct(&mut self, line: &CutLine, cut: &mut Playing, time: f32) -> Option<Glide> {
        let node = |player: &Self, name: &str| player.scene_names.get(name).copied();
        match &line.step {
            CutStep::Camera { at, look, zoom } => {
                let to = Shot::At {
                    node: node(self, at)?,
                    look: look.as_ref().and_then(|name| node(self, name)),
                    zoom: *zoom,
                };
                self.cut_to(to, line, cut, time);
            }
            CutStep::Follow => self.cut_to(Shot::Game, line, cut, time),
            CutStep::Move(name, _) | CutStep::Turn(name, _) => {
                let id = node(self, name)?;
                return Some(Glide {
                    node: id,
                    from: self.next_local(id).ok()?,
                    step: line.step.clone(),
                    start: time,
                    over: line.over,
                    ease: line.ease,
                });
            }
            CutStep::Animate(name, trigger) => {
                let id = node(self, name)?;
                if let Err(error) = self.trigger_animation(id, trigger) {
                    eprintln!("Cutscene line {}: {error}", line.line);
                }
            }
            CutStep::Show(name) | CutStep::Hide(name) => {
                let id = node(self, name)?;
                let _ = self.set_visible(id, matches!(line.step, CutStep::Show(_)));
            }
            CutStep::Talk(name) => cut.talk = Some(name.clone()),
            CutStep::Tell(words) => cut.told.push(words.clone()),
            CutStep::End => {}
        }
        None
    }
    fn cut_to(&mut self, to: Shot, line: &CutLine, cut: &mut Playing, time: f32) {
        let target = self.view_of(&to);
        let from = match (cut.view, target) {
            (Some((_, now)), _) => now,
            // From the game: the same place, but not yet seen.
            (None, Some(view)) => View { part: 0., ..view },
            (None, None) => return,
        };
        cut.blend = Some(Blend {
            from,
            to,
            start: time,
            over: line.over,
            ease: line.ease,
        });
    }
    fn view_of(&self, shot: &Shot) -> Option<View> {
        let Shot::At { node, look, zoom } = shot else {
            return None;
        };
        let world = self.node(*node)?.world;
        let eye = world.w_axis.truncate();
        let ahead = -world.z_axis.truncate().normalize_or(Vec3::Z);
        let seen = look.and_then(|id| Some(self.node(id)?.world.w_axis.truncate()));
        let target = seen.filter(|seen| seen.distance(eye) > 1e-3);
        Some(View {
            pose: CameraPose {
                eye,
                target: target.unwrap_or(eye + ahead),
            },
            center: seen.unwrap_or(eye).truncate(),
            zoom: *zoom,
            part: 1.,
        })
    }
    /// Before the systems of a tick.
    pub(super) fn step_cutscene(&mut self) {
        if let Some(id) = self.cut_first.take() {
            let _ = self.play_cutscene(id);
        }
        let Some(mut cut) = self.cutscene.take() else {
            return;
        };
        if cut.waiting || cut.talk.is_some() {
            if let Some((last, now)) = &mut cut.view {
                *last = *now;
            }
            self.cutscene = Some(cut);
            return;
        }
        let time = cut.ticks as f32 * self.tick_rate().delta();
        let mut over = false;
        while let Some(line) = cut
            .lines
            .get(cut.next)
            .filter(|line| line.at <= time)
            .cloned()
        {
            cut.next += 1;
            over = matches!(line.step, CutStep::End);
            if over {
                break;
            }
            if let Some(glide) = self.direct(&line, &mut cut, time) {
                cut.glides.retain(|old| {
                    old.node != glide.node
                        || std::mem::discriminant(&old.step) != std::mem::discriminant(&glide.step)
                });
                cut.glides.push(glide);
            }
            if cut.talk.is_some() {
                break;
            }
        }
        for glide in std::mem::take(&mut cut.glides) {
            self.glide(&glide, time);
            if time < glide.start + glide.over {
                cut.glides.push(glide);
            }
        }
        if let Some(blend) = &cut.blend {
            let t = if blend.over > 0. {
                blend.ease.at((time - blend.start) / blend.over)
            } else {
                1.
            };
            // Follows a shot that moves, also after it was reached.
            let to = self.view_of(&blend.to).unwrap_or(View {
                part: 0.,
                ..blend.from
            });
            let now = blend.from.between(to, t);
            // A hard cut must not glide for one picture.
            let last = match cut.view {
                Some((_, last)) if blend.over > 0. || time > blend.start => last,
                _ => now,
            };
            cut.view = Some((last, now));
        }
        self.cut_told.append(&mut cut.told);
        let moving =
            !cut.glides.is_empty() || cut.blend.as_ref().is_some_and(|b| time < b.start + b.over);
        over |= cut.next == cut.lines.len() && !moving && cut.talk.is_none();
        cut.ticks += 1;
        if over {
            self.cutscene = Some(cut);
            self.skip_cutscene();
        } else {
            self.cutscene = Some(cut);
        }
    }
    /// The camera of the game, or what the cutscene shows instead.
    pub(super) fn cut_camera(&self, game: SceneCamera) -> SceneCamera {
        let Some((last, now)) = self.cutscene.as_ref().and_then(|cut| cut.view) else {
            return game;
        };
        let view = last.between(now, self.alpha);
        match game {
            SceneCamera::Planar {
                center,
                points_per_unit,
            } => SceneCamera::Planar {
                center: center.lerp(view.center, view.part),
                points_per_unit: points_per_unit * (1. + (view.zoom - 1.) * view.part),
            },
            SceneCamera::Spatial { pose, fov_y } => {
                let near = 2. * ((fov_y * 0.5).tan() / view.zoom).atan();
                SceneCamera::Spatial {
                    pose: pose.between(view.pose, view.part),
                    fov_y: fov_y + (near - fov_y) * view.part,
                }
            }
        }
    }
}
