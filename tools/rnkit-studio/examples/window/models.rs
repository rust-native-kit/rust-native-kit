//! A self-contained importer probe. Both inputs belong to this test process.
use anyhow::{Context, Result, ensure};
use rnkit_game::scene::{Model3D, ModelPlayback, SceneDocument};
use rnkit_studio::Project;
use std::{fs, path::Path};

#[path = "../../../../crates/rnkit-game-assets/tests/fixtures/crystal.rs"]
mod crystal;

pub(super) fn prepare(dir: &Path) -> Result<()> {
    let project = Project::open(dir)?;
    let (mut doc, data) = crystal::parts();
    doc["materials"][0]["emissiveFactor"] = serde_json::json!([0.02, 0.14, 0.75]);
    doc["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"] =
        serde_json::json!([0.05, 0.35, 1.0, 1.0]);
    for (name, bytes) in [
        ("Azure.glb", crystal::encode(&doc, &data)),
        ("Jade.glb", crystal::glb()),
    ] {
        let path = dir.join(name);
        fs::write(&path, bytes)?;
        project.add_model(name, &path)?;
    }
    Ok(())
}

pub(super) fn verify(file: &Path) -> Result<()> {
    let scene = SceneDocument::load(file)?;
    ensure!(
        scene.nodes().len() == 2,
        "Expected the original box and a model"
    );
    let m = scene
        .nodes()
        .last()
        .unwrap()
        .1
        .read::<Model3D>(Model3D::KEY)?
        .context("Model was not saved")?;
    ensure!(
        m.asset.id.as_str() == "model.jade"
            && m.scene == 1
            && m.clip == 1
            && m.playback == ModelPlayback::Loop
            && m.bounds.unwrap().size == [1., 1.5, 1.],
        "Expected Jade's Slide clip on Cut stone"
    );
    Ok(())
}
