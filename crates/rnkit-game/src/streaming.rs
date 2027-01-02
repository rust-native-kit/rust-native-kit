//! Streaming for a standalone or embedded Bevy application. For editor
//! previews and custom loading screens use assets::ImageBank directly.
#[cfg(feature = "3d")]
pub(crate) mod models;
#[cfg(feature = "2d")]
mod sprites;
#[cfg(feature = "3d")]
pub(crate) mod surfaces;
mod worker;
use crate::{
    assets::{Bundle, ImageBank, StreamBudget},
    host::{RendererStartup, observe_renderer},
};
use bevy::prelude::*;
#[cfg(feature = "3d")]
pub use models::{ModelLibrary, ModelProject, packed_models, project_models};
#[cfg(feature = "2d")]
pub use sprites::{SpriteProject, packed_sprites, project_sprites};
use std::io::{self, Read, Seek};
#[cfg(feature = "2d")]
use worker::Worker;

/// ID of the asset that replaces the built-in font.
#[cfg(feature = "2d")]
pub const FONT: &str = "font";
/// Use the font asset named [`FONT`] of a project folder, if there is one.
/// Without it, text uses the built-in font and those of the device.
#[cfg(feature = "2d")]
pub fn project_font(
    app: &mut App,
    project: impl AsRef<std::path::Path>,
    manifest: impl AsRef<std::path::Path>,
) -> io::Result<()> {
    match crate::assets::font_path(project, manifest, FONT)? {
        Some(path) => apply_font(app, crate::save::read_bounded(&path, 64 << 20)?),
        None => Ok(()),
    }
}
/// See [`project_font`]. Reads the font from a built asset package.
#[cfg(feature = "2d")]
pub fn packed_font<R: Read + Seek>(app: &mut App, bundle: &mut Bundle<R>) -> io::Result<()> {
    match bundle.index().get(FONT) {
        Some(_) => apply_font(app, bundle.load(FONT)?.bytes),
        None => Ok(()),
    }
}
#[cfg(feature = "2d")]
fn apply_font(app: &mut App, bytes: Vec<u8>) -> io::Result<()> {
    crate::sprites::use_font(app, bytes).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Font asset {FONT} ({e})"),
        )
    })
}

/// Without a graphics card, as in a test, pictures stay uncompressed.
#[cfg(feature = "3d")]
fn block_support(
    device: Option<&bevy::render::renderer::RenderDevice>,
) -> crate::assets::BlockSupport {
    use rnkit_gpu::wgpu::Features;
    let features = device.map_or(Features::empty(), |d| d.features());
    crate::assets::BlockSupport {
        bc: features.contains(Features::TEXTURE_COMPRESSION_BC),
        astc: features.contains(Features::TEXTURE_COMPRESSION_ASTC),
    }
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct LoadingBudget {
    /// In-flight requests and bytes including compressed inputs.
    pub staging: StreamBudget,
    /// Combined logical size of the pinned textures and their replacements.
    pub textures: usize,
    /// Transfer to Bevy per update, before render extraction.
    pub frame: StreamBudget,
}
impl Default for LoadingBudget {
    fn default() -> Self {
        Self {
            staging: StreamBudget {
                requests: 32,
                bytes: 96 << 20,
            },
            textures: 128 << 20,
            frame: StreamBudget {
                requests: 3,
                bytes: 10 << 20,
            },
        }
    }
}
/// Request the small set needed for the first frame. The rest can be
/// requested later through the ImageBank resource. Reserve all handles
/// before running any Startup systems. No I/O is done on the render thread.
pub fn images<R: Read + Seek + Send + 'static>(
    app: &mut App,
    bundle: Bundle<R>,
    required: &[&str],
    budget: LoadingBudget,
) -> io::Result<()> {
    if app.world().contains_resource::<ImageBank>()
        || budget.frame.requests == 0
        || budget.frame.bytes == 0
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "duplicate image bank or empty transfer budget",
        ));
    }
    let images = app
        .world()
        .get_resource::<Assets<Image>>()
        .ok_or_else(|| io::Error::other("missing ImagePlugin"))?;
    let mut bank = ImageBank::start(bundle, budget.staging, budget.textures)?;
    for id in required {
        let Some(record) = bank.index().get(id) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("missing initial texture {id}"),
            ));
        };
        if record.size as usize > budget.frame.bytes {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{id} requires a {} byte loading frame", record.size),
            ));
        }
        bank.request(images, id)?;
    }
    if observe_renderer(app) {
        app.world()
            .resource::<RendererStartup>()
            .loading(bank.pending() != 0);
    }
    app.insert_resource(bank)
        .insert_resource(budget)
        .add_systems(PreUpdate, install);
    Ok(())
}
fn install(
    mut bank: ResMut<ImageBank>,
    budget: Res<LoadingBudget>,
    mut images: ResMut<Assets<Image>>,
    mark: Option<Res<RendererStartup>>,
    mut exit: MessageWriter<AppExit>,
    mut initial: Local<bool>,
    mut warned: Local<Option<usize>>,
) {
    if bank.pending() == 0 {
        *initial = true;
        return;
    }
    let mut failed = false;
    let transfer = bank.pump(&mut images, budget.frame, |id, e| {
        failed = true;
        error!("Texture {id} could not be installed ({e})");
    });
    match transfer {
        Ok(frame) => {
            if let Some(bytes) = frame.needs.filter(|&n| n > budget.frame.bytes) {
                if *warned != Some(bytes) {
                    warn!(
                        "Texture needs a {bytes} byte loading frame. Raise LoadingBudget.frame.bytes to proceed"
                    );
                }
                *warned = Some(bytes);
            } else {
                *warned = None;
            }
        }
        Err(e) => {
            error!("Image worker failed ({e})");
            failed = true;
        }
    }
    if failed && !*initial {
        exit.write(AppExit::error());
        return;
    }
    if !*initial && bank.pending() == 0 {
        if let Some(mark) = mark {
            mark.loading(false);
        }
        info!(
            "Initial textures installed, {} decoded bytes",
            bank.reserved_bytes()
        );
        *initial = true;
    }
}
