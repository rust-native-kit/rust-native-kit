//! Store progression at sanctuary milestones. Rebuild actors on stable
//! ground instead of restoring an old Rapier handle or a half-finished hit.
use super::{
    quest::{Goal, Quest},
    world::{ENTRY, GATE},
};
use rnkit_game::{
    bevy,
    checkpoint::CheckpointScene,
    prelude::*,
    save::serde::{Deserialize, Serialize},
};

#[derive(Serialize, Deserialize)]
#[serde(crate = "rnkit_game::save::serde", deny_unknown_fields)]
pub struct Snapshot {
    defeated: [bool; 4],
    hp: u32,
    flasks: u32,
    energy: u32,
    ticks: u64,
    complete: bool,
}
impl SaveData for Snapshot {
    const GAME: &'static str = "org.rnkit.skyreach";
    fn validate(&self) -> Result<(), String> {
        let guards = self.defeated[..3].iter().all(|&v| v);
        if self.flasks > 2
            || !(1..=12).contains(&self.hp)
            || self.energy > 100
            || self.ticks > 60 * 3600 * 24 * 365
            || self.defeated[3] && !guards
            || self.complete && !self.defeated[3]
        {
            return Err("inconsistent sanctuary record".into());
        }
        Ok(())
    }
}

impl CheckpointScene for Quest {
    type Snapshot = Snapshot;
    fn checkpoint_key(&self) -> Option<u64> {
        if self.goal == Goal::Fallen {
            return None;
        }
        Some(
            u64::from(self.seals)
                + match self.goal {
                    Goal::Gate => 1,
                    Goal::Complete => 2,
                    _ => 0,
                },
        )
    }
    fn checkpoint(&self) -> Snapshot {
        Snapshot {
            defeated: std::array::from_fn(|i| !self.enemies[i].unit.hp.alive()),
            hp: self.hero.hp.remaining(),
            flasks: self.flasks,
            energy: self.energy,
            ticks: self.ticks,
            complete: self.goal == Goal::Complete,
        }
    }
    fn restore_checkpoint(&mut self, data: Snapshot) -> Result<(), String> {
        data.validate()?;
        let mut next = Quest::new();
        next.touch = self.touch;
        next.tier = self.tier;
        next.scale = self.scale;
        for (unit, dead) in next.enemies.iter_mut().zip(data.defeated) {
            if dead {
                unit.unit.hp.damage(unit.unit.hp.maximum(), 0);
                unit.unit.down = 36;
                unit.agent.defeat();
                if !unit.boss {
                    next.seals += 1;
                }
            }
        }
        next.hero.level = 1 + u8::from(next.seals >= 2);
        next.hero.hp.damage(12 - data.hp, 0);
        next.flasks = data.flasks;
        next.energy = data.energy;
        next.ticks = data.ticks;
        let (p, goal) = if data.complete {
            (GATE, Goal::Complete)
        } else if data.defeated[3] {
            (vec3(0., 3.6, -25.8), Goal::Gate)
        } else if next.seals == 3 {
            (vec3(0., 3.6, -18.4), Goal::Warden)
        } else if data.defeated[0] && data.defeated[1] {
            (vec3(0., 0., -4.3), Goal::Seals)
        } else if next.seals > 0 {
            (vec3(0., 0., 4.1), Goal::Seals)
        } else {
            (ENTRY, Goal::Seals)
        };
        next.goal = goal;
        next.reset_on_ground(p);
        *self = next;
        Ok(())
    }
}
pub(crate) fn attach(app: &mut bevy::app::App, game: &mut Quest) {
    use rnkit_game::checkpoint::{local_slot, resume};
    let slot = local_slot::<Snapshot>();
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let mut slot = slot;
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let arg = std::env::args().find_map(|a| a.strip_prefix("--slot=").map(str::to_owned));
        if std::env::args().any(|a| a == "--no-save") {
            return;
        }
        if let Some(path) = arg {
            slot = Some(Slot::new(path));
        } else if game.replay || std::env::args().any(|a| a == "--profile") {
            return;
        }
    }
    if let Some(slot) = slot {
        match resume(app, game, slot) {
            Ok(Some(source)) => eprintln!("Resumed checkpoint from {source:?}"),
            Ok(None) => {}
            Err(e) => eprintln!("Checkpoint unavailable. Saving is disabled ({e})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resume_at_every_seal_resets_camera_and_preserves_rewards() {
        let mut q = Quest::new();
        q.set_replay(true);
        let mut run = SceneRunner::new(q).session();
        let mut checked = 0;
        for _ in 0..2400 {
            run.step(Input::default());
            let q = &run.game.scene;
            if q.seals > checked {
                checked = q.seals;
                let mut resumed = Quest::new();
                resumed.restore_checkpoint(q.checkpoint()).unwrap();
                assert_eq!(resumed.pose.eye, resumed.previous_pose.eye);
                assert_eq!(resumed.hero.hp.remaining(), q.hero.hp.remaining());
                assert_eq!((resumed.seals, resumed.hero.level), (q.seals, q.hero.level));
                resumed.set_replay(true);
                let mut restored = SceneRunner::new(resumed).session();
                for _ in 0..2100 {
                    restored.step(Input::default());
                    if restored.game.scene.goal == Goal::Complete {
                        break;
                    }
                }
                assert_eq!(
                    restored.game.scene.goal,
                    Goal::Complete,
                    "checkpoint {checked}"
                );
            }
            if checked == 3 {
                break;
            }
        }
        assert_eq!(checked, 3);
    }
}
