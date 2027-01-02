//! Read the saved development scene without converting unrelated assets.
//! Studio enables the interactive backends in advance for unsaved changes.
use super::*;
use rnkit_game_scene::{ComponentCatalog, SceneDocument, WidgetData};

pub(super) fn advertises(features: &serde_json::Value, name: &str, value: &str) -> bool {
    features
        .get(name)
        .and_then(|v| v.as_array())
        .is_some_and(|f| f.iter().any(|i| i == value))
}

pub(super) fn select(
    features: &serde_json::Value,
    widgets: bool,
    audio: bool,
    bodies: [usize; 2],
) -> Vec<&'static str> {
    let mut out = Vec::new();
    if audio && advertises(features, "scene-audio", "rnkit-game/audio") {
        out.push("scene-audio");
    }
    if widgets && advertises(features, "scene-ui", "rnkit-game/2d") {
        out.push("scene-ui");
    }
    // Projects created before the physics switches still have a direct
    // rnkit-game dependency. Cargo can forward features to it without a
    // manifest rewrite. Custom runtimes opt in with their own scene flags.
    let standard = advertises(features, "scene-audio", "rnkit-game/audio")
        || advertises(features, "scene-ui", "rnkit-game/2d");
    for (count, local, forward) in [
        (bodies[0], "scene-physics2d", "rnkit-game/physics2d"),
        (bodies[1], "scene-physics3d", "rnkit-game/physics3d"),
    ] {
        if count == 0 {
            continue;
        }
        if advertises(features, local, forward) {
            out.push(local);
        } else if standard {
            out.push(forward);
        }
    }
    out
}

pub(super) fn flag(package: &str, feature: &str) -> String {
    if feature.contains('/') {
        feature.into()
    } else {
        format!("{package}/{feature}")
    }
}

#[derive(Default)]
struct Needs {
    widgets: bool,
    audio: bool,
    bodies: [usize; 2],
}

fn saved(
    root: &Path,
    features: &serde_json::Value,
    assets: Option<(&Path, &str)>,
) -> Result<Vec<&'static str>> {
    let scene = root.join("scenes/main.scene");
    let path = scene.canonicalize().with_context(|| {
        format!(
            "open {}. Save the starting scene in Studio first",
            scene.display()
        )
    })?;
    ensure!(
        path.starts_with(root),
        "scenes/main.scene resolves outside the project"
    );
    let catalog = ComponentCatalog::from_project(root).context("check game.components.json")?;
    let mut needs = Needs::default();
    check(
        root,
        &path,
        "scenes/main.scene",
        &catalog,
        assets,
        &mut needs,
    )?;
    // A level can be the only one with sound, a HUD or physics. The features
    // of the build cover all of them, because levels open while playing.
    if let Some((manifest, _)) = assets
        && root.join(manifest).is_file()
    {
        check_story(root, manifest)?;
        for (id, level) in rnkit_game_assets::scene_paths(root, manifest)
            .with_context(|| format!("list the levels in {}", manifest.display()))?
        {
            if level != path {
                check(root, &level, id.as_str(), &catalog, assets, &mut needs)?;
            }
        }
    }
    Ok(select(features, needs.widgets, needs.audio, needs.bodies))
}

/// Mistakes of the writer are shown before anything is compiled.
fn check_story(root: &Path, manifest: &Path) -> Result<()> {
    let paths = rnkit_game_assets::kind_paths(root, manifest, "story")?;
    let mut files = Vec::new();
    for (id, path) in paths {
        let text = std::fs::read_to_string(&path).with_context(|| format!("read story {id}"))?;
        files.push((
            path.strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string(),
            text,
        ));
    }
    let files = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()));
    rnkit_game_story::Story::parse_files(files)?;
    Ok(())
}

fn check(
    root: &Path,
    path: &Path,
    name: &str,
    catalog: &ComponentCatalog,
    assets: Option<(&Path, &str)>,
    needs: &mut Needs,
) -> Result<()> {
    let doc = SceneDocument::load(path).with_context(|| format!("check {name}"))?;
    catalog
        .validate(&doc)
        .with_context(|| format!("check {name} against game.components.json"))?;
    if let Some((manifest, "3d")) = assets {
        rnkit_asset_compiler::check_scene_models(root, manifest, &doc, false)
            .with_context(|| format!("check 3D models in {name} against {}", manifest.display()))?;
        rnkit_asset_compiler::check_scene_surfaces(root, manifest, &doc)
            .with_context(|| format!("check surfaces in {name} against {}", manifest.display()))?;
    }
    if let Some((manifest, "2d")) = assets {
        rnkit_asset_compiler::check_scene_sprites(root, manifest, &doc, false)
            .with_context(|| format!("check sprites in {name} against {}", manifest.display()))?;
    }
    needs.widgets |= doc.has_level_curtain()
        || doc
            .nodes()
            .any(|(_, node)| node.components.contains_key(WidgetData::KEY));
    needs.audio |= !doc
        .sound_clips()
        .with_context(|| format!("check the sounds in {name}"))?
        .is_empty();
    let bodies = doc
        .body_counts()
        .with_context(|| format!("check rigid bodies in {name}"))?;
    for (total, count) in needs.bodies.iter_mut().zip(bodies) {
        *total += count;
    }
    Ok(())
}

