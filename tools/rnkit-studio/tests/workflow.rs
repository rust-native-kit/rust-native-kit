use rnkit_game::{bevy::math::Quat, prelude::*, scene::*};
use rnkit_studio::{Editor, Playback, Project, ScreenPreset, ScreenPreview, Tool, ViewMode};
use std::fs;

#[cfg(feature = "desktop")]
#[path = "support/add_audio.rs"]
mod add_audio;
#[path = "support/bodies.rs"]
mod bodies;
#[path = "support/characters.rs"]
mod characters;
#[path = "support/components.rs"]
mod components;
#[path = "support/floors.rs"]
mod floors;
#[path = "support/hud.rs"]
mod hud;
#[path = "support/joints.rs"]
mod joints;
#[cfg(feature = "desktop")]
#[path = "support/models.rs"]
mod models;
#[path = "support/patrol.rs"]
mod patrol;
#[path = "support/silence.rs"]
mod silence;
#[cfg(feature = "desktop")]
#[path = "support/sprites.rs"]
mod sprites;
#[cfg(feature = "desktop")]
#[path = "support/terrain.rs"]
mod terrain;
#[path = "support/tiles.rs"]
mod tiles;

fn editor(dir: &tempfile::TempDir) -> Editor {
    Editor::open(
        Project::open(dir.path()).unwrap(),
        ViewMode::Planar,
        TickRate::HZ_120,
    )
    .unwrap()
}
fn touch(phase: Contact, position: Vec2) -> PointerEvent {
    PointerEvent {
        id: 42,
        phase,
        position,
    }
}

#[test]
fn reference_screen_fits_the_selection_without_touching_the_document() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let id = e.add(Some(Shape::Box), false).unwrap();
    e.save().unwrap();
    let original = fs::read(&e.project.file).unwrap();
    let revision = e.history().revision();
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        e.rig.mode = mode;
        for preset in ScreenPreset::ALL {
            for rotated in [false, true]
                .into_iter()
                .filter(|r| !r || preset.can_rotate())
            {
                for guides in [true, false] {
                    let screen = ScreenPreview {
                        preset,
                        rotated,
                        guides,
                    };
                    assert_eq!(ScreenPreview::from_preference(screen.preference()), screen);
                    e.rig.screen = screen;
                    e.focus();
                    let center = e.rig.size * 0.5;
                    let lens = e.rig.lens().unwrap();
                    assert_eq!(lens.pick(e.player().nodes(), center), Some(id));
                    for x in [-0.5, 0.5] {
                        for y in [-0.5, 0.5] {
                            for z in [-0.5, 0.5] {
                                let pos = lens.project(vec3(x, y, z)).unwrap();
                                assert!(e.rig.contains(pos), "{screen:?} {mode:?} {pos:?}");
                            }
                        }
                    }
                    let cursor = center + vec2(20., 12.);
                    let anchor = lens.on_plane(cursor, e.rig.center, e.rig.front()).unwrap();
                    e.rig.zoom(1.1, cursor);
                    assert!(
                        e.rig
                            .lens()
                            .unwrap()
                            .project(anchor)
                            .unwrap()
                            .distance(cursor)
                            < 0.01
                    );
                }
            }
        }
    }
    assert_eq!(ScreenPreview::from_preference(u16::MAX), Default::default());
    assert_eq!(ScreenPreview::from_preference(0), Default::default());
    assert_eq!(e.selected(), Some(id));
    assert_eq!(e.history().revision(), revision);
    assert!(!e.history().dirty());
    assert_eq!(fs::read(&e.project.file).unwrap(), original);
}

#[test]
fn letterbox_rejects_new_contacts_but_a_drag_can_finish_outside() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let id = e.add(Some(Shape::Rectangle), false).unwrap();
    e.rig.screen.preset = ScreenPreset::Phone;
    let center = e.rig.size * 0.5;
    let side = vec2(50., center.y);
    let revision = e.history().revision();
    let scale = e.rig.scale;
    assert!(!e.rig.contains(side));
    e.rig.zoom(2., side);
    assert_eq!(e.rig.scale, scale);
    e.pointer(touch(Contact::Down, side)).unwrap();
    e.pointer(touch(Contact::Up, center)).unwrap();
    assert_eq!(e.selected(), Some(id));
    assert_eq!(e.rig.center, Vec3::ZERO);
    assert_eq!(e.history().revision(), revision);
    for snap in [false, true] {
        e.snap = snap;
        let before = e.history().revision();
        e.pointer(touch(Contact::Down, center)).unwrap();
        e.pointer(touch(Contact::Move, side)).unwrap();
        assert_eq!(e.history().revision(), before);
        e.pointer(touch(Contact::Up, side)).unwrap();
        assert_ne!(e.history().revision(), before);
        let at = e.player().node(id).unwrap().world.w_axis.truncate();
        let target = (side.x - center.x) / (scale * e.rig.frame().unwrap().scale());
        let expected = if snap {
            (target * 4.).round() * 0.25
        } else {
            target
        };
        assert!(at.distance(vec3(expected, 0., 0.)) < 0.001);
        if !snap {
            assert!(e.rig.lens().unwrap().project(at).unwrap().distance(side) < 0.002);
        }
        e.undo().unwrap();
        assert_eq!(e.history().revision(), before);
        assert_eq!(
            e.player().node(id).unwrap().world.w_axis.truncate(),
            Vec3::ZERO
        );
    }
}

