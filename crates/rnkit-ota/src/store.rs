use super::*;
use anyhow::bail;
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// Use a private persistent directory, scoped to one application and target.
/// All mutation is serialized. Network I/O never holds the store lock.
#[derive(Clone)]
pub struct Store {
    dir: PathBuf,
    host: Host,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    highest: u64,
    key_epoch: u64,
    pending: Option<u64>,
    confirmed: Option<u64>,
    previous: Option<u64>,
    /// The candidate that is running and has not been confirmed yet.
    attempting: Option<u64>,
    /// Launches of the candidate that ended before it was confirmed.
    #[serde(default, skip_serializing_if = "none")]
    strikes: u8,
}
fn none(strikes: &u8) -> bool {
    *strikes == 0
}

/// A candidate may end this many launches without being confirmed. Closing
/// the app early looks the same as a crash, so one of them proves nothing.
#[cfg(any(feature = "host", test))]
const TRIES: u8 = 2;

impl State {
    fn reject(&mut self, v: u64) {
        if self.pending == Some(v) {
            self.pending = None;
            self.strikes = 0;
        }
        if self.confirmed == Some(v) {
            self.confirmed = self.previous.take();
        }
        if self.attempting == Some(v) {
            self.attempting = None;
            self.strikes = 0;
        }
    }
    /// The last launch ended while `v` was still on trial.
    #[cfg(any(feature = "host", test))]
    fn unfinished(&mut self, v: u64) {
        if self.confirmed == Some(v) {
            // Written by an earlier kit, which put every launch on trial.
            self.strikes = 0;
            return;
        }
        self.strikes += 1;
        if self.strikes >= TRIES {
            eprintln!("Update {v} did not finish starting {TRIES} times. Leaving it out.");
            self.strikes = 0;
        } else if self.pending.is_none() {
            eprintln!("Update {v} did not finish starting. Trying it once more.");
            self.pending = Some(v);
        } else {
            // A newer candidate arrived in the meantime.
            self.strikes = 0;
        }
    }
}
fn read(reader: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= limit, "oversized OTA response");
    Ok(bytes)
}
struct StoreLock(File);

impl Drop for StoreLock {
    fn drop(&mut self) {
        // A concurrent process launch can temporarily duplicate the descriptor.
        // End the lock here even when this is not the last close.
        #[cfg(target_os = "android")]
        let _ = rustix::fs::flock(&self.0, rustix::fs::FlockOperation::Unlock);
        #[cfg(not(target_os = "android"))]
        let _ = self.0.unlock();
    }
}

