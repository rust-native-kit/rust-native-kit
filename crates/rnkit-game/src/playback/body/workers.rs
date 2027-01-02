//! Threads for the physics of all worlds of a program. A scene steps the same
//! with any number of them.
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, TryLockError};

/// Threads that work for one world at a time. The members of a team wait for
/// each other while they solve it. With two worlds at once each could hold
/// threads that the other waits for, and both would stand still forever.
struct Team {
    threads: Arc<ThreadPool>,
    busy: Mutex<()>,
}
impl Team {
    fn new(size: usize, name: &'static str) -> Option<Self> {
        let threads = ThreadPoolBuilder::new()
            .num_threads(size)
            .thread_name(move |i| format!("{name} {i}"))
            .build()
            .ok()?;
        Some(Self {
            threads: Arc::new(threads),
            busy: Mutex::new(()),
        })
    }
    fn try_turn(&self) -> Option<Turn<'_>> {
        let guard = match self.busy.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        Some(self.turn_with(guard))
    }
    fn turn_with<'a>(&'a self, guard: MutexGuard<'a, ()>) -> Turn<'a> {
        Turn {
            threads: self.threads.clone(),
            _busy: guard,
        }
    }
}
/// Nobody else uses these threads until this is dropped.
pub(super) struct Turn<'a> {
    pub threads: Arc<ThreadPool>,
    _busy: MutexGuard<'a, ()>,
}

/// More than four no longer make one world faster, and the picture needs some
/// as well.
fn team() -> Option<&'static Team> {
    static TEAM: OnceLock<Option<Team>> = OnceLock::new();
    TEAM.get_or_init(|| {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        Team::new((cores / 2).clamp(1, 4), "physics")
    })
    .as_ref()
}
/// For worlds that step while the team is busy, as the rooms of a server do.
fn singles() -> &'static [Team] {
    static SINGLES: OnceLock<Vec<Team>> = OnceLock::new();
    SINGLES.get_or_init(|| {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        (0..cores.min(16))
            .filter_map(|_| Team::new(1, "physics alone"))
            .collect()
    })
}
/// None when the system gives no threads. The step then uses those of rayon,
/// which are not shared with anything of this package.
pub(super) fn turn() -> Option<Turn<'static>> {
    let team = team()?;
    if let Some(turn) = team.try_turn() {
        return Some(turn);
    }
    if let Some(turn) = singles().iter().find_map(Team::try_turn) {
        return Some(turn);
    }
    let guard = team.busy.lock().unwrap_or_else(|e| e.into_inner());
    Some(team.turn_with(guard))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_shares_threads() {
        // Even one core has a team and a single.
        let all: Vec<_> = (0..2).filter_map(|_| turn()).collect();
        for (i, one) in all.iter().enumerate() {
            for other in &all[i + 1..] {
                assert!(!Arc::ptr_eq(&one.threads, &other.threads));
            }
        }
    }
}