#[test]
fn drag_is_a_single_undo_step_and_cancel_restores_the_start() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
    let id = e.add(Some(Shape::Rectangle), false).unwrap();
    let center = e.rig.size / 2.;
    let revision = e.history().revision();
    for phase in [Contact::Cancel, Contact::Up] {
        e.pointer(touch(Contact::Down, center)).unwrap();
        for i in 1..=150 {
            let p = center + vec2(72., -36.) * (i as f32 / 150.);
            e.pointer(touch(Contact::Move, p)).unwrap();
        }
        assert_eq!(e.history().revision(), revision);
        assert_eq!(
            e.player().node(id).unwrap().world.w_axis.truncate(),
            vec3(1., 0.5, 0.)
        );
        e.pointer(touch(phase, center + vec2(72., -36.))).unwrap();
        if phase == Contact::Cancel {
            assert_eq!(
                e.player().node(id).unwrap().world.w_axis.truncate(),
                Vec3::ZERO
            );
            assert_eq!(e.history().revision(), revision);
        }
    }
    assert_eq!(e.history().revision(), revision + 1);
    e.undo().unwrap();
    assert_eq!(e.inspect().unwrap().unwrap().position, Vec3::ZERO);
    e.redo().unwrap();
    assert_eq!(e.inspect().unwrap().unwrap().position, vec3(1., 0.5, 0.));
    e.flush_recovery().unwrap();
    assert_eq!(
        SceneDocument::load(&e.project.recovery).unwrap(),
        *e.history().scene()
    );
    assert!(!e.project.file.exists());
}

#[test]
fn delayed_inspector_and_invalid_values_cannot_modify_a_different_node() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let parent = e.add(Some(Shape::Box), false).unwrap();
    let old = e.inspect().unwrap().unwrap();
    let child = e.add(Some(Shape::Sphere), true).unwrap();
    assert!(e.apply(old.clone()).is_err());
    let properties = e.inspect().unwrap().unwrap();
    assert_eq!(properties.parent, Some(parent));
    e.select(Some(parent)).unwrap();
    assert!(e.apply(old).is_err());
    assert!(e.reparent(Some(child)).is_err());
    e.select(Some(child)).unwrap();
    let before = e.history().scene().bytes().unwrap();
    let mut bad = properties;
    bad.scale = Vec3::ZERO;
    assert!(e.apply(bad).is_err());
    assert_eq!(before, e.history().scene().bytes().unwrap());
    let p = e.player().node(child).unwrap().world;
    e.reparent(None).unwrap();
    assert_eq!(p, e.player().node(child).unwrap().world);
}

#[test]
fn parent_picker_keeps_world_pose_and_rejects_shear_without_losing_redo() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let parent = e.add(None, false).unwrap();
    let transform = LocalTransform {
        translation: Vec3::new(100., -2., 3.),
        rotation: Quat::from_rotation_z(0.47),
        scale: Vec3::splat(2.),
    };
    e.transform(parent, transform).unwrap();
    let child = e.add(Some(Shape::Box), false).unwrap();
    let pose = LocalTransform {
        translation: Vec3::new(-8., 4., 5.),
        rotation: Quat::from_rotation_y(0.3),
        scale: Vec3::new(0.75, 1.25, 2.),
    };
    e.transform(child, pose).unwrap();
    let original = e.history().scene().bytes().unwrap();
    e.reparent(Some(parent)).unwrap();
    let local = e.history().scene().node(child).unwrap().local;
    assert_ne!(local.translation, pose.translation);
    assert!(
        e.player()
            .node(child)
            .unwrap()
            .world
            .abs_diff_eq(pose.matrix(), 0.00005)
    );
    e.undo().unwrap();
    assert_eq!(e.history().scene().bytes().unwrap(), original);
    e.redo().unwrap();
    assert!(
        e.player()
            .node(child)
            .unwrap()
            .world
            .abs_diff_eq(pose.matrix(), 0.00005)
    );
    let mut properties = e.inspect().unwrap().unwrap();
    properties.parent = None;
    e.apply(properties).unwrap();
    assert_eq!(e.player().node(child).unwrap().world, local.matrix());

    e.transform(child, pose).unwrap();
    e.transform(
        parent,
        LocalTransform {
            scale: Vec3::new(3., 1., 1.),
            ..transform
        },
    )
    .unwrap();
    e.transform(child, LocalTransform::default()).unwrap();
    e.undo().unwrap();
    let before = e.history().scene().bytes().unwrap();
    let err = e.reparent(Some(parent)).unwrap_err();
    assert!(
        matches!(err.downcast_ref::<SceneError>(), Some(SceneError::Shear(id)) if *id == child)
    );
    assert_eq!(e.history().scene().bytes().unwrap(), before);
    e.redo().unwrap();
    assert_eq!(
        e.history().scene().node(child).unwrap().local,
        LocalTransform::default()
    );
}

