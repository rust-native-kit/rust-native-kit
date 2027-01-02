//! Two original test textures, exercised through the regular project importer.
//! The source files and project are both owned by the test instance.
use anyhow::{Result, ensure};
use rnkit_game::scene::{SceneDocument, Sprite2D, SpritePlayback};
use rnkit_studio::Project;
use std::path::Path;

pub(super) fn prepare(dir: &Path) -> Result<()> {
    let project = Project::open(dir)?;
    for (i, name) in ["Aurora.png", "Lagoon.png"].iter().enumerate() {
        let path = dir.join(name);
        image::RgbaImage::from_fn(160, 128, |x, y| {
            let x = x as f32 - 79.5;
            let y = y as f32 - 63.5;
            let edge = ((x.abs() - 59.).max(0.).hypot((y.abs() - 43.).max(0.)) - 18.).clamp(0., 1.);
            let band = (0.5 + 0.5 * (0.052 * x + 0.071 * y).sin()).powi(2);
            let t = if i == 0 {
                [117. + 65. * band, 79. + 59. * band, 246.]
            } else {
                [34. + 33. * band, 151. + 74. * band, 207. + 29. * band]
            };
            image::Rgba([
                t[0] as u8,
                t[1] as u8,
                t[2] as u8,
                (255. * (1. - edge)) as u8,
            ])
        })
        .save(&path)?;
        project.add_image(name, &path)?;
    }
    Ok(())
}
pub(super) fn verify(file: &Path) -> Result<()> {
    let scene = SceneDocument::load(file)?;
    ensure!(
        scene.nodes().len() == 2,
        "Expected a box followed by a sprite"
    );
    let placed = scene
        .nodes()
        .last()
        .unwrap()
        .1
        .read::<Sprite2D>(Sprite2D::KEY)?
        .unwrap();
    ensure!(
        placed.image.id.as_str() == "image.lagoon" && placed.playback == SpritePlayback::PingPong,
        "Expected the assigned image and saved playback mode"
    );
    Ok(())
}
