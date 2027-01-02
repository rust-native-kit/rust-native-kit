//! Off-thread asset ingestion. A delayed reply may only update the window
//! which requested it, even if another project is already open.
use super::{Command, PreparedVisual, Visual};
use anyhow::{Context, Result};
use rnkit_game::scene::{AssetId, NodeId};
use rnkit_game::{DeliveryError, GameHandle, assets::Platform};
use rnkit_studio::Project;
use std::{path::PathBuf, thread, time::Duration};

pub(super) enum Job {
    Pack,
    Clip(String, PathBuf),
    Image(String, PathBuf),
    Model(String, PathBuf),
    Prepare {
        model: bool,
        assets: u64,
        id: AssetId,
        target: Option<NodeId>,
        selection: Option<NodeId>,
        revision: u64,
    },
}

impl Job {
    fn run(self, project: Project) -> Result<Command> {
        let result = match self {
            Self::Clip(name, file) => {
                let id = project.add_audio(&name, &file)?;
                (
                    format!("Ready • {id}   Select a node and choose Assign."),
                    Some(id),
                )
            }
            Self::Image(name, file) => {
                let id = project.add_image(&name, &file)?;
                (
                    format!("Ready • {id}   Place in 2D or assign to a 3D shape."),
                    Some(id),
                )
            }
            Self::Model(name, file) => {
                let id = project.add_model(&name, &file)?;
                (
                    format!("Ready • {id}   Place in 3D or assign to a selection."),
                    Some(id),
                )
            }
            Self::Pack => (project.compile_assets(Platform::Portable)?, None),
            Self::Prepare {
                model,
                assets,
                id,
                target,
                selection,
                revision,
            } => {
                let source = if model {
                    let info = project.model_definition(&id)?;
                    Visual::Model(id, std::sync::Arc::new(info))
                } else {
                    let (sprite, size) = project.prepare_sprite(id)?;
                    Visual::Sprite(sprite, size)
                };
                return Ok(Command::VisualPrepared(Ok(PreparedVisual {
                    source,
                    assets,
                    target,
                    selection,
                    revision,
                })));
            }
        };
        Ok(Command::Imported(Ok(result)))
    }
}
pub(super) fn import(project: Project, job: Job, h: &GameHandle<Command>) -> Result<()> {
    let h = h
        .pinned()
        .context("Studio closed before the import started")?;
    thread::Builder::new()
        .name("rnkit-studio-import".into())
        .spawn(move || {
            let preparing = matches!(job, Job::Prepare { .. });
            let mut reply = std::panic::catch_unwind(|| job.run(project))
                .map_err(|_| "Asset worker panicked".to_owned())
                .and_then(|v| v.map_err(|e| format!("{e:#}")))
                .unwrap_or_else(|error| {
                    if preparing {
                        Command::VisualPrepared(Err(error))
                    } else {
                        Command::Imported(Err(error))
                    }
                });
            loop {
                match h.try_send(reply) {
                    Ok(()) | Err(DeliveryError::Closed(_)) => break,
                    Err(DeliveryError::Full(command)) => {
                        // A full queue should never leave the import button disabled.
                        reply = command;
                        thread::sleep(Duration::from_millis(16));
                    }
                }
            }
        })?;
    Ok(())
}
