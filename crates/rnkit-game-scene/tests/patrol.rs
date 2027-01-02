use rnkit_game_navigation::TravelMode;
use rnkit_game_scene::*;

#[test]
fn links_remap_inside_prefabs_and_renames_do_not_change_motion() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Paths")?;
    let (parent, actor, group, target) = doc.edit(|e| {
        let root = e.insert("Template", None)?;
        let actor = e.insert("Scout", Some(root))?;
        let group = e.insert("Route", Some(root))?;
        let target = e.insert("Target", Some(root))?;
        let stop = e.insert("Stop", Some(group))?;
        e.node(stop)?.set(Waypoint::KEY, Waypoint::default())?;
        e.node(actor)?.set(
            Patrol::KEY,
            Patrol {
                target: Some(target),
                ..Patrol::new(group)
            },
        )?;
        Ok((root, actor, group, target))
    })?;
    let data = &doc.node(actor)?.components[Patrol::KEY];
    assert_eq!(data["route"], group.reference());
    assert_eq!(data["target"], target.reference());
    let prefab = Prefab::capture(&doc, parent)?;
    let mut scene = SceneDocument::new("World")?;
    let _ = scene.edit(|e| e.insert("Extra", None))?;
    let instance = scene.edit(|e| e.instantiate(&prefab, None))?;
    let copy = scene.edit(|e| e.duplicate(instance.root))?;
    let id = |key| copy.ids[&instance.ids[&key]];
    scene.edit(|e| {
        e.node(id(group))?.name = "Changed".into();
        Ok(())
    })?;
    let scene = SceneDocument::parse(&scene.bytes()?)?;
    let config = scene.node(id(actor))?.read::<Patrol>(Patrol::KEY)?.unwrap();
    assert_eq!(config.route, Some(id(group)));
    assert_eq!(config.target, Some(id(target)));
    assert_ne!(config.route, Some(instance.ids[&group]));
    Ok(())
}

#[test]
fn invalid_changes_are_atomic_and_explain_what_to_fix() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Validation")?;
    let (group, actor, child, stop) = doc.edit(|e| {
        let group = e.insert("Patrol route", None)?;
        let stop = e.insert("Stop", Some(group))?;
        e.node(stop)?.set(Waypoint::KEY, Waypoint::default())?;
        let actor = e.insert("Scout", None)?;
        let child = e.insert("Hand", Some(actor))?;
        e.node(actor)?.set(Patrol::KEY, Patrol::new(group))?;
        Ok((group, actor, child, stop))
    })?;
    let original = doc.bytes()?;
    for (data, field) in [
        (json!({"target":actor.reference()}), "target"),
        (json!({"route":child.reference()}), "route"),
        (json!({"route":stop.reference()}), "waypoint"),
        (json!({"target":5}), "rnkit.patrol"),
        (json!({"target":{"$node":1,"other":4}}), "rnkit.patrol"),
        (json!({"speed":-2}), "speed"),
        (json!({"reach":9.}), "reach"),
        (json!({"notice":20.}), "leash"),
        (json!({"memory_seconds":61.}), "memory_seconds"),
        (json!({"mode":"repeat"}), "repeat"),
    ] {
        let error = doc
            .edit(|e| e.node(actor)?.set(Patrol::KEY, data))
            .unwrap_err();
        assert!(error.to_string().contains(field), "{field}: {error}");
        assert_eq!(doc.bytes()?, original);
    }
    assert!(
        matches!(doc.edit(|e|e.delete(group)),Err(SceneError::BrokenLink{owner,target}) if owner==actor&&target==group)
    );
    let error = doc.edit(|e| e.delete(stop)).unwrap_err();
    assert!(error.to_string().contains("waypoint"));
    assert!(
        doc.edit(|e| e.node(stop)?.set(Waypoint::KEY, json!({"wait_seconds":-1})))
            .is_err()
    );
    assert_eq!(doc.bytes()?, original);
    Ok(())
}

#[test]
fn inspector_can_choose_and_clear_references_without_custom_metadata() -> SceneResult<()> {
    let catalog = ComponentCatalog::default().with_builtins()?;
    let mut doc = SceneDocument::new("Inspector")?;
    let (actor, group) = doc.edit(|e| {
        let group = e.insert("Route", None)?;
        let stop = e.insert("Stop", Some(group))?;
        catalog.add(e, stop, Waypoint::KEY)?;
        catalog.set(e, stop, Waypoint::KEY, "order", json!(5))?;
        let actor = e.insert("Scout", None)?;
        catalog.add(e, actor, Patrol::KEY)?;
        catalog.set(e, actor, Patrol::KEY, "route", group.reference())?;
        catalog.set(e, actor, Patrol::KEY, "mode", json!("loop"))?;
        Ok((actor, group))
    })?;
    let data = doc.node(actor)?.read::<Patrol>(Patrol::KEY)?.unwrap();
    assert_eq!(data.route, Some(group));
    assert_eq!(data.mode, TravelMode::Loop);
    doc.edit(|e| catalog.set(e, actor, Patrol::KEY, "route", Value::Null))?;
    assert_eq!(
        doc.node(actor)?.read::<Patrol>(Patrol::KEY)?.unwrap().route,
        None
    );
    Ok(())
}