#[test]
fn isolated_play_pause_step_and_stop_do_not_change_the_selection_or_file() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let id = e.add(Some(Shape::Cylinder), false).unwrap();
    let mut p = e.inspect().unwrap().unwrap();
    p.velocity = Some(Velocity {
        linear: Vec3::X * 120.,
        ..Default::default()
    });
    e.apply(p).unwrap();
    e.save().unwrap();
    let original = fs::read(&e.project.file).unwrap();
    for _ in 0..100 {
        e.play().unwrap();
        e.advance(Input::default());
        e.pause().unwrap();
        e.advance(Input::default());
        assert_eq!(e.player().ticks(), 1);
        assert!(e.delete().is_err() && e.undo().is_err() && e.save().is_err());
        e.step(Input::default()).unwrap();
        assert_eq!(e.playback(), Playback::Paused);
        assert_eq!(e.player().ticks(), 2);
        assert_eq!(e.player().node(id).unwrap().world.w_axis.x, 2.);
        e.stop();
        assert_eq!(e.player().node(id).unwrap().world.w_axis.x, 0.);
        assert_eq!(e.selected(), Some(id));
        assert!(!e.history().dirty());
    }
    assert_eq!(original, fs::read(&e.project.file).unwrap());
}

#[test]
fn prefab_copy_recovery_and_external_conflicts_are_independent() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    let id = e.add(None, false).unwrap();
    e.add(Some(Shape::Disc), true).unwrap();
    e.select(Some(id)).unwrap();
    let path = e.export_prefab().unwrap();
    assert_eq!(e.project.prefabs().unwrap(), std::slice::from_ref(&path));
    e.save().unwrap();
    let copy = e.add_prefab(&path, None).unwrap();
    assert_ne!(copy, id);
    let project = e.project.clone();
    drop(e);
    let mut e = editor(&root);
    assert_eq!(e.history().scene().nodes().len(), 2);
    e.recover(&project.recovery).unwrap();
    assert_eq!(e.history().scene().nodes().len(), 4);
    let other = SceneDocument::new("External change").unwrap();
    other.save(&project.file).unwrap();
    assert!(e.save().is_err());
    assert_eq!(SceneDocument::load(&project.file).unwrap(), other);
    e.save_copy(&root.path().join("draft.scene")).unwrap();
}

#[test]
fn narrow_screen_keeps_axis_tips_visible_and_draggable() {
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let root = tempfile::tempdir().unwrap();
        let mut e = editor(&root);
        e.rig.mode = mode;
        e.snap = false;
        e.add(Some(Shape::Box), false).unwrap();
        e.rig.screen = ScreenPreview {
            preset: ScreenPreset::Phone,
            rotated: true,
            guides: true,
        };
        let bounds = e.rig.frame().unwrap().bounds();
        let anchor = vec2(bounds.center().x, bounds.min.y + 66.);
        e.rig.center = -e
            .rig
            .lens()
            .unwrap()
            .on_plane(anchor, Vec3::ZERO, e.rig.front())
            .unwrap();
        for tool in [Tool::Move, Tool::Scale, Tool::Transform] {
            e.tool = tool;
            let (_, a, b) = e.gizmo().find(|(axis, _, _)| *axis == Vec3::Y).unwrap();
            assert!(a.distance(anchor) < 0.01);
            assert!((b.y - bounds.min.y - 8.).abs() < 0.01);
            assert!((b - a).length() < 83.);
            assert!(e.rig.contains(b + (b - a).normalize() * 4.));
            e.pointer(touch(Contact::Down, b)).unwrap();
            e.pointer(touch(Contact::Up, b + (b - a) * 0.5)).unwrap();
            let edit = e.inspect().unwrap().unwrap();
            if tool == Tool::Scale {
                assert!(edit.scale.y > 1. && edit.scale.x == 1. && edit.scale.z == 1.);
            } else {
                assert!(edit.position.y > 0. && edit.position.x == 0. && edit.position.z == 0.);
            }
            e.undo().unwrap();
        }
    }
}

