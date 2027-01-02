use super::*;
use crate::{Body, BodySpace, ComponentCatalog, SceneDocument, SceneHistory, Value, json};

fn sheet(columns: u16, rows: u16) -> TileSheet {
    TileSheet::new("art.rock".parse().unwrap(), columns, rows).unwrap()
}

#[test]
fn floor_on_both_axes_including_negative_boundaries() {
    let mut m = TileMap2D::new(0.5).unwrap();
    assert_eq!(m.cell([-0.001, 0.]), Some([-1, 0]));
    assert_eq!(m.cell([-8., -8.0001]), Some([-16, -17]));
    assert_eq!(m.cell([f32::NAN, 0.]), None);
    assert_eq!(m.cell([0., f32::INFINITY]), None);
    for p in [
        [-LIMIT, -LIMIT],
        [LIMIT - 1, LIMIT - 1],
        [-16, -17],
        [-1, 0],
        [0, 0],
    ] {
        assert!(m.paint(p, 1).unwrap());
        assert!(!m.paint(p, 1).unwrap());
        assert_eq!(m.at(p), 1);
        assert_eq!(m.cell(p.map(|v| v as f32 * 0.5)), Some(p));
    }
    assert_eq!(m.bounds(), Some(TileMap2D::DOMAIN));
    let before = m.clone();
    for p in [[-LIMIT - 1, -1], [0, LIMIT], [i32::MAX, i32::MIN]] {
        assert_eq!(m.at(p), 0);
        assert!(m.erase(p).is_err());
        assert!(m.line(p, [0, 0], 2).is_err());
    }
    assert_eq!(m, before);
    for (p, _) in before.cells_in(TileMap2D::DOMAIN) {
        assert!(m.erase(p).unwrap());
    }
    assert_eq!(m.bounds(), None);
    assert_eq!(m.chunk_count(), 0);
    assert!(m.data.is_empty());
}

#[test]
fn clipped_sparse_iteration_and_merged_boxes_match_independent_dense_grid() {
    use std::collections::BTreeMap;
    let mut m = TileMap2D::default();
    let mut expected = BTreeMap::new();
    let mut seed = 1929u32;
    for y in -35..34 {
        for x in -34..49 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let tile = (seed >> 29).min(4) as u16;
            m.paint([x, y], tile).unwrap();
            if tile != 0 {
                expected.insert([x, y], tile);
            }
        }
    }
    assert_eq!(m.len(), expected.len());
    let mut covered = BTreeMap::new();
    for b in m.collision_rectangles().unwrap() {
        assert!(!b.is_empty());
        for j in b.min[1]..b.max[1] {
            for i in b.min[0]..b.max[0] {
                assert!(covered.insert([i, j], m.at([i, j])).is_none());
            }
        }
    }
    assert_eq!(
        covered,
        expected
            .clone()
            .into_iter()
            .filter(|(_, t)| *t <= 2)
            .collect()
    );
    for (lo, hi) in [
        ([-19, -15], [32, 27]),
        ([-16, -32], [-15, -31]),
        ([0, 0], [1, 1]),
        ([-32, 0], [0, 32]),
        ([0; 2], [0; 2]),
        ([50, 0], [4, 0]),
        ([i32::MIN; 2], [i32::MAX; 2]),
        ([i32::MAX; 2], [i32::MIN; 2]),
    ] {
        let region = TileRect::new(lo, hi);
        let got = m.cells_in(region).collect::<BTreeMap<_, _>>();
        assert_eq!(
            got,
            expected
                .clone()
                .into_iter()
                .filter(|(p, _)| region.contains(*p))
                .collect()
        );
    }
}