pub(crate) fn plan(dir: &Path) -> Result<()> {
    let project = Project::read(dir).context("open game.json")?;
    let workspace = metadata(&project.root)?;
    let member = project.member(&workspace)?;
    let manifest = project
        .cfg
        .assets
        .as_deref()
        .zip(project.cfg.dimension.as_deref());
    let features = saved(&project.root, &member.features, manifest)?;
    println!(
        "{}",
        serde_json::json!({"package":member.name,"binary":project.cfg.bin(),"features":features})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn select_only_what_is_used_and_advertised() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().canonicalize()?;
        let path = root.join("scenes/main.scene");
        fs::create_dir(root.join("scenes"))?;
        let features = json!({"scene-audio":["rnkit-game/audio"],"scene-ui":["rnkit-game/2d"]});
        let mut doc = json!({"version":1,"name":"scene","next_id":2,"nodes":{"1":{"name":"Root","components":{}}}});
        let saved = |root: &Path, features: &serde_json::Value| {
            super::saved(root, features, Some((Path::new("assets.json"), "2d")))
        };
        assert!(saved(&root, &features).is_err());
        fs::write(&path, doc.to_string())?;
        assert!(saved(&root, &features)?.is_empty());
        doc["nodes"]["1"]["components"][WidgetData::KEY] = json!(WidgetData::default());
        fs::write(&path, doc.to_string())?;
        assert_eq!(saved(&root, &features)?, ["scene-ui"]);
        doc["nodes"]["1"]["components"]["rnkit.audio_source"] = json!({"clip":{"$asset":"bell"}});
        fs::write(&path, doc.to_string())?;
        assert_eq!(saved(&root, &features)?, ["scene-audio", "scene-ui"]);
        assert!(saved(&root, &json!({"scene-audio":[],"scene-ui":["other"]}))?.is_empty());
        doc["nodes"]["1"]["components"]
            .as_object_mut()
            .unwrap()
            .remove(WidgetData::KEY);
        fs::write(&path, doc.to_string())?;
        assert_eq!(saved(&root, &features)?, ["scene-audio"]);
        let body_key = rnkit_game_scene::Body::KEY;
        doc["nodes"]["1"]["components"][body_key] = json!({"space":"2d"});
        fs::write(&path, doc.to_string())?;
        assert_eq!(
            saved(&root, &features)?,
            ["scene-audio", "rnkit-game/physics2d"]
        );
        let physics = json!({"scene-physics2d":["rnkit-game/physics2d"],"scene-physics3d":["rnkit-game/physics3d"]});
        assert_eq!(saved(&root, &physics)?, ["scene-physics2d"]);
        doc["nodes"]["1"]["components"][body_key] = json!({"space":"3d"});
        fs::write(&path, doc.to_string())?;
        assert_eq!(saved(&root, &physics)?, ["scene-physics3d"]);
        assert_eq!(flag("game", "rnkit-game/physics2d"), "rnkit-game/physics2d");
        assert_eq!(flag("game", "scene-physics2d"), "game/scene-physics2d");
        doc["nodes"]["1"]["components"]["rnkit.sprite"] = json!({"image":{"$asset":"missing"}});
        fs::write(&path, doc.to_string())?;
        fs::write(root.join("assets.json"), r#"{"version":1,"assets":[]}"#)?;
        let reason = format!("{:#}", saved(&root, &features).unwrap_err());
        assert!(
            reason.contains("main.scene")
                && reason.contains("assets.json")
                && reason.contains("missing"),
            "{reason}"
        );
        assert!(super::saved(&root, &features, None).is_ok());
        doc["nodes"]["1"]["components"]["rnkit.model"] = json!({"asset":{"$asset":"missing-mesh"}});
        fs::write(&path, doc.to_string())?;
        let error =
            super::saved(&root, &features, Some((Path::new("assets.json"), "3d"))).unwrap_err();
        assert!(format!("{error:#}").contains("missing-mesh"));
        // The feature is needed by a level that only opens later.
        fs::write(
            &path,
            r#"{"version":1,"name":"scene","next_id":1,"nodes":{}}"#,
        )?;
        assert!(saved(&root, &physics)?.is_empty());
        doc["nodes"]["1"]["components"] = json!({(body_key): {"space":"3d"}});
        fs::write(root.join("scenes/cave.scene"), doc.to_string())?;
        fs::write(
            root.join("assets.json"),
            r#"{"version":1,"assets":[{"id":"main","kind":"scene","source":"scenes/main.scene"},{"id":"cave","kind":"scene","source":"scenes/cave.scene"}]}"#,
        )?;
        assert_eq!(saved(&root, &physics)?, ["scene-physics3d"]);
        doc["nodes"]["1"]["components"][body_key]["space"] = json!("4d");
        fs::write(root.join("scenes/cave.scene"), doc.to_string())?;
        let error = format!("{:#}", saved(&root, &physics).unwrap_err());
        assert!(error.contains("check cave"), "{error}");
        fs::write(root.join("game.components.json"), "bad")?;
        assert!(saved(&root, &features).is_err());
        Ok(())
    }
}