#[test]
fn three_dimensional_gizmo_is_axis_constrained_and_zoom_preserves_target() {
    let root = tempfile::tempdir().unwrap();
    let mut e = editor(&root);
    e.rig.mode = ViewMode::Spatial;
    e.tool = Tool::Move;
    e.add(Some(Shape::Box), false).unwrap();
    let (_, a, b) = e.gizmo().find(|(v, _, _)| *v == Vec3::X).unwrap();
    e.pointer(touch(Contact::Down, b)).unwrap();
    e.pointer(touch(Contact::Up, b + (b - a) * 2.)).unwrap();
    let p = e.inspect().unwrap().unwrap().position;
    assert!(p.x > 0. && p.y == 0. && p.z == 0.);
    let cursor = vec2(385., 154.);
    let l = e.rig.lens().unwrap();
    let point = l.on_plane(cursor, e.rig.center, e.rig.front()).unwrap();
    e.rig.zoom(1.4, cursor);
    assert!(
        e.rig
            .lens()
            .unwrap()
            .project(point)
            .unwrap()
            .distance(cursor)
            < 0.001
    );
}
#[test]
fn invalid_project_paths_and_files_are_preserved() {
    let root = tempfile::tempdir().unwrap();
    let manifest = root.path().join("game.json");
    fs::write(&manifest, r#"{"assets":"../outside.json"}"#).unwrap();
    assert!(Project::open(root.path()).is_err());
    let bad = root.path().join("broken.scene");
    fs::write(&manifest, "{}").unwrap();
    fs::write(&bad, "{").unwrap();
    assert!(Project::open(&bad).unwrap().history().is_err());
    assert_eq!(fs::read(&bad).unwrap(), b"{");
}

#[test]
fn keyboard_transform_is_a_preview_followed_by_one_commit() {
    use rnkit_studio::{Axis, TransformInput as T};
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let id = e.add(Some(Shape::Box), false).unwrap();
    let pos = |e: &Editor| e.player().node(id).unwrap().world.w_axis.truncate();
    let before = e.history().revision();
    e.begin_transform(Tool::Move, vec2(430., 300.)).unwrap();
    for input in [
        T::Axis(Axis::X, false),
        T::Character('-'),
        T::Character('2'),
        T::Character('.'),
        T::Character('5'),
    ] {
        e.transform_input(input).unwrap();
    }
    assert_eq!(pos(&e), vec3(-2.5, 0., 0.));
    assert_eq!(e.history().revision(), before);
    assert_eq!(e.inspect().unwrap().unwrap().position, Vec3::ZERO);
    e.transform_input(T::Confirm).unwrap();
    assert_eq!(e.inspect().unwrap().unwrap().position, pos(&e));
    assert_eq!(e.history().revision(), before + 1);
    e.undo().unwrap();
    assert_eq!(pos(&e), Vec3::ZERO);
    e.redo().unwrap();
    e.begin_transform(Tool::Move, vec2(300., 300.)).unwrap();
    e.transform_input(T::Cursor(vec2(544., 98.))).unwrap();
    assert_ne!(pos(&e), vec3(-2.5, 0., 0.));
    e.transform_input(T::Cancel).unwrap();
    assert_eq!(pos(&e), vec3(-2.5, 0., 0.));
    assert!(e.transform_status().is_none());
}
#[test]
fn numeric_rotation_plane_constraint_and_invalid_scale_are_reversible() {
    use rnkit_studio::{Axis, TransformInput as T};
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.add(Some(Shape::Rectangle), false).unwrap();
    e.begin_transform(Tool::Rotate, vec2(410., 300.)).unwrap();
    for input in [
        T::Axis(Axis::Z, false),
        T::Character('9'),
        T::Character('0'),
        T::Confirm,
    ] {
        e.transform_input(input).unwrap();
    }
    assert!((e.inspect().unwrap().unwrap().degrees.z - 90.).abs() < 0.01);
    e.begin_transform(Tool::Scale, vec2(410., 300.)).unwrap();
    for input in [T::Axis(Axis::Y, true), T::Character('0')] {
        e.transform_input(input).unwrap();
    }
    assert!(e.transform_input(T::Confirm).is_err());
    assert!(e.transform_status().is_some());
    assert_eq!(e.inspect().unwrap().unwrap().scale, Vec3::ONE);
    for input in [T::Backspace, T::Character('2'), T::Confirm] {
        e.transform_input(input).unwrap();
    }
    assert_eq!(e.inspect().unwrap().unwrap().scale, vec3(2., 1., 2.));
    e.begin_transform(Tool::Move, vec2(410., 300.)).unwrap();
    for input in [
        T::Axis(Axis::X, false),
        T::Axis(Axis::X, false),
        T::Character('3'),
        T::Confirm,
    ] {
        e.transform_input(input).unwrap();
    }
    assert!(
        e.inspect()
            .unwrap()
            .unwrap()
            .position
            .distance(Vec3::Y * 3.)
            < 0.001
    );
}
#[test]
fn rotation_ring_and_plane_handles_match_their_pointer_targets() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.add(Some(Shape::Box), false).unwrap();
    e.tool = Tool::Rotate;
    let ring = e.rings().next().unwrap();
    assert_eq!(ring.axis, Vec3::Z);
    let p = ring.position(0.).0;
    let q = ring.position(std::f32::consts::FRAC_PI_2).0;
    assert!(ring.distance(p) < 0.01);
    e.pointer(touch(Contact::Down, p)).unwrap();
    e.pointer(touch(Contact::Up, q)).unwrap();
    assert!((e.inspect().unwrap().unwrap().degrees.z - 90.).abs() < 0.01);
    e.tool = Tool::Move;
    e.rig.mode = ViewMode::Spatial;
    let h = e.planes().find(|h| h.normal == Vec3::Z).unwrap();
    let point = (h.corners[0] + h.corners[2]) * 0.5;
    assert!(h.contains(point));
    e.pointer(touch(Contact::Down, point)).unwrap();
    e.pointer(touch(Contact::Up, point + vec2(40., 80.)))
        .unwrap();
    let v = e.inspect().unwrap().unwrap().position;
    assert_eq!(v.z, 0.);
    assert!(v.length() > 0.25);
    let (_, marker, _) = e
        .rig
        .orientation()
        .into_iter()
        .find(|m| m.0 == Vec3::Y)
        .unwrap();
    let revision = e.history().revision();
    e.pointer(touch(Contact::Down, marker)).unwrap();
    assert!(e.rig.direction().y > 0.999);
    assert!(e.rig.lens().is_some());
    assert_eq!(revision, e.history().revision());
}
#[test]
fn seeking_rebuilds_the_preview_without_touching_editing_poses() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let id = e.add(Some(Shape::Rectangle), false).unwrap();
    let mut p = e.inspect().unwrap().unwrap();
    p.velocity = Some(Velocity {
        linear: Vec3::X,
        angular: Vec3::ZERO,
    });
    e.apply(p).unwrap();
    let revision = e.history().revision();
    let x = |e: &Editor| e.player().node(id).unwrap().world.w_axis.x;
    e.seek_preview(120).unwrap();
    assert_eq!(e.playback(), Playback::Paused);
    assert!((x(&e) - 1.).abs() < 0.001);
    e.seek_preview(30).unwrap();
    assert!((x(&e) - 0.25).abs() < 0.001);
    assert!(e.seek_preview(601).is_err());
    assert_eq!(e.player().ticks(), 30);
    e.stop();
    assert_eq!(x(&e), 0.);
    assert_eq!(e.history().revision(), revision);
}