fn lock(dir: &Path, file: &str) -> Result<StoreLock> {
    let f = File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(file))?;
    // std::fs::File::try_lock is unsupported on Android.
    #[cfg(target_os = "android")]
    rustix::fs::flock(&f, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .context("OTA store busy")?;
    #[cfg(not(target_os = "android"))]
    f.try_lock().context("OTA store busy")?;
    Ok(StoreLock(f))
}
impl Store {
    pub fn open(dir: impl Into<PathBuf>, host: Host) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self { dir, host })
    }
    fn state(&self) -> Result<State> {
        match File::open(self.dir.join("state.json")) {
            Ok(file) => Ok(serde_json::from_slice(&read(file, 4096)?)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(State::default()),
            Err(e) => Err(e.into()),
        }
    }
    fn write(&self, name: &str, chunks: &[&[u8]]) -> Result<()> {
        let mut tmp = tempfile::NamedTempFile::new_in(&self.dir)?;
        for chunk in chunks {
            tmp.write_all(chunk)?;
        }
        tmp.as_file().sync_all()?;
        tmp.persist(self.dir.join(name))?;
        #[cfg(unix)]
        File::open(&self.dir)?.sync_all()?;
        Ok(())
    }
    fn commit(&self, state: &State) -> Result<()> {
        self.write("state.json", &[&serde_json::to_vec(state)?])?;
        // Retain only a staged candidate and the two latest good releases.
        // Never collect before the new state is durable.
        let keep = [
            state.pending,
            state.confirmed,
            state.previous,
            state.attempting,
        ];
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if let Some(version) = name
                    .to_str()
                    .and_then(|s| s.strip_suffix(".rnkitpatch"))
                    .and_then(|v| v.parse::<u64>().ok())
                    && !keep.contains(&Some(version))
                {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
        Ok(())
    }
    fn eligible(&self, index: &Index, state: &State) -> Result<()> {
        ensure!(
            index.release.code_version > state.highest.max(self.host.code_version),
            "already received or older OTA version"
        );
        ensure!(index.release.epoch >= state.key_epoch, "retired OTA key");
        Ok(())
    }
    #[cfg(feature = "automatic")]
    pub(crate) fn bucket(&self) -> Result<u8> {
        let _guard = lock(&self.dir, "update.lock")?;
        let path = self.dir.join("bucket");
        if path.is_file() {
            let b = read(File::open(path)?, 1)?;
            ensure!(b.len() == 1 && b[0] < 100, "invalid local rollout bucket");
            return Ok(b[0]);
        }
        let mut byte = [0u8];
        loop {
            getrandom::fill(&mut byte).map_err(|e| anyhow::anyhow!("rollout entropy: {e}"))?;
            if byte[0] < 200 {
                break;
            }
        }
        let bucket = byte[0] % 100;
        self.write("bucket", &[&[bucket]])?;
        Ok(bucket)
    }
    pub fn stage(&self, metadata: &[u8], image: &[u8]) -> Result<u64> {
        let index = self.host.index(metadata, true)?;
        ensure!(index.release.rollout_percent != 0, "rollout paused");
        index.authenticate(image)?;
        let _guard = lock(&self.dir, "update.lock")?;
        let mut state = self.state()?;
        self.eligible(&index, &state)?;
        let v = index.release.code_version;
        self.write(
            &format!("{v}.rnkitpatch"),
            &[&(metadata.len() as u32).to_le_bytes(), metadata, image],
        )?;
        state.highest = v;
        state.key_epoch = index.release.epoch;
        state.pending = Some(v);
        state.strikes = 0;
        self.commit(&state)?;
        Ok(v)
    }
    /// Use a stable per-installation bucket in 0..100. Fetch only the exact
    /// content-addressed path from the authenticated index.
    pub fn check_with<R: Read>(
        &self,
        bucket: u8,
        mut fetch: impl FnMut(&str) -> Result<R>,
    ) -> Result<Option<u64>> {
        ensure!(bucket < 100, "invalid installation bucket");
        let meta = read(fetch("latest.json")?, MAX_INDEX)?;
        let index = self.host.index(&meta, true)?;
        let state = self.state()?;
        let r = &index.release;
        if r.rollout_percent <= bucket || r.code_version <= state.highest {
            return Ok(None);
        }
        self.eligible(&index, &state)?;
        let bytes = read(fetch(&r.url)?, r.size)?;
        Ok(Some(self.stage(&meta, &bytes)?))
    }
    /// Blocking. Run on an application worker after presenting the first frame.
    #[cfg(feature = "https")]
    pub fn check_https(&self, base: &str, bucket: u8) -> Result<Option<u64>> {
        self.check_tls(base, bucket, ureq::tls::TlsConfig::default())
    }
    #[cfg(feature = "https")]
    fn check_tls(&self, base: &str, bucket: u8, tls: ureq::tls::TlsConfig) -> Result<Option<u64>> {
        config::validate_url(base)?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .https_only(true)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        self.check_with(bucket, |file| {
            let response = agent
                .get(format!("{}/{file}", base.trim_end_matches('/')))
                .call()?;
            ensure!(response.status() == 200, "unexpected OTA response");
            Ok(response.into_body().into_reader())
        })
    }
    #[cfg(any(feature = "host", test))]
    fn load(&self, v: u64) -> Result<Vec<u8>> {
        let mut file = File::open(self.dir.join(format!("{v}.rnkitpatch")))?;
        let mut len = [0; 4];
        file.read_exact(&mut len)?;
        let len = u32::from_le_bytes(len) as usize;
        ensure!(len <= MAX_INDEX, "bad index size");
        let mut metadata = vec![0; len];
        file.read_exact(&mut metadata)?;
        // Expiration controls new downloads. Already authenticated installations
        // must still boot offline after the CDN metadata expires.
        let index = self.host.index(&metadata, false)?;
        ensure!(index.release.code_version == v, "mismatched cached version");
        let image = read(file, index.release.size)?;
        // The embedded runtime decodes and validates this image in prepare.
        // Authenticate the exact bytes here without decoding the module twice.
        index.authenticate_bytes(&image)?;
        Ok(image)
    }
    /// Called once on the UI thread before mounting the first root. A trap
    /// while building a candidate discards it and retries the previous code.
    #[cfg(feature = "host")]
    pub fn activate(&self) -> Result<Launch> {
        self.start(|image, health| {
            rnkit_vm_embedded::launch(image, health).map_err(anyhow::Error::msg)
        })
    }
    #[cfg(any(feature = "host", test))]
    pub(crate) fn start(
        &self,
        mut prepare: impl FnMut(&[u8], Health) -> Result<()>,
    ) -> Result<Launch> {
        let owner = std::sync::Arc::new(lock(&self.dir, "launch.lock")?);
        let _guard = lock(&self.dir, "update.lock")?;
        let mut state = self.state()?;
        let mut saved = state.clone();
        if let Some(v) = state.attempting.take() {
            state.unfinished(v);
        }
        let native = self.host.code_version;
        state.highest = state.highest.max(native);
        for entry in [
            &mut state.pending,
            &mut state.confirmed,
            &mut state.previous,
        ] {
            if entry.is_some_and(|n| n <= native) {
                *entry = None;
            }
        }
        while let Some(v) = state.pending.or(state.confirmed) {
            let image = match self.load(v) {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!("Ignoring cached update {v}: {e}");
                    state.reject(v);
                    continue;
                }
            };
            // Only a candidate is on trial. Set its durable marker before
            // the first instruction. An update that was confirmed once runs
            // without one, so closing the app early cannot take it away.
            let trial = state.pending == Some(v);
            if trial {
                state.attempting = Some(v);
                state.pending = None;
            }
            if state != saved {
                self.commit(&state)?;
                saved = state.clone();
            }
            let health = Health::default();
            if let Err(e) = prepare(&image, health.clone()) {
                eprintln!("Update {v} failed to start: {e}");
                state.reject(v);
                continue;
            }
            return Ok(Launch {
                code_version: v,
                store: self.clone(),
                health: Some(health),
                trial,
                frame: None,
                _owner: owner,
            });
        }
        if state != saved {
            self.commit(&state)?;
        }
        Ok(Launch {
            code_version: native,
            store: self.clone(),
            health: None,
            trial: false,
            frame: None,
            _owner: owner,
        })
    }
}

