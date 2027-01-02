//! Save only durable progress at a deliberate checkpoint boundary.
use crate::{
    GameScene, SceneRunner, Session,
    host::Stage,
    save::{self, Checkpoints, SaveData, Slot, Source},
};
use bevy::prelude::*;
use std::path::PathBuf;

pub trait CheckpointScene: GameScene {
    type Snapshot: SaveData + Send + Sync + 'static;
    /// Equal keys represent the same checkpoint. None prevents captures, for
    /// example after falling, while opening a map, or during a cutscene.
    fn checkpoint_key(&self) -> Option<u64>;
    fn checkpoint(&self) -> Self::Snapshot;
    /// Rebuild transient state, camera samples, entities and timers as needed.
    /// Do not mutate the scene on validation failure.
    fn restore_checkpoint(&mut self, snapshot: Self::Snapshot) -> Result<(), String>;
}

/// A local slot for a standalone game. Provide an explicit Slot for an
/// embedded app with an RNKit-owned data root or a different user profile.
pub fn local_slot<T: SaveData>() -> Option<Slot<T>> {
    Some(Slot::new(data_folder(T::GAME)?.join("checkpoint.rns")))
}

/// The private folder of a game on this device, for saves and keys. It may
/// not exist yet. None for an unusable name or without a home folder.
pub fn data_folder(id: &str) -> Option<PathBuf> {
    if id.is_empty()
        || id.len() > 160
        || id.starts_with('.')
        || id.ends_with('.')
        || !id
            .bytes()
            .all(|v| v.is_ascii_alphanumeric() || b"._-".contains(&v))
    {
        return None;
    }
    #[cfg(target_os = "android")]
    let root = bevy::android::ANDROID_APP.get()?.internal_data_path()?;
    #[cfg(target_vendor = "apple")]
    let root = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
    #[cfg(windows)]
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    #[cfg(not(any(windows, target_vendor = "apple", target_os = "android")))]
    let root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/share")))?;
    root.is_absolute().then(|| root.join(id))
}

#[derive(Resource, Debug, Default)]
pub struct CheckpointStatus {
    pub restored: Option<Source>,
    pub revision: Option<save::Revision>,
    pub saving: bool,
    pub last_error: Option<String>,
}
#[derive(Resource)]
struct Files<T: SaveData + Send + Sync + 'static> {
    queue: Checkpoints<T>,
    key: Option<u64>,
}

/// Call once before mounting the runner. Game actions never run disk I/O.
/// Closing or suspending the host flushes accepted work. A load error installs
/// no writer, so playing without the save cannot overwrite the problem file.
pub fn resume<S: CheckpointScene>(
    app: &mut App,
    scene: &mut S,
    slot: Slot<S::Snapshot>,
) -> Result<Option<Source>, save::Error> {
    if app.world().contains_resource::<CheckpointStatus>() {
        return Err(save::Error::Invalid(
            "another checkpoint stream is already active".into(),
        ));
    }
    let (queue, current) = Checkpoints::open(slot)?;
    let restored = current.as_ref().map(|record| record.source);
    if let Some(record) = current {
        scene
            .restore_checkpoint(record.data)
            .map_err(save::Error::Invalid)?;
    }
    app.insert_resource(CheckpointStatus {
        restored,
        revision: queue.revision(),
        ..default()
    });
    app.insert_resource(Files {
        queue,
        key: scene.checkpoint_key(),
    })
    .add_systems(
        Update,
        persist::<S>.after(Stage::Simulate).before(Stage::Present),
    );
    Ok(restored)
}

fn persist<S: CheckpointScene>(
    session: Res<Session<SceneRunner<S>>>,
    mut files: ResMut<Files<S::Snapshot>>,
    mut status: ResMut<CheckpointStatus>,
    controls: Res<crate::host::Controls>,
) {
    if status.last_error.is_some() {
        return;
    }
    let scene = &session.game.scene;
    let key = scene.checkpoint_key();
    let mut result = if key.is_some() && key != files.key {
        files.key = key;
        files.queue.submit(scene.checkpoint())
    } else {
        files.queue.poll().map(|_| ())
    };
    if result.is_ok() && controls.suspended && files.queue.pending() {
        result = files.queue.flush();
    }
    if let Err(e) = result {
        error!("Checkpoint write failed, preserving the previous slot ({e})");
        status.last_error = Some(e.to_string());
    }
    if files.queue.revision() != status.revision {
        status.revision = files.queue.revision();
    }
    if files.queue.pending() != status.saving {
        status.saving = files.queue.pending();
    }
}
