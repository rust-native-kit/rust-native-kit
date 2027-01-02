use rnkit_asset_compiler::{Options, build};
use rnkit_game_assets::Platform;
use rnkit_game_scene::{Body, BodySpace, SceneDocument, WidgetData, json};
use std::fs;

#[test]
fn hud_feature_detection_tracks_data_on_cold_and_warm_builds() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let manifest = root.join("assets.json");
    let opts = Options::new(Platform::Portable, root.join("build/main.rnp"));
    fs::write(
        &manifest,
        json!({"version":1,"assets":[
            {"id":"main","kind":"scene","source":"main.scene"},
            {"id":"panel","kind":"prefab","source":"panel.scene"}
        ]})
        .to_string(),
    )
    .unwrap();
    for (main, panel) in [
        (false, false),
        (true, false),
        (true, true),
        (false, true),
        (false, false),
    ] {
        for (name, enabled) in [("main", main), ("panel", panel)] {
            let mut scene = SceneDocument::new(name).unwrap();
            scene
                .edit(|e| {
                    let id = e.insert("Root", None)?;
                    if enabled {
                        e.node(id)?.set(WidgetData::KEY, WidgetData::default())?;
                        let body = e.insert("Body", Some(id))?;
                        let space = if name == "main" {
                            BodySpace::Planar
                        } else {
                            BodySpace::Spatial
                        };
                        e.node(body)?.set(Body::KEY, Body::dynamic(space))?;
                    }
                    Ok(())
                })
                .unwrap();
            scene.save(root.join(format!("{name}.scene"))).unwrap();
        }
        let count = usize::from(main) + usize::from(panel);
        let cold = build(&manifest, &opts).unwrap();
        let warm = build(&manifest, &opts).unwrap();
        assert_eq!((cold.widgets, warm.widgets), (count, count));
        let counts = [usize::from(main), usize::from(panel)];
        assert_eq!((cold.bodies, warm.bodies), (counts, counts));
        assert!(warm.unchanged && warm.converted.is_empty() && warm.reused.len() == 2);
    }
}
