use super::*;
use glam::{Quat, Vec3, vec3};
use std::fs;

fn project() -> (SceneDocument, NodeId, NodeId) {
    let mut scene = SceneDocument::new("The pass").unwrap();
    let (r, c) =
        scene
            .edit(|e| {
                let r = e.insert("Guardian", None)?;
                let child = e.insert("Lamp", Some(r))?;
                e.node(r)?.local = LocalTransform::at(vec3(5., 2., -1.));
                e.node(child)?.local = LocalTransform::at(vec3(0., 2., 0.));
                e.node(r)?.set("custom.script",json!({
            "name":"Follow", "items":[{"anchor":child.reference()}], "opaque":{"future":57},
            "skin":asset_reference(&AssetId::new("helm.127").unwrap())
        }))?;
                e.node(child)?
                    .set("light", json!({"radius":4,"owner":r.reference()}))?;
                Ok((r, child))
            })
            .unwrap();
    (scene, r, c)
}
#[test]
fn ids_assets_and_unknown_props_round_trip() {
    let (scene, r, c) = project();
    let bytes = scene.bytes().unwrap();
    let read = SceneDocument::parse(&bytes).unwrap();
    assert_eq!(read, scene);
    assert_eq!(read.bytes().unwrap(), bytes);
    let hierarchy = read.hierarchy().unwrap();
    assert_eq!(hierarchy.order, [r, c]);
    assert_eq!(
        hierarchy.spatial[&c].world.transform_point3(Vec3::ZERO),
        vec3(5., 4., -1.)
    );
    assert!(hierarchy.assets.contains("helm.127"));
    assert_eq!(hierarchy.assets.len(), 1);
    assert_eq!(
        read.node(r).unwrap().components["custom.script"]["opaque"]["future"],
        57
    );
    assert_eq!(
        SceneDocument::parse(br#"{"version":90,"new_feature":1}"#).unwrap_err(),
        SceneError::Version(90)
    );
    assert!(SceneDocument::parse(br#"{"version":1,"name":"x","next_id":2,"nodes":{"1":{"name":"x","components":{"hero":{"a":1,"a":2}}}}}"#).is_err());
    assert!(
        SceneDocument::parse(
            br#"{"version":1,"name":"x","next_id":2,"nodes":{"01":{"name":"x"}}}"#
        )
        .is_err()
    );
}
#[test]
fn prefab_maps_all_forward_backward_and_nested_links() {
    let (mut doc, r, c) = project();
    let prefab = Prefab::capture(&doc, r).unwrap();
    let instance = doc.edit(|e| e.instantiate(&prefab, Some(r))).unwrap();
    let lamp = instance.ids[&c];
    let root = doc.node(instance.root).unwrap();
    assert_ne!(lamp, c);
    assert_eq!(doc.node(lamp).unwrap().parent(), Some(instance.root));
    assert_eq!(
        doc.node(lamp).unwrap().components["light"]["owner"],
        instance.root.reference()
    );
    assert_eq!(
        root.components["custom.script"]["items"][0]["anchor"],
        lamp.reference()
    );
    assert_eq!(
        root.components["custom.script"]["skin"],
        json!({"$asset":"helm.127"})
    );
    assert!(
        matches!(Prefab::capture(&doc,c),Err(SceneError::BrokenLink{owner,target}) if owner==c&&target==r)
    );
    let one = doc.edit(|e| e.duplicate(c)).unwrap();
    assert_eq!(
        doc.node(one.root).unwrap().components["light"]["owner"],
        r.reference()
    );
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("unit.prefab");
    prefab.save(&path).unwrap();
    assert_eq!(Prefab::load(&path).unwrap().scene(), prefab.scene());
}
#[test]
fn hierarchy_cycles_bad_quaternions_and_dangling_references_are_atomic() {
    let (mut doc, r, c) = project();
    let original = doc.clone();
    assert_eq!(
        doc.edit(|e| e.reparent(r, Some(c), Preserve::World)),
        Err(SceneError::Cycle(r))
    );
    let bad = doc.edit(|e| {
        e.node(c)?.local.rotation = Quat::from_xyzw(0., 0., 0., 0.);
        Ok(())
    });
    assert!(matches!(bad,Err(SceneError::Transform(id)) if id==c));
    assert!(matches!(doc.edit(|e|e.delete(c)),Err(SceneError::BrokenLink{target,..}) if target==c));
    assert!(matches!(
        doc.edit(|e| e.node(r)?.set("bad", json!({"$asset":"../../bad"}))),
        Err(SceneError::Component(..))
    ));
    assert_eq!(doc, original);
    let mut value = serde_json::to_value(&doc).unwrap();
    value["nodes"]["1"]["parent"] = json!(2);
    assert!(matches!(
        SceneDocument::parse(&serde_json::to_vec(&value).unwrap()),
        Err(SceneError::Cycle(_))
    ));
    value["nodes"]["1"]["parent"] = json!(100);
    assert!(matches!(
        SceneDocument::parse(&serde_json::to_vec(&value).unwrap()),
        Err(SceneError::Parent { .. })
    ));
    doc.edit(|e| {
        e.node(r)?.components.clear();
        e.delete(c)
    })
    .unwrap();
    assert_eq!(doc.nodes().len(), 1);
}
#[test]
fn reparent_world_pose_or_refuse_shear() {
    let (mut doc, r, c) = project();
    let p = doc
        .edit(|e| {
            let id = e.insert("Offset", None)?;
            e.node(id)?.local = LocalTransform {
                translation: vec3(-2., 4., 9.),
                rotation: Quat::from_rotation_y(0.7),
                scale: Vec3::splat(2.),
            };
            e.node(id)?.visible = false;
            Ok(id)
        })
        .unwrap();
    let previous = doc.hierarchy().unwrap().spatial[&c].world;
    doc.edit(|e| e.reparent(c, Some(p), Preserve::World))
        .unwrap();
    let info = doc.hierarchy().unwrap();
    assert!(!info.spatial[&c].visible);
    assert!(info.spatial[&c].world.abs_diff_eq(previous, 1e-4));
    doc.edit(|e| {
        e.node(p)?.local.scale.x = 3.;
        Ok(())
    })
    .unwrap();
    let old = doc.clone();
    assert_eq!(
        doc.edit(|e| e.reparent(c, Some(r), Preserve::World)),
        Err(SceneError::Shear(c))
    );
    assert_eq!(doc, old);
}
#[test]
fn drag_group_selection_redo_branch_and_play_are_isolated() {
    let (scene, r, c) = project();
    let mut history = SceneHistory::new(scene).unwrap();
    history.select(Some(c)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("level.scene");
    history.save(&path).unwrap();
    let original = fs::read(&path).unwrap();
    history
        .edit("Move guardian", |e| {
            for n in 0..500 {
                e.node(r)?.local.translation.x = n as f32;
            }
            e.select(Some(r));
            Ok(())
        })
        .unwrap();
    assert_eq!(history.undo_label(), Some("Move guardian"));
    history.undo().unwrap();
    assert_eq!(history.selected(), Some(c));
    assert!(!history.dirty());
    assert!(
        history
            .edit("Broken", |e| {
                e.select(Some(r));
                e.delete(c)
            })
            .is_err()
    );
    assert_eq!(history.selected(), Some(c));
    assert_eq!(history.redo_label(), Some("Move guardian"));
    history.redo().unwrap();
    assert_eq!(history.selected(), Some(r));
    history.save(&path).unwrap();
    assert_eq!(
        fs::read(rnkit_game_save::backup_path(&path)).unwrap(),
        original
    );
    let edit = history.scene().clone();
    history.start_play().edit(|e| e.delete(r)).unwrap();
    assert_eq!(history.start_play().nodes().len(), 0);
    assert_eq!(history.undo(), Err(SceneError::EditingDuringPlay));
    assert_eq!(history.save(&path), Err(SceneError::EditingDuringPlay));
    history.stop_play();
    assert_eq!(history.scene(), &edit);
    assert_eq!(history.selected(), Some(r));
    assert!(!history.dirty());
    let id = history.edit("A", |e| e.insert("fx", None)).unwrap();
    history.undo().unwrap();
    let new = history.edit("B", |e| e.insert("light", None)).unwrap();
    assert!(new.0 > id.0);
    assert_eq!(history.redo(), Err(SceneError::EmptyHistory));
    history.set_budget(HistoryBudget {
        commands: 1,
        bytes: 64 * 1024,
    });
    history.undo().unwrap();
    assert_eq!(history.undo(), Err(SceneError::EmptyHistory));
    history.set_budget(HistoryBudget {
        commands: 0,
        bytes: 0,
    });
    assert_eq!(history.history_bytes(), 0);
    assert!(history.redo_label().is_none());
}
#[test]
fn deep_files_and_exhausted_ids_are_rejected_before_commit() {
    let mut scene = SceneDocument::new("tree").unwrap();
    let r = scene.edit(|e| {
        let mut parent = None;
        for _ in 0..=MAX_DEPTH {
            parent = Some(e.insert("descendant", parent)?);
        }
        Ok(())
    });
    assert!(matches!(r, Err(SceneError::Limit(_))));
    assert_eq!(scene.nodes().len(), 0);
    let mut doc = SceneDocument::parse(
        br#"{"version":1,"name":"tree","next_id":18446744073709551615,"nodes":{}}"#,
    )
    .unwrap();
    assert_eq!(
        doc.edit(|e| e.insert("extra", None)),
        Err(SceneError::InvalidIds)
    );
}

#[test]
fn concurrent_editors_never_overwrite_a_newer_scene_or_its_backup() {
    let (scene, _, _) = project();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sample.scene");
    scene.save(&path).unwrap();
    let mut a = SceneHistory::open(&path).unwrap();
    let mut b = SceneHistory::open(&path).unwrap();
    a.edit("A", |e| e.insert("First writer", None)).unwrap();
    b.edit("B", |e| e.insert("Other editor", None)).unwrap();
    a.save(&path).unwrap();
    let backup = rnkit_game_save::backup_path(&path);
    assert_ne!(a.scene(), b.scene());
    assert!(b.save(&path).is_err());
    assert!(b.dirty());
    assert_eq!(&SceneDocument::load(&path).unwrap(), a.scene());
    assert_eq!(SceneDocument::load(&backup).unwrap(), scene);
    let copy = dir.path().join("copy.scene");
    b.save(&copy).unwrap();
    assert!(!b.dirty());
    assert!(a.save(&copy).is_err());
    assert_eq!(&SceneDocument::load(&copy).unwrap(), b.scene());
    fs::remove_file(&path).unwrap();
    assert!(a.save(&path).is_err());
    assert!(!path.exists());
}

#[test]
fn restoring_a_draft_is_undoable_and_does_not_reuse_old_ids() {
    let (scene, _, _) = project();
    let mut current = SceneHistory::new(scene.clone()).unwrap();
    let allocated = current.edit("Add", |e| e.insert("Another", None)).unwrap();
    current.restore(scene).unwrap();
    assert!(current.scene().node(allocated).is_err());
    current.undo().unwrap();
    assert!(current.scene().node(allocated).is_ok());
    current.redo().unwrap();
    assert!(
        current
            .edit("New", |e| e.insert("Another", None))
            .unwrap()
            .0
            > allocated.0
    );
}

fn rev<'a>(prefab: &'a Prefab, hash: &str) -> PrefabRevision<'a> {
    PrefabRevision {
        source: AssetId::new("guard").unwrap(),
        revision: AssetId::new(hash).unwrap(),
        prefab,
    }
}

#[test]
fn sync_matches_ids_and_maps_new_forward_and_backward_references() -> SceneResult<()> {
    let (mut source, r, c) = project();
    let origin = Prefab::capture(&source, r)?;
    let mut doc = SceneDocument::new("Town")?;
    doc.edit(|e| e.insert("Ground", None))?;
    let inst = doc.edit(|e| e.instantiate_linked(&rev(&origin, "a"), None))?;
    let root = inst.root;
    let child = inst.ids[&c];
    doc.edit(|e| {
        e.node(root)?.local.translation.x = 42.;
        e.node(root)?.components.get_mut("custom.script").unwrap()["opaque"]["future"] = json!(11);
        let hud = e.insert("HUD", None)?;
        e.node(hud)?
            .set("status", json!({"tracks":child.reference()}))?;
        Ok(())
    })?;
    let added = source.edit(|e| {
        let added = e.insert("Target", Some(c))?;
        e.node(r)?.local.translation.z = 7.;
        e.node(r)?.components.get_mut("custom.script").unwrap()["name"] = json!("Alert");
        e.node(c)?.set("beam", json!({"end":added.reference()}))?;
        e.node(added)?.set("beam", json!({"start":c.reference()}))?;
        Ok(added)
    })?;
    let next = Prefab::capture(&source, r)?;
    let mut history = SceneHistory::new(SceneDocument::parse(&doc.bytes()?)?)?;
    let delta = history.edit("Sync", |e| {
        e.sync_prefab(
            root,
            &rev(&origin, "a"),
            &rev(&next, "b"),
            ConflictPolicy::Reject,
        )
    })?;
    assert_eq!((delta.added, delta.updated, delta.removed), (1, 2, 0));
    let after = history.scene();
    let node = after.node(root)?;
    assert_eq!(node.local.translation, vec3(42., 2., 7.));
    assert_eq!(node.components["custom.script"]["opaque"]["future"], 11);
    assert_eq!(node.components["custom.script"]["name"], "Alert");
    let map = node
        .prefab_link()?
        .unwrap()
        .members()
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(map[&c], child);
    assert_eq!(
        after.node(child)?.components["beam"]["end"],
        map[&added].reference()
    );
    assert_eq!(
        after.node(map[&added])?.components["beam"]["start"],
        child.reference()
    );
    assert_eq!(after.node(map[&added])?.parent(), Some(child));
    assert_eq!(
        after.clone().into_runtime().node(root)?.prefab_link()?,
        None
    );
    history.undo()?;
    assert_eq!(
        history
            .scene()
            .node(root)?
            .prefab_link()?
            .unwrap()
            .revision()
            .as_str(),
        "a"
    );
    assert!(history.scene().node(map[&added]).is_err());
    history.redo()?;
    assert_eq!(
        history
            .scene()
            .node(root)?
            .prefab_link()?
            .unwrap()
            .revision()
            .as_str(),
        "b"
    );
    Ok(())
}

#[test]
fn conflict_rejects_transaction_and_duplicate_has_independent_bindings() -> SceneResult<()> {
    let (mut source, r, c) = project();
    let previous = Prefab::capture(&source, r)?;
    let mut doc = SceneDocument::new("Town")?;
    let inst = doc.edit(|e| e.instantiate_linked(&rev(&previous, "a"), None))?;
    doc.edit(|e| {
        e.node(inst.ids[&c])?.name = "Local".into();
        Ok(())
    })?;
    let other = doc.edit(|e| e.duplicate(inst.root))?;
    source.edit(|e| {
        e.node(c)?.name = "Source".into();
        Ok(())
    })?;
    let next = Prefab::capture(&source, r)?;
    let mut h = SceneHistory::new(doc.clone())?;
    let before = h.revision();
    let update = |e: &mut Edit, root, policy| {
        e.sync_prefab(root, &rev(&previous, "a"), &rev(&next, "b"), policy)
    };
    let err = h
        .edit("sync", |e| update(e, inst.root, ConflictPolicy::Reject))
        .unwrap_err();
    assert!(
        matches!(err,SceneError::PrefabConflict{node,ref field} if node==inst.ids[&c]&&field=="name")
    );
    assert_eq!(h.revision(), before);
    assert_eq!(h.scene(), &doc);
    h.edit("allow local", |e| {
        update(e, inst.root, ConflictPolicy::KeepLocal)
    })?;
    h.edit("take source", |e| {
        update(e, other.root, ConflictPolicy::TakeSource)
    })?;
    assert_eq!(h.scene().node(inst.ids[&c])?.name, "Local");
    assert_eq!(h.scene().node(other.ids[&inst.ids[&c]])?.name, "Source");
    assert!(
        h.edit("wrong base", |e| update(
            e,
            other.root,
            ConflictPolicy::Reject
        ))
        .is_err()
    );
    h.edit("detach", |e| e.unlink_prefab(inst.root))?;
    assert!(h.scene().node(inst.root)?.prefab_link()?.is_none());
    assert!(h.scene().node(other.root)?.prefab_link()?.is_some());
    Ok(())
}

#[test]
fn removal_cannot_destroy_a_local_child_or_leave_an_incoming_reference() -> SceneResult<()> {
    let mut source = SceneDocument::new("Source")?;
    let root = source.edit(|e| e.insert("Box", None))?;
    let member = source.edit(|e| e.insert("Top", Some(root)))?;
    let base = Prefab::capture(&source, root)?;
    source.edit(|e| e.delete(member))?;
    let next = Prefab::capture(&source, root)?;
    let mut scene = SceneDocument::new("Instances")?;
    let inst = scene.edit(|e| e.instantiate_linked(&rev(&base, "a"), None))?;
    let target = inst.ids[&member];
    assert!(scene.edit(|e| e.delete(target)).is_err());
    let owner = scene.edit(|e| e.insert("User", Some(target)))?;
    let update = |e: &mut Edit| {
        e.sync_prefab(
            inst.root,
            &rev(&base, "a"),
            &rev(&next, "b"),
            ConflictPolicy::Reject,
        )
    };
    assert!(matches!(scene.edit(update), Err(SceneError::Parent { .. })));
    scene.edit(|e| {
        e.reparent(owner, None, Preserve::Local)?;
        e.node(owner)?
            .set("link", json!({"body":target.reference()}))
    })?;
    assert!(matches!(
        scene.edit(update),
        Err(SceneError::BrokenLink { .. })
    ));
    let (_, changes) = scene.edit(|e| {
        let old = e.node(owner)?.components.remove("link");
        Ok((old, update(e)?))
    })?;
    assert_eq!(changes.removed, 1);
    assert!(scene.node(target).is_err());
    assert!(scene.node(owner).is_ok());
    Ok(())
}

#[test]
fn widgets_saved_before_scrolling_existed_still_open_and_can_turn_it_on() {
    use crate::{ComponentCatalog, WidgetData, json};
    let mut doc = SceneDocument::new("HUD").unwrap();
    let mut saved = serde_json::to_value(WidgetData::panel()).unwrap();
    saved.as_object_mut().unwrap().remove("scroll");
    let id = doc
        .edit(|e| {
            let id = e.insert("Panel", None)?;
            e.node(id)?.components.insert(WidgetData::KEY.into(), saved);
            Ok(id)
        })
        .unwrap();
    let catalog = ComponentCatalog::default().with_builtins().unwrap();
    catalog.validate(&doc).unwrap();
    doc.edit(|e| catalog.set(e, id, WidgetData::KEY, "scroll", json!(true)))
        .unwrap();
    let widget = doc.node(id).unwrap().read::<WidgetData>(WidgetData::KEY);
    assert!(widget.unwrap().unwrap().scroll);
}