type Health = std::rc::Rc<std::cell::Cell<Option<bool>>>;
/// Retain for the lifetime of the root. Report the first visible frame from
/// the platform and confirm health on its UI thread after the grace period.
pub struct Launch {
    code_version: u64,
    store: Store,
    health: Option<Health>,
    trial: bool,
    frame: Option<Instant>,
    _owner: std::sync::Arc<StoreLock>,
}
impl Launch {
    pub fn code_version(&self) -> u64 {
        self.code_version
    }
    pub fn is_patch(&self) -> bool {
        self.health.is_some()
    }
    /// A new update that still has to be confirmed. One that was confirmed
    /// on an earlier launch is not on trial again.
    pub fn on_trial(&self) -> bool {
        self.trial
    }
    /// A guest can trap after the grace period. Retire it permanently even
    /// then, without losing any newer update staged in the meantime.
    pub fn reject_failed(&self) -> Result<()> {
        let Some(health) = &self.health else {
            return Ok(());
        };
        ensure!(health.get() == Some(false), "guest has not failed");
        let _guard = lock(&self.store.dir, "update.lock")?;
        let mut state = self.store.state()?;
        state.reject(self.code_version);
        self.store.commit(&state)
    }
    pub fn first_frame_presented(&mut self) -> Result<()> {
        if let Some(health) = &self.health {
            ensure!(
                health.get() == Some(true),
                "patch has not mounted successfully"
            );
            self.frame.get_or_insert_with(Instant::now);
        }
        Ok(())
    }
    pub fn confirm(&mut self) -> Result<()> {
        let Some(health) = &self.health else {
            return Ok(());
        };
        if !self.trial {
            return Ok(());
        }
        ensure!(health.get() == Some(true), "patch is not healthy");
        ensure!(
            self.frame
                .is_some_and(|f| f.elapsed() >= Duration::from_secs(10)),
            "wait for ten healthy seconds after the first frame"
        );
        let _guard = lock(&self.store.dir, "update.lock")?;
        let mut state = self.store.state()?;
        let v = self.code_version;
        if state.attempting != Some(v) {
            bail!("no matching trial");
        }
        if state.confirmed != Some(v) {
            state.previous = state.confirmed.replace(v);
        }
        state.attempting = None;
        state.strikes = 0;
        self.store.commit(&state)?;
        self.trial = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn an_inherited_descriptor_does_not_extend_a_store_lock() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["update.lock", "launch.lock"] {
            let guard = lock(tmp.path(), name).unwrap();
            let inherited = guard.0.try_clone().unwrap();
            assert!(lock(tmp.path(), name).is_err());
            drop(guard);
            let next = lock(tmp.path(), name).unwrap();
            drop(inherited);
            assert!(lock(tmp.path(), name).is_err());
            drop(next);
        }
    }

