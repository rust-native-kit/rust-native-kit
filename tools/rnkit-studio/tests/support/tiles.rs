use super::*;
use rnkit_studio::{ObjectPreset, TileAction, TileBrush};

fn point(e: &Editor, id: NodeId, cell: [i32; 2]) -> Vec2 {
    let grid = e
        .rig
        .lens()
        .unwrap()
        .tile_projection(
            e.player().node(id).unwrap(),
            e.player().tilemap(id).unwrap(),
        )
        .unwrap();
    grid.screen(Vec2::from_array(cell.map(|n| n as f32 + 0.5)))
}
fn paint(e: &mut Editor, id: NodeId, start: [i32; 2], end: [i32; 2]) -> anyhow::Result<()> {
    e.pointer(touch(Contact::Down, point(e, id, start)))?;
    e.pointer(touch(Contact::Up, point(e, id, end)))
}

#[test]
fn create_one_stroke_noop_cancel_undo_redo_save_and_reopen() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    e.rig.mode = ViewMode::Spatial;
    let id = e.add_preset(ObjectPreset::Tilemap)?;
    assert_eq!(e.selected(), Some(id));
    assert_eq!(e.rig.mode, ViewMode::Planar);
    assert_eq!(e.tile_brush(), Some(TileBrush::Paint));
    let empty = e.history().revision();
    let start = point(&e, id, [-3, -1]);
    let end = point(&e, id, [3, -1]);
    e.pointer(touch(Contact::Down, start))?;
    e.pointer(touch(Contact::Move, end))?;
    assert!(e.manipulating());
    assert_eq!(e.paint_preview().unwrap().1.len(), 7);
    assert!(e.player().tilemap(id).unwrap().is_empty());
    assert_eq!(e.history().revision(), empty);
    e.pointer(touch(Contact::Cancel, end))?;
    assert!(e.paint_preview().is_none());
    assert_eq!(e.history().revision(), empty);
    e.pointer(touch(Contact::Down, start))?;
    e.pointer(touch(Contact::Move, point(&e, id, [0, -1])))?;
    e.pointer(touch(Contact::Up, end))?;
    assert_eq!(e.history().undo_label(), Some("Paint tiles"));
    assert_eq!(e.player().tilemap(id).unwrap().len(), 7);
    let revision = e.history().revision();
    paint(&mut e, id, [-3, -1], [3, -1])?;
    assert_eq!(e.history().revision(), revision);
    e.undo()?;
    assert!(e.player().tilemap(id).unwrap().is_empty());
    e.redo()?;
    e.tile_action(id, TileAction::Collision(true))?;
    assert_eq!(e.tile_panel().unwrap().boxes, 1);
    e.save()?;
    e.play()?;
    assert!(e.tile_brush().is_none());
    assert!(e.tile_action(id, TileAction::Choose(3)).is_err());
    e.stop();
    let reopened = editor(&dir);
    assert_eq!(
        reopened.player().tilemap(id).unwrap(),
        e.player().tilemap(id).unwrap()
    );
    assert_eq!(
        reopened.player().tile_layer(id).unwrap().collision_boxes(),
        &[TileRect::new([-3, -1], [4, 0])]
    );
    Ok(())
}

#[test]
fn rectangle_sample_fill_erase_and_safe_cancellation() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let id = e.add_tilemap()?;
    e.tile_action(id, TileAction::Choose(3))?;
    e.tile_action(id, TileAction::Brush(TileBrush::Rectangle))?;
    let a = point(&e, id, [2, 1]);
    let b = point(&e, id, [-2, -1]);
    e.pointer(touch(Contact::Down, a))?;
    e.pointer(touch(Contact::Move, b))?;
    assert_eq!(e.tile_cursor(), Some(TileRect::new([-2, -1], [3, 2])));
    e.pointer(touch(Contact::Up, b))?;
    assert_eq!(e.player().tilemap(id).unwrap().len(), 15);
    let before = e.history().revision();
    e.tile_action(id, TileAction::Choose(1))?;
    e.tile_action(id, TileAction::Brush(TileBrush::Pick))?;
    paint(&mut e, id, [0, 0], [0, 0])?;
    assert_eq!(e.tile_panel().unwrap().tile, 3);
    assert_eq!(e.tile_brush(), Some(TileBrush::Paint));
    assert_eq!(before, e.history().revision());
    e.tile_action(id, TileAction::Choose(2))?;
    e.tile_action(id, TileAction::Brush(TileBrush::Fill))?;
    assert!(paint(&mut e, id, [3, 0], [3, 0]).is_err());
    assert!(!e.manipulating());
    assert_eq!(before, e.history().revision());
    paint(&mut e, id, [0, 0], [0, 0])?;
    assert_eq!(e.player().tilemap(id).unwrap().at([-2, 1]), 2);
    e.tile_action(id, TileAction::Brush(TileBrush::Erase))?;
    paint(&mut e, id, [-2, 0], [2, 0])?;
    assert_eq!(e.player().tilemap(id).unwrap().len(), 10);
    let revision = e.history().revision();
    e.pointer(touch(Contact::Down, a))?;
    e.rig.size += vec2(70., 35.);
    e.pointer(touch(Contact::Up, b))?;
    assert!(!e.painting_stroke());
    assert_eq!(revision, e.history().revision());
    e.pointer(touch(Contact::Down, a))?;
    e.pointer(touch(Contact::Up, Vec2::NAN))?;
    assert_eq!(revision, e.history().revision());
    e.pointer(touch(Contact::Down, a))?;
    e.select(None)?;
    assert!(!e.manipulating());
    e.select(Some(id))?;
    assert_eq!(e.tile_brush(), None);
    e.tile_action(id, TileAction::Brush(TileBrush::Erase))?;
    let mut p = touch(Contact::Down, point(&e, id, [-2, 1]));
    e.pointer(p)?;
    p.id += 1;
    p.phase = Contact::Up;
    e.pointer(p)?;
    assert!(e.manipulating());
    e.pointer(touch(Contact::Up, vec2(-99., -99.)))?;
    assert_eq!(e.history().revision(), revision);
    Ok(())
}