#[test]
fn wall_links_remap_and_reject_dangling_or_incompatible_selections() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Courtyard")?;
    let (root, actor, layer, child) = doc.edit(|e| {
        let root = e.insert("Group", None)?;
        let actor = e.insert("Agent", Some(root))?;
        let layer = e.insert("Walls", Some(root))?;
        let child = e.insert("Carried", Some(actor))?;
        for id in [layer, child] {
            e.node(id)?.set(TileMap2D::KEY, TileMap2D::default())?;
        }
        e.node(actor)?.set(
            Patrol::KEY,
            Patrol {
                plane: rnkit_game_navigation::TravelPlane::Xy,
                ..Default::default()
            },
        )?;
        e.set_patrol_walls(actor, Some(layer))?;
        Ok((root, actor, layer, child))
    })?;
    let original = doc.bytes()?;
    for (key, value, reason) in [
        (Patrol::KEY, json!({"plane":"xz"}), "XY"),
        (
            TileNavigation::KEY,
            json!({"layer":root.reference()}),
            "tilemap",
        ),
        (
            TileNavigation::KEY,
            json!({"layer":child.reference()}),
            "hierarchy",
        ),
        (
            TileNavigation::KEY,
            json!({"layer":layer.reference(),"clearance":9}),
            "clearance",
        ),
        (
            TileNavigation::KEY,
            json!({"layer":layer.reference(),"margin":65}),
            "margin",
        ),
        (
            TileNavigation::KEY,
            json!({"layer":1}),
            "rnkit.tile_navigation",
        ),
    ] {
        let err = doc.edit(|e| e.node(actor)?.set(key, value)).unwrap_err();
        assert!(err.to_string().contains(reason), "{err}");
        assert_eq!(doc.bytes()?, original);
    }
    assert!(doc.edit(|e| e.delete(layer)).is_err());
    assert_eq!(doc.bytes()?, original);
    let prefab = Prefab::capture(&doc, root)?;
    let instance = doc.edit(|e| e.instantiate(&prefab, None))?;
    let other = instance.ids[&actor];
    let expected = instance.ids[&layer];
    let copy = SceneDocument::parse(&doc.bytes()?)?;
    assert_eq!(
        copy.node(other)?
            .read::<TileNavigation>(TileNavigation::KEY)?,
        Some(TileNavigation::new(expected))
    );
    doc.edit(|e| {
        e.set_patrol_walls(actor, None)?;
        e.delete(layer)
    })?;
    assert!(
        !doc.node(actor)?
            .components
            .contains_key(TileNavigation::KEY)
    );
    Ok(())
}

#[test]
fn floor_links_survive_prefabs_and_invalid_edits_are_atomic() -> SceneResult<()> {
    use glam::{Quat, Vec3};
    use rnkit_game_navigation::TravelPlane;
    let mut doc = SceneDocument::new("Hall")?;
    let (root, floor, actor) = doc.edit(|e| {
        let root = e.insert("Hall", None)?;
        let base = e.insert("Floor", Some(root))?;
        let actor = e.insert("Guard", Some(root))?;
        e.node(base)?.local.scale = Vec3::new(7., 0.1, 8.);
        e.node(root)?.local.rotation = Quat::from_rotation_y(0.45);
        e.node(base)?
            .set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
        e.node(actor)?.set(
            Patrol::KEY,
            Patrol {
                plane: TravelPlane::Xz,
                ..Default::default()
            },
        )?;
        e.set_patrol_floor(actor, Some(base))?;
        Ok((root, base, actor))
    })?;
    let original = doc.bytes()?;
    let body = Body::fixed(BodySpace::Spatial);
    for invalid in [
        Body::fixed(BodySpace::Planar),
        Body {
            sensor: true,
            ..body
        },
        Body::dynamic(BodySpace::Spatial),
    ] {
        let error = doc
            .edit(|e| e.node(floor)?.set(Body::KEY, invalid))
            .unwrap_err()
            .to_string();
        assert!(error.contains("Floor") && error.contains("3D"), "{error}");
        assert_eq!(doc.bytes()?, original);
    }
    // Balls, hills and tilted floors are sampled instead. Try and put it back.
    doc.edit(|e| {
        e.node(floor)?.local.rotation = Quat::from_rotation_x(0.1);
        e.node(floor)?.set(Body::KEY, body.with_ball(1.))
    })?;
    doc = SceneDocument::parse(&original)?;
    assert!(
        doc.edit(|e| e.node(actor)?.set(Patrol::KEY, Patrol::default()))
            .is_err()
    );
    assert!(
        doc.edit(|e| e.node(actor)?.set(
            FloorNavigation::KEY,
            json!({"floor":floor.reference(),"radius":-1})
        ))
        .is_err()
    );
    assert!(
        doc.edit(|e| e.node(actor)?.set(
            FloorNavigation::KEY,
            json!({"floor":floor.reference(),"height":0})
        ))
        .is_err()
    );
    assert!(
        doc.edit(|e| e
            .node(actor)?
            .set(FloorNavigation::KEY, json!({"floor":floor.0})))
            .is_err()
    );
    assert!(doc.edit(|e| e.delete(floor)).is_err());
    assert_eq!(doc.bytes()?, original);

    let prefab = Prefab::capture(&doc, root)?;
    let instance = doc.edit(|e| e.instantiate(&prefab, None))?;
    let copy = SceneDocument::parse(&doc.bytes()?)?;
    assert_eq!(
        copy.node(instance.ids[&actor])?
            .read::<FloorNavigation>(FloorNavigation::KEY)?,
        Some(FloorNavigation::new(instance.ids[&floor]))
    );
    doc.edit(|e| {
        e.set_patrol_floor(actor, None)?;
        e.delete(floor)
    })?;
    assert!(
        !doc.node(actor)?
            .components
            .contains_key(FloorNavigation::KEY)
    );
    Ok(())
}