    #[test]
    fn crash_marker_is_durable_before_entry_and_new_store_binary_wins() {
        let tmp = tempfile::tempdir().unwrap();
        let s = Store::open(tmp.path(), crate::tests::host()).unwrap();
        let (meta, bytes) = crate::tests::bundle(11);
        s.stage(&meta, &bytes).unwrap();
        let mut app = s
            .start(|_, status| {
                assert_eq!(s.state()?.attempting, Some(11));
                status.set(Some(true));
                Ok(())
            })
            .unwrap();
        assert!(app.confirm().is_err());
        app.first_frame_presented().unwrap();
        assert!(app.confirm().is_err());
        app.frame = Some(Instant::now() - Duration::from_secs(11));
        app.confirm().unwrap();
        drop(app);
        let (meta, bytes) = crate::tests::bundle(12);
        s.stage(&meta, &bytes).unwrap();
        let app = s.start(|_, _| Ok(())).unwrap();
        assert_eq!(app.code_version(), 12);
        assert!(s.start(|_, _| Ok(())).is_err());
        drop(app);
        // Ending one launch early proves nothing. The second time does.
        let app = s.start(|_, _| Ok(())).unwrap();
        assert_eq!(app.code_version(), 12);
        drop(app);
        let app = s.start(|_, _| Ok(())).unwrap();
        assert_eq!(app.code_version(), 11);
        assert!(!tmp.path().join("12.rnkitpatch").exists());
        drop(app);
        assert!(s.stage(&meta, &bytes).is_err());
        let (meta, bytes) = crate::tests::bundle(13);
        s.stage(&meta, &bytes).unwrap();
        let updated = Store::open(
            tmp.path(),
            Host {
                code_version: 14,
                ..s.host.clone()
            },
        )
        .unwrap();
        let app = updated.start(|_, _| panic!()).unwrap();
        assert!(!app.is_patch());
        assert_eq!(app.code_version(), 14);
        assert!(!tmp.path().join("13.rnkitpatch").exists());
    }

    fn confirmed(store: &Store, version: u64) -> Launch {
        let (meta, image) = crate::tests::bundle(version);
        store.stage(&meta, &image).unwrap();
        let mut app = store
            .start(|_, status| {
                status.set(Some(true));
                Ok(())
            })
            .unwrap();
        app.frame = Some(Instant::now() - Duration::from_secs(11));
        app.confirm().unwrap();
        app
    }

