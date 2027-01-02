//! Commands are consumed once, immediately before the body's physics step.
//! The fixed world owns the motors. Only the last result is visible to users.
use super::*;
use crate::render::CameraPose;
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
use crate::scene::CharacterControl;
use crate::scene::{BodySpace, Character, SceneCamera, SceneError};

/// A completed movement tick. Positions and velocities are world space, +Y up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharacterState {
    /// Actual displacement per second including moving supports and sliding.
    pub velocity: Vec3,
    pub grounded: bool,
    pub jumped: bool,
    pub landed: bool,
    pub dashed: bool,
    pub wall: bool,
    pub ceiling: bool,
    pub sliding: bool,
    pub crushed: bool,
    /// The feet do not reach the ground of a lake. Only in 3D.
    pub swimming: bool,
    /// The ladder the character holds on to.
    pub climbing: Option<NodeId>,
    /// Only changes on a successful jump. Useful for slower property panels.
    pub last_jump: Option<u64>,
    pub last_land: Option<u64>,
}

#[derive(Component, Clone, Debug)]
pub struct SceneCharacter {
    settings: Character,
    state: CharacterState,
    pending: Option<Input>,
}
impl SceneCharacter {
    pub fn settings(&self) -> &Character {
        &self.settings
    }
    pub fn state(&self) -> CharacterState {
        self.state
    }
    pub fn grounded(&self) -> bool {
        self.state.grounded
    }
    /// The last write wins. A command also overrides local input for one tick.
    pub fn queue(&mut self, input: Input) -> Result<(), String> {
        if !input.direction.length_squared().is_finite() {
            return Err("Use a finite movement direction.".into());
        }
        self.pending = Some(input);
        Ok(())
    }
    #[cfg(any(feature = "physics2d", feature = "physics3d"))]
    pub(super) fn take(&mut self, local: Input) -> Input {
        let mut input = self.pending.take().unwrap_or_else(|| {
            if self.settings.control == CharacterControl::Local {
                local
            } else {
                Input::default()
            }
        });
        if !input.direction.length_squared().is_finite() {
            input.direction = Vec2::ZERO;
        }
        input
    }
    #[cfg(any(feature = "physics2d", feature = "physics3d"))]
    pub(super) fn publish(&mut self, mut state: CharacterState, tick: u64) {
        state.last_jump = if state.jumped {
            Some(tick)
        } else {
            self.state.last_jump
        };
        state.last_land = if state.landed {
            Some(tick)
        } else {
            self.state.last_land
        };
        self.state = state;
    }
}

pub(super) fn register(registry: &mut ComponentRegistry) {
    registry
        .register_with::<Character, _, _>(Character::KEY, Character::validate, |settings, e, _| {
            e.insert(SceneCharacter {
                settings: *settings,
                state: CharacterState::default(),
                pending: None,
            });
        })
        .expect("reserved character component");
}

/// How far the player looks around in this tick, in points of the mouse.
#[derive(Default, Resource)]
#[cfg_attr(
    not(any(feature = "physics2d", feature = "physics3d")),
    allow(dead_code)
)]
pub(super) struct Look(pub(super) Vec2);

#[derive(Default, Resource)]
pub(super) struct CameraTracks {
    pub(super) local: [Option<NodeId>; 2],
    pub(super) planar: Option<(NodeId, Vec2, Vec2)>,
    pub(super) spatial: Option<(NodeId, CameraPose, CameraPose)>,
}
#[cfg(any(feature = "physics2d", feature = "physics3d"))]
impl CameraTracks {
    pub(super) fn clear(&mut self, space: BodySpace) {
        match space {
            BodySpace::Planar => self.planar = None,
            BodySpace::Spatial => self.spatial = None,
        }
    }
    #[cfg(feature = "physics2d")]
    pub(super) fn center(&mut self, id: NodeId, center: Vec2) {
        let from = self.planar.map_or(center, |(_, _, to)| to);
        self.planar = Some((id, from, center));
    }
    #[cfg(feature = "physics3d")]
    pub(super) fn pose(&mut self, id: NodeId, pose: CameraPose) {
        let from = self.spatial.map_or(pose, |(_, _, to)| to);
        self.spatial = Some((id, from, pose));
    }
}
impl ScenePlayer {
    pub fn character(&self, id: NodeId) -> Option<&SceneCharacter> {
        self.world().get(self.instance.entity(id)?)
    }
    /// Drive a scripted character, or override local input for the next tick.
    /// A subsequent tick without a command releases scripted controls.
    pub fn queue_character(&mut self, id: NodeId, input: Input) -> SceneResult<()> {
        let entity = self.instance.entity(id).ok_or(SceneError::Missing(id))?;
        self.sim
            .world_mut()
            .get_mut::<SceneCharacter>(entity)
            .ok_or_else(|| {
                SceneError::Component(id, "Add Character before sending movement.".into())
            })?
            .queue(input)
            .map_err(|e| SceneError::Component(id, e))
    }
    /// Turn the view of the local 3D character in the next tick, by points of
    /// the mouse or a finger. `step_context` does this for a project.
    pub fn look(&mut self, points: Vec2) {
        let points = if points.is_finite() {
            points
        } else {
            Vec2::ZERO
        };
        self.sim.world_mut().insert_resource(Look(points));
    }
    /// Whether the mouse should turn the view, and not point at things. True
    /// for a first-person character that is not held.
    pub fn captures_cursor(&self) -> bool {
        let Some(hero) = self.local_character(BodySpace::Spatial) else {
            return false;
        };
        let held =
            self.world().contains_resource::<super::talker::Held>() || self.cutscene().is_some();
        !held
            && self.character(hero).is_some_and(|c| {
                c.settings.look_speed > 0.
                    && c.settings.view == crate::scene::CharacterView::FirstPerson
            })
    }
    /// The locally controlled character, available before the first tick.
    pub fn local_character(&self, space: BodySpace) -> Option<NodeId> {
        self.world().get_resource::<CameraTracks>()?.local[usize::from(space == BodySpace::Spatial)]
    }
    /// Active follow target, once the first movement tick has completed.
    pub fn camera_target(&self, space: BodySpace) -> Option<NodeId> {
        let tracks = self.world().get_resource::<CameraTracks>()?;
        match space {
            BodySpace::Planar => tracks.planar.map(|t| t.0),
            BodySpace::Spatial => tracks.spatial.map(|t| t.0),
        }
    }
    /// Resolve the view for rendering *and* picking. Keeps the caller's zoom
    /// or field of view. Sampling again does not advance the follow camera.
    pub fn follow_camera(&self, base: SceneCamera) -> SceneCamera {
        self.cut_camera(self.hero_camera(base))
    }
    fn hero_camera(&self, base: SceneCamera) -> SceneCamera {
        let Some(t) = self.world().get_resource::<CameraTracks>() else {
            return base;
        };
        match base {
            SceneCamera::Planar {
                points_per_unit, ..
            } => t.planar.map(|(_, a, b)| SceneCamera::Planar {
                center: a.lerp(b, self.alpha),
                points_per_unit,
            }),
            SceneCamera::Spatial { fov_y, .. } => t.spatial.map(|(_, a, b)| SceneCamera::Spatial {
                pose: a.between(b, self.alpha),
                fov_y,
            }),
        }
        .unwrap_or(base)
    }
}