#[test]
fn rect_tool_keeps_opposite_corner_fixed_during_rotated_resize() {
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        let dir = tempfile::tempdir().unwrap();
        let mut e = editor(&dir);
        let id = e.add(Some(Shape::Rectangle), false).unwrap();
        let mut form = e.inspect().unwrap().unwrap();
        form.degrees.z = 22.;
        form.scale = vec3(2., 1., 1.);
        e.apply(form).unwrap();
        e.rig.mode = mode;
        e.tool = Tool::Rect;
        e.snap = false;
        let before = e.rect_handles().unwrap();
        let end = before[2].point + vec2(41., -19.);
        e.pointer(touch(Contact::Down, before[2].point)).unwrap();
        e.pointer(touch(Contact::Move, end)).unwrap();
        let handles = e.rect_handles().unwrap();
        assert!(handles[6].point.distance(before[6].point) < 0.002);
        assert!(handles[2].point.distance(end) < 0.002);
        e.pointer(touch(Contact::Up, end)).unwrap();
        assert_eq!(e.selected(), Some(id));
        assert!(e.inspect().unwrap().unwrap().scale.x > 2.1);
        e.undo().unwrap();
        assert_eq!(e.inspect().unwrap().unwrap().scale, vec3(2., 1., 1.));
    }
}
#[test]
fn combined_tool_uses_click_target_for_scale_move_and_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    e.add(Some(Shape::Box), false).unwrap();
    e.tool = Tool::Transform;
    let (_, a, b) = e.gizmo().next().unwrap();
    let scale = a.lerp(b, 0.56);
    for (from, to) in [(scale, scale + vec2(40., 0.)), (b, b + vec2(72., 0.))] {
        e.pointer(touch(Contact::Down, from)).unwrap();
        e.pointer(touch(Contact::Up, to)).unwrap();
    }
    let r = e.rings().next().unwrap();
    e.pointer(touch(Contact::Down, r.position(0.7).0)).unwrap();
    e.pointer(touch(
        Contact::Up,
        r.position(0.7 + std::f32::consts::FRAC_PI_2).0,
    ))
    .unwrap();
    let form = e.inspect().unwrap().unwrap();
    assert!((form.scale.x - 1.5).abs() < 0.01);
    assert!(form.position.distance(Vec3::X) < 0.001);
    assert!((form.degrees.z - 90.).abs() < 0.001);
}