#[test]
fn merged_terrain_has_no_seams_and_respects_gaps_and_style_changes() {
    let mut m = TileMap2D::default();
    m.rectangle([32, 19], [-31, -1], 1).unwrap();
    m.rectangle([0, 0], [-17, 19], 2).unwrap();
    m.rectangle([-31, 64], [32, 64], 1).unwrap();
    m.line([0, 20], [32, 20], 3).unwrap();
    assert_eq!(
        m.collision_rectangles().unwrap(),
        [
            TileRect::new([-31, -1], [33, 20]),
            TileRect::new([-31, 64], [33, 65])
        ]
    );
    m.set_style(2, TileStyle::new([99; 3], false)).unwrap();
    assert_eq!(m.collision_rectangles().unwrap().len(), 4);
    let mut noisy = TileMap2D::default();
    for y in 0..130 {
        for x in 0..130 {
            if (x + y) % 2 == 0 {
                noisy.paint([x, y], 1).unwrap();
            }
        }
    }
    assert!(noisy.collision_rectangles().unwrap_err().contains("8192"));
}

#[test]
fn stroke_fill_and_clone_share_untouched_chunks_and_reject_partial_changes() {
    let mut m = TileMap2D::default();
    assert_eq!(m.line([-64, 17], [32, 0], 3).unwrap(), 97);
    assert_eq!(m.line([32, 0], [-64, 17], 3).unwrap(), 0);
    assert_eq!(m.line([0, 0], [0, 0], 1).unwrap(), 1);
    let mut copy = m.clone();
    assert!(Arc::ptr_eq(&copy.data, &m.data));
    assert!(copy.paint([0, 0], 2).unwrap());
    assert_eq!(m.at([0, 0]), 1);
    assert!(Arc::ptr_eq(&copy.data[&0][&2], &m.data[&0][&2]));
    m.clear();
    assert_eq!(m.rectangle([17, 12], [-13, -3], 1).unwrap(), 31 * 16);
    assert_eq!(m.line([0, -3], [0, 12], 3).unwrap(), 16);
    assert_eq!(m.fill([-1, -3], 2).unwrap(), 13 * 16);
    assert_eq!(m.fill([1, 0], 0).unwrap(), 17 * 16);
    assert_eq!(m.bounds(), Some(TileRect::new([-13, -3], [1, 13])));
    let before = m.clone();
    assert!(m.fill([1, 0], 1).unwrap_err().contains("Rectangle"));
    assert!(m.line([0, 0], [65536, 0], 2).is_err());
    assert!(m.rectangle([-LIMIT; 2], [LIMIT - 1; 2], 1).is_err());
    assert!(m.paint([0, 0], 5).is_err());
    assert_eq!(m, before);
    m.clear();
    m.rectangle([0, 0], [255, 255], 1).unwrap();
    m.paint([256, 0], 1).unwrap();
    let before = m.clone();
    assert!(m.fill([1, 1], 2).is_err());
    assert_eq!(before, m);
}

#[test]
fn full_map_can_still_be_edited_and_never_half_applies_a_stroke() {
    let mut m = TileMap2D::default();
    for i in 0..TileMap2D::MAX_CHUNKS as i32 {
        m.paint([i * EDGE, 0], 1).unwrap();
    }
    let before = m.clone();
    assert!(m.line([-16, 0], [16, 0], 2).is_err());
    assert_eq!(m, before);
    assert_eq!(m.line([0, 0], [16, 0], 2).unwrap(), 17);
    m.erase([32, 0]).unwrap();
    assert_eq!(m.chunk_count(), TileMap2D::MAX_CHUNKS - 1);
    assert!(m.paint([-1, 0], 1).unwrap());
    assert_eq!(m.chunks_in(TileRect::new([0; 2], [48, 16])).count(), 2);
}