#[test]
fn sheet_and_style_preserve_tiles_and_failed_resize_keeps_history() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let id = e.add_tilemap()?;
    e.tile_action(id, TileAction::Choose(4))?;
    paint(&mut e, id, [-2, 1], [2, 1])?;
    e.tile_action(id, TileAction::Solid(4, true))?;
    let mut form = e.inspect()?.unwrap();
    form.add_component(Body::KEY)?;
    form.set_field_text(TileMap2D::KEY, "cell_size", "0.5")?;
    e.apply(form)?;
    assert_eq!(e.player().tilemap(id).unwrap().cell_size(), 0.5);
    assert_eq!(e.tile_panel().unwrap().boxes, 1);
    e.tile_action(id, TileAction::Color(4, [241, 62, 89]))?;
    let sheet = TileSheet::new("terrain".parse()?, 2, 2).unwrap();
    e.assign_tile_sheet(id, Some(sheet.clone()))?;
    let revision = e.history().revision();
    assert!(e.tile_action(id, TileAction::Grid(1, 1)).is_err());
    assert_eq!(e.history().revision(), revision);
    assert_eq!(e.player().tilemap(id).unwrap().sheet(), Some(&sheet));
    e.tile_action(id, TileAction::Detach)?;
    assert_eq!(
        e.player().tilemap(id).unwrap().style(4),
        Some(TileStyle::new([241, 62, 89], true))
    );
    assert_eq!(e.player().tilemap(id).unwrap().len(), 5);
    Ok(())
}

#[test]
fn in_view_palette_uses_drawn_targets_without_painting_behind_buttons() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    let id = e.add_tilemap()?;
    e.assign_tile_sheet(id, Some(TileSheet::new("art".parse()?, 8, 5).unwrap()))?;
    let before = e.history().revision();
    for size in [vec2(360., 440.), vec2(1200., 790.), vec2(158., 255.)] {
        e.rig.size = size;
        let tray = e.tile_shelf().unwrap();
        let key = tray.last;
        let p = tray.button(key).unwrap().center();
        for phase in [Contact::Down, Contact::Move, Contact::Up] {
            e.pointer(touch(phase, p))?;
        }
        assert_eq!(e.tile_panel().unwrap().tile, key);
        assert_eq!(e.tile_cursor(), None);
        let arrow = tray.arrow(true).center();
        e.pointer(touch(Contact::Down, arrow))?;
        e.pointer(touch(Contact::Up, arrow))?;
        assert_eq!(e.tile_panel().unwrap().tile, tray.next.unwrap());
        assert!(e.player().tilemap(id).unwrap().is_empty());
        assert_eq!(before, e.history().revision());
    }
    Ok(())
}