    #[test]
    fn late_failure_retires_only_the_running_patch() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::open(tmp.path(), crate::tests::host()).unwrap();
        drop(confirmed(&store, 11));
        let app = confirmed(&store, 12);
        assert!(app.reject_failed().is_err());
        let (meta, image) = crate::tests::bundle(13);
        store.stage(&meta, &image).unwrap();
        app.health.as_ref().unwrap().set(Some(false));
        app.reject_failed().unwrap();
        drop(app);
        let state = store.state().unwrap();
        assert_eq!(
            (state.confirmed, state.pending, state.highest),
            (Some(11), Some(13), 13)
        );
        assert!(!tmp.path().join("12.rnkitpatch").exists());
        for _ in 0..TRIES {
            let candidate = store.start(|_, _| Ok(())).unwrap();
            assert_eq!(candidate.code_version(), 13);
            assert!(candidate.on_trial());
        }
        assert_eq!(store.start(|_, _| Ok(())).unwrap().code_version(), 11);
    }

    #[test]
    fn a_confirmed_update_stays_when_the_app_closes_early() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::open(tmp.path(), crate::tests::host()).unwrap();
        drop(confirmed(&store, 11));
        let written = fs::read(tmp.path().join("state.json")).unwrap();
        for _ in 0..5 {
            let mut app = store
                .start(|_, status| {
                    assert_eq!(store.state()?.attempting, None);
                    status.set(Some(true));
                    Ok(())
                })
                .unwrap();
            assert_eq!((app.code_version(), app.on_trial()), (11, false));
            // Nothing is left to confirm, and nothing is written.
            app.confirm().unwrap();
        }
        assert_eq!(fs::read(tmp.path().join("state.json")).unwrap(), written);
        // A state file from a kit that put every launch on trial.
        let mut state = store.state().unwrap();
        state.attempting = Some(11);
        store.commit(&state).unwrap();
        assert_eq!(store.start(|_, _| Ok(())).unwrap().code_version(), 11);
        assert_eq!(store.state().unwrap().attempting, None);
    }

    #[test]
    fn an_early_close_does_not_count_against_the_next_update() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::open(tmp.path(), crate::tests::host()).unwrap();
        let (meta, image) = crate::tests::bundle(11);
        store.stage(&meta, &image).unwrap();
        drop(store.start(|_, _| Ok(())).unwrap());
        // The second launch stays open long enough.
        let mut app = store
            .start(|_, status| {
                status.set(Some(true));
                Ok(())
            })
            .unwrap();
        assert!(app.on_trial());
        app.frame = Some(Instant::now() - Duration::from_secs(11));
        app.confirm().unwrap();
        assert!(!app.on_trial());
        drop(app);
        assert_eq!(store.state().unwrap().strikes, 0);
        let (meta, image) = crate::tests::bundle(12);
        store.stage(&meta, &image).unwrap();
        drop(store.start(|_, _| Ok(())).unwrap());
        assert_eq!(store.start(|_, _| Ok(())).unwrap().code_version(), 12);
        assert_eq!(store.start(|_, _| Ok(())).unwrap().code_version(), 11);
    }

    #[test]
    fn failed_persist_keeps_last_good_version_and_can_retry() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::open(tmp.path(), crate::tests::host()).unwrap();
        drop(confirmed(&store, 11));
        let (meta, image) = crate::tests::bundle(12);
        let blocked = tmp.path().join("12.rnkitpatch");
        fs::create_dir(&blocked).unwrap();
        assert!(store.stage(&meta, &image).is_err());
        let state = store.state().unwrap();
        assert_eq!(
            (state.highest, state.confirmed, state.pending),
            (11, Some(11), None)
        );
        fs::remove_dir(blocked).unwrap();
        assert_eq!(store.stage(&meta, &image).unwrap(), 12);
    }

    #[cfg(feature = "automatic")]
    #[test]
    fn rollout_bucket_survives_relaunch_and_rejects_invalid_data() {
        let tmp = tempfile::tempdir().unwrap();
        let open = || Store::open(tmp.path(), crate::tests::host()).unwrap();
        let bucket = open().bucket().unwrap();
        assert!(bucket < 100);
        assert_eq!(open().bucket().unwrap(), bucket);
        fs::write(tmp.path().join("bucket"), [100]).unwrap();
        assert!(open().bucket().is_err());
    }
}

#[cfg(all(test, feature = "https"))]
mod https_test;