#[test]
fn frame_group_fits_only_visible_descendants_in_wide_and_tall_windows() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let parent = e.add(None, false).unwrap();
    let a = e.add(Some(Shape::Box), true).unwrap();
    e.select(Some(parent)).unwrap();
    let b = e.add(Some(Shape::Box), true).unwrap();
    let hidden = e.add(Some(Shape::Sphere), false).unwrap();
    let other = e.add(Some(Shape::Box), false).unwrap();
    e.edit("Set up an off-axis nested selection", |t| {
        let root = &mut t.node(parent)?.local;
        root.scale = vec3(2., 0.6, 1.);
        root.rotation = Quat::from_rotation_z(0.22);
        root.translation = vec3(42., -10., 0.);
        let first = &mut t.node(a)?.local;
        first.rotation = Quat::from_rotation_y(0.5);
        first.translation = vec3(-1.5, 2., 2.);
        let second = &mut t.node(b)?.local;
        second.translation = vec3(1.5, 0.5, -2.);
        second.rotation = Quat::from_rotation_z(1.2);
        let far = t.node(hidden)?;
        far.visible = false;
        far.local.translation = Vec3::splat(900.);
        t.node(other)?.local.translation = Vec3::splat(-45.);
        Ok(())
    })
    .unwrap();
    e.select(Some(parent)).unwrap();
    let revision = e.history().revision();
    for mode in [ViewMode::Planar, ViewMode::Spatial] {
        e.rig.mode = mode;
        for size in [vec2(320., 900.), vec2(1600., 500.)] {
            e.rig.size = size;
            e.focus();
            let lens = e.rig.lens().unwrap();
            let mut span = 0f32;
            for id in [a, b] {
                let world = e.player().node(id).unwrap().world;
                for i in 0..8 {
                    let corner = |bit| if i & bit == 0 { -0.5 } else { 0.5 };
                    let p = vec3(
                        corner(1),
                        corner(2),
                        if mode == ViewMode::Planar {
                            0.
                        } else {
                            corner(4)
                        },
                    );
                    let q = lens.project(world.transform_point3(p)).unwrap();
                    span = span.max(((q / size) * 2. - Vec2::ONE).abs().max_element());
                }
            }
            assert!((span - 0.68).abs() < 0.002, "{mode:?} {size:?} span={span}");
            let old_distance = e.rig.distance;
            let old_scale = e.rig.scale;
            e.frame_all();
            assert!(e.rig.distance > old_distance || e.rig.scale < old_scale);
            assert_eq!(e.selected(), Some(parent));
            assert_eq!(revision, e.history().revision());
        }
    }
}

#[test]
fn renaming_an_object_does_not_change_its_exact_rotation_or_add_empty_history() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let id = e.add(Some(Shape::Cylinder), false).unwrap();
    let q = (Quat::from_rotation_z(1.1104) * Quat::from_rotation_y(1.5706)).normalize();
    e.edit("Rotate", |t| {
        t.node(id)?.local.rotation = q;
        Ok(())
    })
    .unwrap();
    let mut form = e.inspect().unwrap().unwrap();
    let before = form.revision;
    e.apply(form.clone()).unwrap();
    assert_eq!(e.history().revision(), before);
    form.name = "회전 손잡이".to_owned();
    e.apply(form).unwrap();
    assert_eq!(e.history().scene().node(id).unwrap().local.rotation, q);
}