#[test]
#[ignore = "Measures full Studio stroke and undo CPU costs, run with --profile play --ignored --nocapture"]
fn tile_editor_costs() -> anyhow::Result<()> {
    use std::{hint::black_box, time::Instant};
    for (side, kind) in [(128, "room"), (1024, "terrain"), (1024, "striped")] {
        let profile = |mut v: Vec<u128>| {
            v.sort_unstable();
            let ms = |p: usize| v[(v.len() * p).div_ceil(100) - 1] as f64 / 1_000_000.;
            format!("p50_ms={:.4} p95_ms={:.4}", ms(50usize), ms(95usize))
        };
        let dir = tempfile::tempdir()?;
        let mut e = editor(&dir);
        let mut layer = TileMap2D::default();
        let start = -side / 2;
        for x in start..start + side {
            let k = if kind == "striped" {
                1 + (x & 1) as u16
            } else {
                1
            };
            layer.line([x, start], [x, start + side - 1], k).unwrap();
        }
        let id = e.edit("Terrain", |edit| {
            let id = edit.add_tilemap("Floor", layer)?;
            edit.set_tile_collision(id, true)?;
            edit.select(Some(id));
            Ok(id)
        })?;
        e.rig.size = vec2(1420., 790.);
        e.tile_action(id, TileAction::Choose(3))?;
        e.tile_action(id, TileAction::Brush(TileBrush::Paint))?;
        let initial = e.history().scene().bytes()?;
        let mut up = Vec::new();
        let mut movement = Vec::new();
        let mut undo = Vec::new();
        let mut redo = Vec::new();
        for i in 0..14 {
            let point_at = point(&e, id, [0, 0]);
            let hover = point(&e, id, [2, 0]);
            let begin = Instant::now();
            e.pointer(touch(Contact::Down, point_at))?;
            e.pointer(touch(Contact::Move, hover))?;
            black_box(e.paint_preview());
            let a = begin.elapsed().as_nanos();
            let begin = Instant::now();
            e.pointer(touch(Contact::Up, hover))?;
            let b = begin.elapsed().as_nanos();
            assert_eq!(e.player().tilemap(id).unwrap().at([1, 0]), 3);
            assert_eq!(e.tile_panel().unwrap().boxes, 4);
            let begin = Instant::now();
            e.undo()?;
            let c = begin.elapsed().as_nanos();
            assert_eq!(e.tile_panel().unwrap().boxes, 1);
            let begin = Instant::now();
            e.redo()?;
            let d = begin.elapsed().as_nanos();
            e.undo()?;
            if i >= 2 {
                movement.push(a);
                up.push(b);
                undo.push(c);
                redo.push(d);
            }
        }
        assert_eq!(initial, e.history().scene().bytes()?);
        for (operation, times) in [
            ("drag", movement),
            ("commit", up),
            ("undo", undo),
            ("redo", redo),
        ] {
            println!(
                "AUTHOR {kind} {operation} cells={} scene_bytes={} n={} {}",
                side * side,
                initial.len(),
                times.len(),
                profile(times)
            );
        }
    }
    Ok(())
}

#[test]
fn tile_player_single_undo_and_playtest_gap_after_a_stroke() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    e.rig.size = vec2(1180., 700.);
    e.rig.mode = ViewMode::Spatial;
    let count = e.history().scene().nodes().len();
    let player = e.add_preset(ObjectPreset::PlayerOnTiles)?;
    assert_eq!(e.selected(), Some(player));
    assert_eq!(e.rig.mode, ViewMode::Planar);
    assert_eq!(e.history().scene().nodes().len(), count + 2);
    let floor = e
        .history()
        .scene()
        .nodes()
        .find_map(|(id, n)| n.components.contains_key(TileMap2D::KEY).then_some(id))
        .unwrap();
    assert!(e.add_preset(ObjectPreset::PlayerOnTiles).is_err());
    e.undo()?;
    assert_eq!(e.history().scene().nodes().len(), count);
    e.redo()?;
    e.select(Some(floor))?;
    e.tile_action(floor, TileAction::Brush(TileBrush::Erase))?;
    paint(&mut e, floor, [-2, 0], [1, 0])?;
    assert_eq!(e.tile_panel().unwrap().map.len(), 24);
    assert_eq!(e.tile_panel().unwrap().boxes, 2);
    e.play()?;
    for _ in 0..48 {
        e.advance(Input::default());
    }
    assert!(!e.player().character(player).unwrap().grounded());
    assert!(e.player().local(player)?.translation.y < -1.25);
    e.stop();
    e.undo()?;
    assert_eq!(e.player().tilemap(floor).unwrap().len(), 28);
    e.save()?;
    drop(e);
    let mut e = editor(&dir);
    e.step(Input::default())?;
    assert!(e.player().character(player).unwrap().grounded());
    e.step(Input {
        action: true,
        ..Default::default()
    })?;
    assert!(e.player().character(player).unwrap().state().jumped);
    Ok(())
}

#[test]
fn switching_between_brush_and_modal_transform_releases_the_previous_tool() -> anyhow::Result<()> {
    use rnkit_studio::TransformInput;
    let dir = tempfile::tempdir()?;
    let mut e = editor(&dir);
    e.rig.size = vec2(1180., 700.);
    let id = e.add_tilemap()?;
    let before = e.history().revision();
    let at = point(&e, id, [2, 2]);
    e.pointer(touch(Contact::Down, at))?;
    assert!(e.painting_stroke());
    e.begin_transform(Tool::Rotate, at)?;
    assert!(e.transform_status().is_some());
    assert!(!e.painting_stroke() && e.tile_brush().is_none());
    e.transform_input(TransformInput::Character('9'))?;
    e.tile_action(id, TileAction::Brush(TileBrush::Paint))?;
    assert!(e.transform_status().is_none());
    assert_eq!(e.player().local(id)?.rotation, Quat::IDENTITY);
    assert_eq!(e.history().revision(), before);
    assert!(e.duplicate_and_move(Vec2::NAN).is_err());
    assert_eq!(e.history().revision(), before);
    assert_eq!(e.tile_brush(), Some(TileBrush::Paint));
    e.duplicate_and_move(at)?;
    assert!(e.transform_status().is_some() && e.tile_brush().is_none());
    e.transform_input(TransformInput::Cancel)?;
    e.undo()?;
    assert_eq!(e.selected(), Some(id));
    assert!(e.tile_brush().is_none());
    assert!(e.player().tilemap(id).unwrap().is_empty());
    Ok(())
}
