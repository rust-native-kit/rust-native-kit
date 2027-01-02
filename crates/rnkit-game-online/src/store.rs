//! One save per account on the server.
use crate::{Account, identity};
use rnkit_game_save::{Error, SaveData, Slot};
use std::{
    collections::HashMap,
    io,
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread::JoinHandle,
};

struct Queue<T> {
    /// Only the newest state of each account.
    waiting: HashMap<Account, T>,
    /// Being written right now.
    writing: Option<(Account, T)>,
    failed: Vec<(Account, Error)>,
    closed: bool,
}
struct Shared<T> {
    queue: Mutex<Queue<T>>,
    changed: Condvar,
}
impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, Queue<T>> {
        self.queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Files under one folder, written by a thread of their own so that the game
/// loop never waits for the disk. Each save keeps the one before it as a
/// backup. Let one server process own a folder.
pub struct AccountStore<T: SaveData + Clone + Send + 'static> {
    folder: PathBuf,
    shared: Arc<Shared<T>>,
    worker: Option<JoinHandle<()>>,
}
fn slot<T: SaveData>(folder: &std::path::Path, account: &Account) -> Slot<T> {
    // The name never becomes a path. Two levels keep folders small.
    let name = identity::to_hex(&identity::fingerprint(account.as_str().as_bytes()));
    Slot::new(folder.join(&name[..2]).join(format!("{}.save", &name[2..])))
}
impl<T: SaveData + Clone + Send + 'static> AccountStore<T> {
    pub fn open(folder: impl Into<PathBuf>) -> io::Result<Self> {
        let folder = folder.into();
        std::fs::create_dir_all(&folder)?;
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue {
                waiting: HashMap::new(),
                writing: None,
                failed: Vec::new(),
                closed: false,
            }),
            changed: Condvar::new(),
        });
        let (theirs, root) = (shared.clone(), folder.clone());
        let worker = std::thread::Builder::new()
            .name("account saves".into())
            .spawn(move || work(&theirs, &root))?;
        Ok(Self {
            folder,
            shared,
            worker: Some(worker),
        })
    }
    /// The newest state, also when it is still on its way to the disk. None
    /// for a new account.
    pub fn load(&self, account: &Account) -> Result<Option<T>, Error> {
        {
            let queue = self.shared.lock();
            if let Some(data) = queue.waiting.get(account) {
                return Ok(Some(data.clone()));
            }
            if let Some((_, data)) = queue.writing.as_ref().filter(|(a, _)| a == account) {
                return Ok(Some(data.clone()));
            }
        }
        Ok(slot::<T>(&self.folder, account).load()?.map(|l| l.data))
    }
    /// Save soon. A newer state replaces one that is still waiting.
    pub fn save(&self, account: &Account, data: T) {
        self.shared.lock().waiting.insert(account.clone(), data);
        self.shared.changed.notify_all();
    }
    /// Wait until everything is on the disk.
    pub fn flush(&self) {
        let mut queue = self.shared.lock();
        while !(queue.waiting.is_empty() && queue.writing.is_none()) {
            queue = self
                .shared
                .changed
                .wait(queue)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
    /// Accounts that could not be saved since the last call. Save them again
    /// or tell the operator.
    pub fn failures(&self) -> Vec<(Account, Error)> {
        std::mem::take(&mut self.shared.lock().failed)
    }
}
fn work<T: SaveData + Clone>(shared: &Shared<T>, folder: &std::path::Path) {
    loop {
        let (account, data) = {
            let mut queue = shared.lock();
            loop {
                if let Some(account) = queue.waiting.keys().next().cloned() {
                    let data = queue.waiting.remove(&account).expect("just seen");
                    queue.writing = Some((account.clone(), data.clone()));
                    break (account, data);
                }
                if queue.closed {
                    return;
                }
                queue = shared
                    .changed
                    .wait(queue)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        };
        let slot = slot::<T>(folder, &account);
        let made = slot.path().parent().map_or(Ok(()), std::fs::create_dir_all);
        let result = made.map_err(Error::from).and_then(|()| slot.write(&data));
        let mut queue = shared.lock();
        queue.writing = None;
        if let Err(e) = result {
            queue.failed.push((account, e));
        }
        shared.changed.notify_all();
    }
}
impl<T: SaveData + Clone + Send + 'static> Drop for AccountStore<T> {
    /// Finishes all waiting saves.
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.changed.notify_all();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    struct Farm {
        coins: u32,
    }
    impl SaveData for Farm {
        const GAME: &'static str = "farm";
        fn validate(&self) -> Result<(), String> {
            (self.coins < 1000).then_some(()).ok_or("too rich".into())
        }
    }

    #[test]
    fn the_newest_state_of_each_account_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let name = |i: u32| Account::new(format!("player/../{i}")).unwrap();
        {
            let store = AccountStore::open(dir.path().join("saves")).unwrap();
            assert_eq!(store.load(&name(1)).unwrap(), None);
            for coins in 0..300 {
                store.save(&name(coins % 3), Farm { coins });
                assert_eq!(store.load(&name(coins % 3)).unwrap(), Some(Farm { coins }));
            }
            store.save(&name(9), Farm { coins: 5000 });
            store.flush();
            let failed = store.failures();
            assert_eq!((failed.len(), &failed[0].0), (1, &name(9)));
            store.save(&name(4), Farm { coins: 44 });
        }
        let store = AccountStore::<Farm>::open(dir.path().join("saves")).unwrap();
        for (i, coins) in [(0, 297), (1, 298), (2, 299), (4, 44)] {
            assert_eq!(store.load(&name(i)).unwrap(), Some(Farm { coins }));
        }
        // Nothing escaped from the folder.
        let outside: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(outside.len(), 1);
    }
}
