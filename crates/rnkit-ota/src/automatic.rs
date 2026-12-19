//! Release-only integration for generated hosts. The first mount stays
//! offline. No request runs while a candidate is still on probation.
use crate::{Config, Launch, Store};
use anyhow::{Context, Result, ensure};
use rnkit_animation::{Alarm, AnimationClock};
use rnkit_runtime::preview::Startup;
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    thread,
};

pub fn data_directory() -> Option<PathBuf> {
    #[cfg(windows)]
    return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_vendor = "apple")]
    return Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support"));
    #[cfg(not(any(target_vendor = "apple", windows)))]
    None
}

struct Session {
    launch: RefCell<Launch>,
    store: Store,
    feed: String,
    failed: Cell<bool>,
    // Keep one-shot alarms alive until the root is destroyed. Timer callbacks
    // hold weak references so closing a window cancels outstanding work.
    alarms: RefCell<Vec<Alarm>>,
}

pub fn prepare(metadata: &str, dir: PathBuf) -> Option<Rc<dyn Startup>> {
    match open(metadata, dir) {
        Ok(session) => Some(Rc::new(session)),
        Err(err) => {
            eprintln!("OTA unavailable. Using packaged app ({err:#}).");
            None
        }
    }
}

fn open(metadata: &str, dir: PathBuf) -> Result<Session> {
    ensure!(dir.is_absolute(), "missing application directory");
    let config: Config = serde_json::from_str(metadata)?;
    let target = std::env::consts::OS;
    let host = config.host(target)?;
    let path = dir
        .join("rust-native-kit")
        .join(&host.app_id)
        .join(target)
        .join("updates");
    let feed = config
        .feeds
        .get(target)
        .context("missing update feed")?
        .clone();
    let store = Store::open(path, host)?;
    let launch = store.activate()?;
    eprintln!(
        "RNKit {} code_version={}",
        if launch.is_patch() { "patch" } else { "native" },
        launch.code_version()
    );
    Ok(Session {
        launch: RefCell::new(launch),
        store,
        feed,
        failed: Cell::new(false),
        alarms: RefCell::new(vec![]),
    })
}

impl Session {
    fn later(
        self: &Rc<Self>,
        clock: AnimationClock,
        ms: u32,
        callback: impl Fn(&Rc<Self>) -> Result<()> + 'static,
    ) {
        let weak = Rc::downgrade(self);
        let alarm = clock.alarm(
            ms,
            Rc::new(move || {
                if let Some(session) = weak.upgrade()
                    && let Err(err) = callback(&session)
                {
                    eprintln!("OTA startup check failed ({err:#})");
                }
            }),
        );
        if let Some(alarm) = alarm {
            self.alarms.borrow_mut().push(alarm);
        } else {
            eprintln!("OTA host could not schedule a UI callback");
        }
    }
    fn check(&self) {
        let store = self.store.clone();
        let url = self.feed.clone();
        if let Err(err) = thread::Builder::new()
            .name("rnkit-updates".into())
            .spawn(move || {
                match store
                    .bucket()
                    .and_then(|bucket| store.check_https(&url, bucket))
                {
                    Ok(Some(v)) => eprintln!("RNKit staged code_version={v} for next launch"),
                    Ok(None) => {}
                    Err(err) => eprintln!("OTA check skipped ({err:#})"),
                }
            })
        {
            eprintln!("Could not start update worker ({err})");
        }
    }
}

impl Startup for Session {
    fn mounted(self: Rc<Self>, clock: AnimationClock) {
        // Both command hosts apply their command batch after mount returns.
        // Wait for the next turn of the platform UI loop before timing health.
        self.later(clock, 32, move |owner| {
            // Only a new update waits to be confirmed. The packaged app and
            // an update that was confirmed earlier look for the next one now.
            if owner.failed.get() || !owner.launch.borrow().on_trial() {
                owner.check();
                return Ok(());
            }
            owner.launch.borrow_mut().first_frame_presented()?;
            owner.later(clock, 10_100, |s| {
                if !s.failed.get() {
                    let mut launch = s.launch.borrow_mut();
                    launch.confirm()?;
                    eprintln!("RNKit confirmed code_version={}", launch.code_version());
                }
                s.check();
                Ok(())
            });
            Ok(())
        });
    }
    fn failed(&self) {
        self.failed.set(true);
        if let Err(err) = self.launch.borrow().reject_failed() {
            eprintln!("Failed to retire OTA version ({err:#})");
        }
    }
}