#[test]
fn sheet_changes_preserve_styles_and_reject_lossy_replacement() {
    let mut m = TileMap2D::default();
    let style = m.style(2).unwrap();
    m.set_sheet(Some(sheet(4, 2))).unwrap();
    assert_eq!(m.style(2).unwrap(), style);
    assert_eq!(m.sheet().unwrap().uv(0), None);
    assert_eq!(m.sheet().unwrap().uv(5), Some([[0., 0.5], [0.25, 1.]]));
    assert_eq!(m.sheet().unwrap().uv(8), Some([[0.75, 0.5], [1., 1.]]));
    m.paint([0, 0], 8).unwrap();
    let before = m.clone();
    assert!(
        m.set_sheet(Some(sheet(2, 2)))
            .unwrap_err()
            .contains("Tile 8")
    );
    assert!(m.set_palette(palette()).is_err());
    assert_eq!(before, m);
    m.set_sheet(None).unwrap();
    assert_eq!(m.at([0, 0]), 8);
    assert_eq!(m.tile_count(), 8);
    m.erase([0, 0]).unwrap();
    m.set_sheet(Some(sheet(1, 1))).unwrap();
    assert!(m.paint([0, 0], 2).is_err());
    assert!(m.set_style(0, style).is_err());
}

#[test]
fn canonical_chunk_codec_rejects_duplicates_malformed_runs_and_invalid_limits() {
    let mut m = TileMap2D::default();
    m.rectangle([-16, -32], [15, -17], 2).unwrap();
    m.paint([0, 0], 1).unwrap();
    let val = serde_json::to_value(&m).unwrap();
    assert_eq!(
        val["chunks"],
        json!([
        {"at":[-1,-2],"runs":"ff0002"},{"at":[0,-2],"runs":"ff0002"},{"at":[0,0],"runs":"000001fe0000"}])
    );
    let mut shuffled = val.clone();
    shuffled["chunks"].as_array_mut().unwrap().reverse();
    let decoded = serde_json::from_value::<TileMap2D>(shuffled).unwrap();
    assert_eq!(m, decoded);
    assert_eq!(serde_json::to_value(decoded).unwrap(), val);
    for runs in [
        "",
        "z00001",
        "에러",
        "ff0001ff0001",
        "fe0001",
        "ff0000",
        "ff0005",
        "000001fe0001",
        "ff0001!",
    ] {
        let bad = json!({"chunks":[{"at":[0,0],"runs":runs}]});
        assert!(serde_json::from_value::<TileMap2D>(bad).is_err(), "{runs}");
    }
    for bad in [
        json!({"chunks":[val["chunks"][0],val["chunks"][0]]}),
        json!({"chunks":[{"at":[32768,0],"runs":"ff0001"}]}),
        json!({"sheet":{"image":{"$asset":"a"},"columns":0,"rows":1}}),
        json!({"sheet":{"image":{"$asset":"a"},"columns":65535,"rows":65535}}),
        json!({"cell_size":0}),
        json!({"palette":[]}),
        json!({"palette":vec![palette()[0];4097]}),
        json!({"foreground":1}),
        json!({"unknown":0}),
    ] {
        assert!(serde_json::from_value::<TileMap2D>(bad).is_err());
    }
}

#[test]
fn scene_roundtrip_grid_dependencies_body_validation_and_grouped_undo() {
    let mut doc = SceneDocument::new("Tiles").unwrap();
    let id = doc
        .edit(|e| {
            let id = e.add_tilemap("World", TileMap2D::default())?;
            e.set_tile_collision(id, true)?;
            Ok(id)
        })
        .unwrap();
    let catalog = ComponentCatalog::default().with_builtins().unwrap();
    let original = doc.bytes().unwrap();
    let mut history = SceneHistory::new(doc).unwrap();
    history
        .edit("Paint terrain", |e| {
            e.select(Some(id));
            e.edit_tiles(id, |m| {
                m.rectangle([15, 0], [-16, -1], 2)?;
                m.set_sheet(Some(sheet(2, 4)))?;
                m.line([-4, 0], [0, 6], 5)
            })?;
            catalog.set(e, id, TileMap2D::KEY, "foreground", Value::Bool(true))
        })
        .unwrap();
    let saved = history.scene().bytes().unwrap();
    let scene = SceneDocument::parse(&saved).unwrap();
    catalog.validate(&scene).unwrap();
    assert_eq!(
        scene.sprite_grids().unwrap().into_values().next(),
        Some([2, 4])
    );
    let node = scene.node(id).unwrap();
    assert!(node.tilemap().unwrap().unwrap().foreground());
    assert_eq!(
        node.read::<Body>(Body::KEY).unwrap(),
        Some(Body::fixed(BodySpace::Planar))
    );
    for body in [
        Body::fixed(BodySpace::Spatial),
        Body::dynamic(BodySpace::Planar),
    ] {
        assert!(
            history
                .edit("Body", |e| e.node(id)?.set(Body::KEY, body))
                .is_err()
        );
    }
    assert!(
        history
            .edit("Primitive", |e| e
                .node(id)?
                .set(crate::PRIMITIVE_KEY, json!({})))
            .is_err()
    );
    assert_eq!(history.scene().bytes().unwrap(), saved);
    history.undo().unwrap();
    assert_eq!(history.scene().bytes().unwrap(), original);
    history.redo().unwrap();
    assert_eq!(history.selected(), Some(id));
    assert_eq!(history.scene().bytes().unwrap(), saved);
}