#[test]
fn clear_local_transform_keeps_parent_and_other_channels_in_one_undo() {
    use rnkit_studio::TransformProperty::*;
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let parent = e.add(None, false).unwrap();
    let child = e.add(Some(Shape::Box), true).unwrap();
    let original = LocalTransform {
        translation: vec3(12., -1., 3.),
        rotation: Quat::from_rotation_y(0.71),
        scale: vec3(2., 3., 4.),
    };
    e.transform(child, original).unwrap();
    for property in [Location, Rotation, Scale] {
        e.clear_transform(property).unwrap();
        let node = e.history().scene().node(child).unwrap();
        assert_eq!(node.parent(), Some(parent));
        let mut expected = original;
        match property {
            Location => expected.translation = Vec3::ZERO,
            Rotation => expected.rotation = Quat::IDENTITY,
            Scale => expected.scale = Vec3::ONE,
        }
        assert_eq!(node.local, expected);
        let revision = e.history().revision();
        e.clear_transform(property).unwrap();
        assert_eq!(e.history().revision(), revision);
        e.undo().unwrap();
        assert_eq!(e.history().scene().node(child).unwrap().local, original);
    }
    e.play().unwrap();
    assert!(e.clear_transform(Rotation).is_err());
}

#[test]
fn audio_inspector_transfers_listener_as_one_edit_and_preserves_history() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    fs::write(
        root.join("assets.json"),
        r#"{"version":1,"assets":[
        {"id":"door","kind":"audio","source":"door.wav"},
        {"id":"tile","kind":"data","source":"tile.dat"}
    ]}"#,
    )
    .unwrap();
    fs::write(root.join("door.wav"), []).unwrap();
    fs::write(root.join("tile.dat"), []).unwrap();
    let mut e = editor(&folder);
    let a = e.add(Some(Shape::Disc), false).unwrap();
    let mut first = e.inspect().unwrap().unwrap();
    first.listener = true;
    e.apply(first).unwrap();
    let b = e.add(Some(Shape::Box), false).unwrap();
    let mut prop = e.inspect().unwrap().unwrap();
    let mut source = SoundSource::new(AssetId::new("door").unwrap());
    source.settings.spatial = true;
    source.settings.looping = true;
    source.settings.gain = 0.4;
    source.settings.bus = SoundBus::Ambience;
    prop.sound = Some(source.clone());
    prop.listener = true;
    let rev = e.history().revision();
    for id in ["missing", "tile"] {
        let mut invalid = prop.clone();
        invalid.sound = Some(SoundSource::new(AssetId::new(id).unwrap()));
        assert!(e.apply(invalid).is_err());
        assert_eq!(e.history().revision(), rev);
    }
    let mut invalid = prop.clone();
    invalid.sound.as_mut().unwrap().settings.gain = f32::NAN;
    assert!(e.apply(invalid).is_err());
    assert_eq!(e.player().sound_listener(), Some(a));
    e.apply(prop.clone()).unwrap();
    assert_eq!(e.player().sound_listener(), Some(b));
    assert_eq!(e.player().sound_sources().count(), 1);
    assert!(e.apply(prop).is_err());
    e.undo().unwrap();
    assert_eq!(e.player().sound_listener(), Some(a));
    assert_eq!(e.player().sound_sources().count(), 0);
    e.redo().unwrap();
    e.play().unwrap();
    assert_eq!(e.player().sound_listener(), Some(b));
    assert_eq!(e.player().sound_sources().next(), Some((b, &source)));
    e.stop();
    e.save().unwrap();
    drop(e);
    let mut reopened = editor(&folder);
    reopened.select(Some(b)).unwrap();
    let mut p = reopened.inspect().unwrap().unwrap();
    assert_eq!(p.sound, Some(source));
    assert!(p.listener);
    p.sound = None;
    p.listener = false;
    reopened.apply(p).unwrap();
    assert_eq!(reopened.player().sound_listener(), None);
    assert!(
        reopened
            .history()
            .scene()
            .hierarchy()
            .unwrap()
            .assets
            .is_empty()
    );
}
#[test]
fn preview_resolves_only_audio_files_below_the_manifest_directory() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join("game.json"), r#"{"assets":"res/manifest.json"}"#).unwrap();
    fs::create_dir(root.join("res")).unwrap();
    fs::write(root.join("res/silence.wav"), []).unwrap();
    fs::write(root.join("other.wav"), []).unwrap();
    let project = Project::open(root).unwrap();
    let id = AssetId::new("ui").unwrap();
    for source in ["../other.wav", "missing.wav", "silence.wav"] {
        let spec = format!(
            r#"{{"version":1,"assets":[{{"id":"ui","kind":"audio","source":"{source}"}}]}}"#
        );
        fs::write(root.join("res/manifest.json"), spec).unwrap();
        let result = project.sound_paths([id.clone(), id.clone()]);
        if source == "silence.wav" {
            let files = result.unwrap();
            assert_eq!(files.len(), 1);
            assert_eq!(
                files[&id],
                root.join("res/silence.wav").canonicalize().unwrap()
            );
        } else {
            assert!(result.is_err());
        }
    }
}

