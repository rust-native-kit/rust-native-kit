//! Durable checkpoint format for the first Moonlit Pass layout.
use super::{Bloomfall, Outcome};
use rnkit_game::{
    bevy,
    checkpoint::CheckpointScene,
    prelude::*,
    save::serde::{Deserialize, Serialize},
};
#[derive(Serialize, Deserialize)]
#[serde(crate = "rnkit_game::save::serde", deny_unknown_fields)]
pub struct Snapshot {
    shrine: u32,
    elapsed: u64,
    taken: Vec<bool>,
    defeated: Vec<bool>,
    won: bool,
}
impl SaveData for Snapshot {
    const GAME: &'static str = "org.rnkit.bloomfall";
    fn validate(&self) -> Result<(), String> {
        if self.taken.len() > 4096
            || self.defeated.len() > 1024
            || self.elapsed > 60 * 3600 * 24 * 365
        {
            return Err("invalid pass checkpoint".into());
        }
        Ok(())
    }
}
impl CheckpointScene for Bloomfall {
    type Snapshot = Snapshot;
    fn checkpoint_key(&self) -> Option<u64> {
        match self.state {
            Outcome::Fallen => None,
            Outcome::Victory => Some(u64::MAX),
            Outcome::Playing => Some(self.checkpoint as u64),
        }
    }
    fn checkpoint(&self) -> Snapshot {
        Snapshot {
            shrine: self.checkpoint as u32,
            elapsed: self.elapsed,
            won: self.state == Outcome::Victory,
            defeated: self.level.foes.iter().map(|f| !f.hp.alive()).collect(),
            taken: self.level.pickups.iter().map(|(_, v)| *v).collect(),
        }
    }
    fn restore_checkpoint(&mut self, saved: Snapshot) -> Result<(), String> {
        saved.validate()?;
        let mut next = Self {
            touch: self.touch,
            replay: self.replay,
            ..Self::default()
        };
        if saved.shrine as usize > next.level.shrines.len()
            || saved.defeated.len() != next.level.foes.len()
            || saved.taken.len() != next.level.pickups.len()
        {
            return Err("incompatible pass map".into());
        }
        for (foe, dead) in next.level.foes.iter_mut().zip(saved.defeated) {
            if dead {
                foe.hp.damage(foe.hp.maximum(), 0);
                foe.ai.defeat();
            } else if foe.boss && saved.won {
                return Err("the Warden is still active".into());
            }
        }
        for ((_, flag), taken) in next.level.pickups.iter_mut().zip(saved.taken) {
            *flag = taken;
            next.collected += usize::from(taken);
        }
        next.elapsed = saved.elapsed;
        next.checkpoint = saved.shrine as usize;
        next.revive();
        if saved.won {
            next.player.teleport(next.level.end);
            next.camera.center = next.level.end + next.camera.offset;
            next.last_camera = next.camera.center;
            next.state = Outcome::Victory;
        }
        *self = next;
        Ok(())
    }
}
pub(crate) fn attach(app: &mut bevy::app::App, game: &mut Bloomfall) {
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
    fn every_shrine_can_resume_into_a_completed_run() {
        let mut run = SceneRunner::new(Bloomfall::replay()).session();
        let mut n = 0;
        for _ in 0..4800 {
            run.step(Input::default());
            let b = &run.game.scene;
            if b.checkpoint > n {
                n = b.checkpoint;
                let mut next = Bloomfall::replay();
                next.restore_checkpoint(b.checkpoint()).unwrap();
                assert_eq!(next.collected, b.collected);
                assert_eq!(next.camera.center, next.last_camera);
                let mut restored = SceneRunner::new(next).session();
                for _ in 0..4200 {
                    restored.step(Input::default());
                    if restored.game.scene.state != Outcome::Playing {
                        break;
                    }
                }
                assert_eq!(restored.game.scene.state, Outcome::Victory, "shrine {n}");
            }
            if b.state != Outcome::Playing {
                break;
            }
        }
        assert_eq!(n, 2);
    }
}
