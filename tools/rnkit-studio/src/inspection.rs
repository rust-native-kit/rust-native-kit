//! Read-only samples of the Studio preview. The document inspector and its
//! pending edits are intentionally separate from the temporary player.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveInspection {
    pub id: NodeId,
    pub tick: u64,
    /// Parent space, from the fixed tick even when presentation is interpolated.
    pub local: LocalTransform,
    pub patrol: Option<LivePatrol>,
    pub sprite_frame: Option<u32>,
    pub model: Option<LiveModel>,
    pub body: Option<LiveBody>,
    pub character: Option<(Character, CharacterState)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveModel {
    pub scene: u16,
    pub clip: Option<u16>,
    pub time: Option<f32>,
    pub duration: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveBody {
    pub space: BodySpace,
    pub kind: BodyKind,
    pub sensor: bool,
    pub velocity: Velocity,
    pub sleeping: bool,
    pub invalid: bool,
    pub last: Option<(u64, Collision)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LivePatrol {
    pub enabled: bool,
    pub drive: PatrolDrive,
    pub target: Option<NodeId>,
    pub intent: PatrolIntent,
    pub path_state: TilePathState,
    pub floor_state: FloorPathState,
}

impl Editor {
    /// Sample only the active preview selection. Stopping drops its world
    /// and makes this return None without changing the authored inspector.
    pub fn inspect_live(&self) -> Option<LiveInspection> {
        let player = self.live.as_ref()?;
        let id = self.preview_selection?;
        let local = player.local(id).ok()?;
        let patrol = player.patrol(id).map(|control| LivePatrol {
            enabled: control.enabled,
            drive: control.settings().drive,
            target: control.settings().target,
            intent: control.intent(),
            path_state: control.path_state(),
            floor_state: control.floor_state(),
        });
        Some(LiveInspection {
            id,
            tick: player.ticks(),
            local,
            patrol,
            sprite_frame: player.sprite_frame(id),
            model: player.model(id).map(|m| {
                let clip = m.selection().animation;
                let duration = clip
                    .and_then(|i| self.model_files.get(&m.asset.id)?.clips.get(i as usize))
                    .map(|c| c.duration);
                LiveModel {
                    scene: m.scene,
                    clip,
                    duration,
                    time: duration.and_then(|len| player.model_time(id, len)),
                }
            }),
            character: player.character(id).map(|c| (*c.settings(), c.state())),
            body: player.body(id).map(|b| LiveBody {
                space: b.settings().space,
                kind: b.settings().kind,
                sensor: b.settings().sensor,
                velocity: b.velocity(),
                sleeping: b.sleeping(),
                invalid: b.issue().is_some(),
                last: player.last_collision(id),
            }),
        })
    }
}