#[test]
fn paint_and_palette_changes_update_collision_bits_without_touching_other_versions() {
    let mut layer = TileMap2D::default();
    layer.line([-17, 4], [32, 4], 1).unwrap();
    layer.line([0, 4], [15, 4], 3).unwrap();
    let saved = layer.clone();
    let old = layer.collision_rectangles().unwrap();
    assert_eq!(
        old,
        [
            TileRect::new([-17, 4], [0, 5]),
            TileRect::new([16, 4], [33, 5])
        ]
    );
    layer.set_style(3, TileStyle::new([20; 3], true)).unwrap();
    assert_eq!(
        layer.collision_rectangles().unwrap(),
        [TileRect::new([-17, 4], [33, 5])]
    );
    assert!(Arc::ptr_eq(&saved.data[&0][&1], &layer.data[&0][&1]));
    assert!(!Arc::ptr_eq(&saved.data[&0][&0], &layer.data[&0][&0]));
    layer
        .set_palette(vec![TileStyle::new([33; 3], false); 4])
        .unwrap();
    assert!(!layer.has_solids());
    layer.set_style(4, TileStyle::new([11; 3], true)).unwrap();
    layer.paint([0, 4], 4).unwrap();
    assert!(layer.has_solids());
    assert_eq!(
        layer.collision_rectangles().unwrap(),
        [TileRect::new([0, 4], [1, 5])]
    );
    let round: TileMap2D = serde_json::from_value(serde_json::to_value(&layer).unwrap()).unwrap();
    assert_eq!(round, layer);
    layer.paint([0, 4], 1).unwrap();
    assert!(!layer.has_solids());
    assert_eq!(saved.collision_rectangles().unwrap(), old);
}