#[test]
fn headless_audio_check_counts_shared_pcm_before_replacing_a_bundle() {
    use std::process::Command;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    silence::write(root).unwrap();
    let mut doc = SceneDocument::new("Audio").unwrap();
    doc.edit(|e| {
        let first = e.insert("First", None)?;
        let second = e.insert("Second", None)?;
        for node in [first, second] {
            let sound = SoundSource::new(AssetId::new("test.silent").unwrap());
            e.node(node)?.set(SoundSource::KEY, sound)?;
        }
        e.node(first)?.set(SoundListener::KEY, SoundListener {})
    })
    .unwrap();
    let path = Project::open(root).unwrap().file;
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, doc.bytes().unwrap()).unwrap();
    let check = |import: bool, dimension: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rnkit-studio"));
        cmd.arg("--project")
            .arg(root)
            .args(["--check", "--dimension", dimension, "--hz", "120"]);
        if import {
            cmd.arg("--import-assets");
        }
        cmd.output().unwrap()
    };
    for dimension in ["2d", "3d"] {
        let result = check(true, dimension);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report["dimension"], dimension);
        assert_eq!(report["sound_sources"], 2);
        assert_eq!(report["sound_clips"], 1);
        assert_eq!(report["sound_pcm_bytes"], 256 * 8);
        assert_eq!(report["preview_ticks"], 120);
    }
    let out = root.join("target/rnkit-studio/Portable.rnp");
    let bytes = fs::read(&out).unwrap();
    let original = root.join("silent.wav");
    let mut wav = fs::read(&original).unwrap();
    // A valid long track passes generic conversion but cannot be a short clip.
    let size = 480_001u32 * 2;
    wav[4..8].copy_from_slice(&(size + 36).to_le_bytes());
    wav[40..44].copy_from_slice(&size.to_le_bytes());
    wav.resize(44 + size as usize, 0);
    fs::write(&original, wav).unwrap();
    for import in [false, true] {
        let result = check(import, "3d");
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("test.silent"));
        assert_eq!(fs::read(&out).unwrap(), bytes);
    }
    silence::write(root).unwrap();
    assert!(check(true, "2d").status.success());
}

#[test]
fn playback_browses_a_private_selection_and_restores_the_document_on_stop() {
    let dir = tempfile::tempdir().unwrap();
    let mut e = editor(&dir);
    let a = e.add(Some(Shape::Box), false).unwrap();
    let b = e.add(Some(Shape::Sphere), false).unwrap();
    e.save().unwrap();
    let bytes = fs::read(&e.project.file).unwrap();
    let revision = e.history().revision();
    for start_with_seek in [false, true] {
        if start_with_seek {
            e.seek_preview(2).unwrap();
        } else {
            e.play().unwrap();
        }
        assert_eq!(e.selected(), Some(b));
        e.select(Some(a)).unwrap();
        assert_eq!(e.inspect().unwrap().unwrap().id, a);
        assert_eq!(e.history().selected(), Some(b));
        assert!(e.select(Some(NodeId(9001))).is_err());
        assert_eq!(e.selected(), Some(a));
        e.play().unwrap();
        e.pause().unwrap();
        e.seek_preview(1).unwrap();
        assert_eq!(e.selected(), Some(a));
        assert!(e.toggle_visibility().is_err());
        assert!(e.delete().is_err());
        let mut draft = e.inspect().unwrap().unwrap();
        draft.name = "Attempted overwrite".to_owned();
        assert!(e.apply(draft).is_err());
        assert!(e.save().is_err());
        e.select(None).unwrap();
        assert!(e.inspect().unwrap().is_none());
        e.stop();
        assert_eq!(e.selected(), Some(b));
        assert_eq!(revision, e.history().revision());
        assert!(!e.history().dirty());
        assert_eq!(fs::read(&e.project.file).unwrap(), bytes);
    }
}