#[test]
fn snapshot_reads_survive_undo_and_invalidate_on_raw_component_access() {
    let mut doc = SceneDocument::new("Terrain").unwrap();
    let mut map = TileMap2D::default();
    map.paint([-1, 0], 2).unwrap();
    let id = doc.edit(|e| e.add_tilemap("Cliff", map)).unwrap();
    let original = doc.clone();
    let first = original.tilemap(id).unwrap().unwrap();
    assert!(std::ptr::eq(first, doc.tilemap(id).unwrap().unwrap()));
    let saved = doc.bytes().unwrap();
    let mut history = SceneHistory::new(doc).unwrap();
    let failed = history
        .edit("Bad runs", |e| {
            assert_eq!(e.document().tilemap(id)?.unwrap().at([-1, 0]), 2);
            e.node(id)?.components.get_mut(TileMap2D::KEY).unwrap()["chunks"][0]["runs"] =
                json!("?");
            Ok(())
        })
        .unwrap_err();
    assert!(failed.to_string().contains("Cliff"), "{failed}");
    assert_eq!(history.scene().bytes().unwrap(), saved);
    assert_eq!(history.undo_label(), None);
    history
        .edit("Change cliff", |e| {
            e.edit_tiles(id, |m| m.paint([-1, 0], 3))?;
            assert_eq!(e.document().tilemap(id)?.unwrap().at([-1, 0]), 3);
            let node = e.node(id)?;
            node.components.get_mut(TileMap2D::KEY).unwrap()["foreground"] = json!(true);
            assert!(e.document().tilemap(id)?.unwrap().foreground());
            e.node(id)?.components.remove(TileMap2D::KEY);
            assert!(e.document().tilemap(id)?.is_none());
            e.set_tilemap(id, TileMap2D::default())
        })
        .unwrap();
    assert!(history.scene().tilemap(id).unwrap().unwrap().is_empty());
    history.undo().unwrap();
    assert!(std::ptr::eq(
        first,
        history.scene().tilemap(id).unwrap().unwrap()
    ));
    assert_eq!(first.at([-1, 0]), 2);
    assert!(!first.foreground());
    assert_eq!(history.scene(), &SceneDocument::parse(&saved).unwrap());
    history.redo().unwrap();
    assert!(history.scene().tilemap(id).unwrap().unwrap().is_empty());
    assert_eq!(original.bytes().unwrap(), saved);
}

#[test]
fn changing_chunks_keeps_the_canonical_format_and_exact_history_budget() {
    let mut layer = TileMap2D::new(0.5).unwrap();
    layer.set_sheet(Some(sheet(4, 4))).unwrap();
    for p in [[-100, -35], [-2, 0], [0, 0], [60, 0], [91, 74], [18, 88]] {
        layer.paint(p, 12).unwrap();
    }
    let mut raw = serde_json::to_value(&layer).unwrap();
    let blocks = raw["chunks"].as_array_mut().unwrap();
    blocks.swap(1, 3);
    for b in blocks {
        if let Value::String(s) = &mut b["runs"] {
            s.make_ascii_uppercase();
        }
    }
    let mut doc = SceneDocument::new("외부 편집").unwrap();
    let id = doc
        .edit(|edit| {
            let id = edit.insert("Tile \"층\" \\ 3", None)?;
            edit.node(id)?.set(TileMap2D::KEY, raw)?;
            Ok(id)
        })
        .unwrap();
    let loaded = doc.tilemap(id).unwrap().unwrap();
    assert_eq!(&layer, loaded);
    let mut history = SceneHistory::new(doc).unwrap();
    let mut bytes = 0;
    for (cell, tile) in [
        ([-800, -80], 3),
        ([0, 0], 0),
        ([0, 0], 15),
        ([18, 88], 2),
        ([-100, -35], 0),
        ([30, 30], 16),
    ] {
        let before = history.scene().bytes().unwrap();
        assert_eq!(history.scene().encoded_len().unwrap(), before.len());
        bytes += before.len();
        history
            .edit("Change cell", |e| e.edit_tiles(id, |m| m.paint(cell, tile)))
            .unwrap();
        layer.paint(cell, tile).unwrap();
        let stored = &history.scene().node(id).unwrap().components[TileMap2D::KEY];
        assert_eq!(stored, &serde_json::to_value(&layer).unwrap());
        assert_eq!(history.scene().tilemap(id).unwrap().unwrap(), &layer);
        assert_eq!(history.history_bytes(), bytes);
        assert!(
            history
                .scene()
                .hierarchy()
                .unwrap()
                .assets
                .contains(&layer.sheet().unwrap().image.id)
        );
    }
    let before = history.scene().bytes().unwrap();
    let failed = history.edit("Oversized", |e| {
        e.node(id)?.set(
            "user.data",
            json!({"notes":"0".repeat(crate::MAX_SCENE_BYTES)}),
        )
    });
    assert!(matches!(failed, Err(crate::SceneError::Limit("16 MiB"))));
    assert_eq!(history.scene().bytes().unwrap(), before);
    assert_eq!(history.history_bytes(), bytes);
}
