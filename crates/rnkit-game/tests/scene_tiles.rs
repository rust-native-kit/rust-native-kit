//! Author, run and edit a layer via the same public API as a project.
use rnkit_game::{bevy::math::Quat, prelude::*, scene::*};

fn lens() -> SceneLens {
    SceneCamera::Planar {
        center: Vec2::ZERO,
        points_per_unit: 32.,
    }
    .lens(Vec2::splat(256.))
    .unwrap()
}

#[test]
fn tile_projection_respects_parents_painter_order_holes_and_local_edits() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Painting")?;
    let (background, shape, front, skew) = doc.edit(|e| {
        let mut m = TileMap2D::default();
        m.rectangle([-1, -1], [0, 0], 1).unwrap();
        let background = e.add_tilemap("Background", m.clone())?;
        let shape = e.insert("Actor", None)?;
        e.node(shape)?
            .set(Primitive::KEY, Primitive::new(Shape::Rectangle, [90; 3]))?;
        m.set_foreground(true);
        m.erase([0, 0]).unwrap();
        let front = e.add_tilemap("Front", m)?;
        let parent = e.insert("Rotated", None)?;
        e.node(parent)?.local = LocalTransform {
            translation: vec3(5., 2., 0.),
            scale: vec3(-2., 3., 1.),
            rotation: Quat::from_rotation_z(0.6),
        };
        let skew = e.insert("Skew", Some(parent))?;
        e.node(skew)?.local.rotation = Quat::from_rotation_z(-0.25);
        let mut layer = TileMap2D::new(0.25).unwrap();
        layer.paint([-16, 3], 2).unwrap();
        e.node(skew)?.set(TileMap2D::KEY, layer)?;
        Ok((background, shape, front, skew))
    })?;
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    assert!(p.omitted_components().is_empty());
    assert!(!p.has_sprites());
    assert!(p.has_tilemaps());
    assert_eq!(p.tilemaps().count(), 3);
    let lens = lens();
    let center = Vec2::splat(128.);
    assert_eq!(lens.pick_scene(&p, center), Some(shape));
    assert_eq!(lens.pick_scene(&p, center + vec2(-5., 1.)), Some(front));
    assert_eq!(
        lens.pick_scene(&p, center + vec2(26., -25.)),
        Some(background)
    );
    assert_eq!(lens.pick_scene(&p, Vec2::ZERO), None);
    assert_eq!(lens.tile_cell(&p, front, center), Some([0; 2]));
    assert_eq!(
        lens.tile_cell(&p, front, vec2(127.99, 128.01)),
        Some([-1, -1])
    );
    assert_eq!(lens.tile_cell(&p, front, Vec2::NAN), None);
    assert_eq!(lens.tile_cell(&p, shape, Vec2::ZERO), None);
    let n = p.node(skew).unwrap();
    let grid = lens.tile_projection(n, p.tilemap(skew).unwrap()).unwrap();
    let at = vec2(-15.5, 3.5);
    let expected = lens
        .project(n.world.transform_point3((at * 0.25).extend(0.)))
        .unwrap();
    assert!(grid.screen(at).distance(expected) < 0.0001);
    assert_eq!(grid.cell(expected), Some([-16, 3]));
    assert_eq!(lens.pick_scene(&p, expected), Some(skew));
    let bounds = p.planar_node(skew).unwrap();
    assert!(
        bounds
            .world
            .w_axis
            .truncate()
            .distance(n.world.transform_point3((at * 0.25).extend(0.)))
            < 1e-5
    );
    let fail = p.edit_tiles(front, |m| {
        m.paint([0, 0], 1)?;
        m.paint([1, 0], 99)
    });
    assert!(fail.is_err());
    assert_eq!(lens.pick_scene(&p, center), Some(shape));
    p.edit_tiles(front, |m| m.paint([0, 0], 1))?;
    assert_eq!(lens.pick_scene(&p, center), Some(front));
    assert_eq!(doc.node(front)?.tilemap()?.unwrap().at([0, 0]), 0);
    let fresh = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    assert_eq!(lens.pick_scene(&fresh, center), Some(shape));
    Ok(())
}

#[cfg(feature = "2d")]
#[test]
fn painted_and_image_layers_cull_batch_and_preview_without_mutation() -> SceneResult<()> {
    let mut doc = SceneDocument::new("Image tiles")?;
    let id = doc.edit(|e| {
        let mut map = TileMap2D::default();
        map.set_sheet(Some(
            TileSheet::new("atlas".parse().unwrap(), 4, 4).unwrap(),
        ))
        .unwrap();
        map.rectangle([-96, -96], [96, 96], 1).unwrap();
        map.paint([0, 0], 16).unwrap();
        e.add_tilemap("Atlas", map)
    })?;
    let p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    assert_eq!(p.sprite_grids(), doc.sprite_grids()?);
    assert_eq!(p.sprite_grids().into_values().next(), Some([4, 4]));
    let lens = lens();
    let mut draw = Draw2D::new(Vec2::splat(256.));
    let view = lens.draw_scene_preview(&mut draw, &p, None);
    assert_eq!(view.chunks, 4);
    assert_eq!(view.quads, 64);
    assert_eq!(view.stride, 1);
    assert_eq!(draw.triangles(), 128);
    assert_eq!(draw.batches(), 1);
    let mut preview = p.tilemap(id).unwrap().clone();
    preview.line([-4, 0], [3, 0], 0).unwrap();
    preview.set_sheet(None).unwrap();
    draw.begin(draw.size());
    let view = lens.draw_scene_preview(&mut draw, &p, Some((id, &preview)));
    assert_eq!(view.quads, 56);
    assert_eq!(draw.triangles(), 112);
    assert_eq!(draw.batches(), 1);
    assert_eq!(p.tilemap(id).unwrap().at([0, 0]), 16);
    Ok(())
}

#[cfg(feature = "2d")]
#[test]
fn million_cell_extent_has_a_bounded_overview_and_exact_pick() -> SceneResult<()> {
    let mut map = TileMap2D::default();
    for j in -2..2 {
        for i in -2..2 {
            map.rectangle([i * 256, j * 256], [i * 256 + 255, j * 256 + 255], 1)
                .unwrap();
        }
    }
    map.erase([0, 0]).unwrap();
    assert_eq!(map.len(), 1048575);
    let mut doc = SceneDocument::new("Zoom")?;
    let id = doc.edit(|e| e.add_tilemap("Layer", map))?;
    let p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    let mut d = Draw2D::new(Vec2::splat(1024.));
    let far = SceneCamera::Planar {
        center: Vec2::ZERO,
        points_per_unit: 1.,
    }
    .lens(d.size())
    .unwrap();
    let stats = far.draw_scene_preview(&mut d, &p, None);
    assert_eq!(stats.chunks, 4096);
    assert_eq!(stats.stride, 4);
    assert_eq!(stats.quads, TileDrawStats::MAX_QUADS);
    assert_eq!(d.batches(), 1);
    assert_eq!(far.pick_scene(&p, vec2(512.5, 511.5)), None);
    assert_eq!(far.pick_scene(&p, vec2(513.5, 511.5)), Some(id));
    d.begin(d.size());
    assert_eq!(lens().draw_scene_preview(&mut d, &p, None).quads, 63);
    Ok(())
}

#[test]
fn collision_is_opt_in_and_empty_decoration_does_not_satisfy_floor_diagnostics() -> SceneResult<()>
{
    let mut doc = SceneDocument::new("Opt in")?;
    let id = doc.edit(|e| e.add_tilemap("Floor", TileMap2D::default()))?;
    let p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
    assert!(p.physics_stats().is_none());
    doc.edit(|e| {
        e.set_tile_collision(id, true)?;
        e.edit_tiles(id, |m| m.paint([0, -1], 3))?;
        let player = e.insert("Player", None)?;
        Character::platformer().attach(e.node(player)?)
    })?;
    assert_eq!(
        doc.physics_summary()?.support_issues[0],
        Some(SupportIssue::NoSolid)
    );
    doc.edit(|e| e.edit_tiles(id, |m| m.paint([0, -1], 1)))?;
    assert_eq!(doc.physics_summary()?.support_issues[0], None);
    if !cfg!(feature = "physics2d") {
        assert!(
            ScenePlayer::new(&doc, TickRate::HZ_60)
                .err()
                .unwrap()
                .to_string()
                .contains("physics2d")
        );
    }
    Ok(())
}

#[cfg(feature = "physics2d")]
mod physics {
    use super::*;

    fn y(p: &ScenePlayer, id: NodeId) -> f32 {
        p.node(id).unwrap().world.w_axis.y
    }
    fn platform() -> SceneResult<(SceneDocument, NodeId, NodeId)> {
        let mut doc = SceneDocument::new("Terrain")?;
        let (layer, player) = doc.edit(|e| {
            let layer = e.add_tilemap("Terrain", TileMap2D::default())?;
            e.set_tile_collision(layer, true)?;
            let player = e.insert("Player", None)?;
            let c = Character::platformer();
            e.node(player)?.local.translation = Vec3::Y * c.body().size.y * 0.5;
            c.attach(e.node(player)?)?;
            Ok((layer, player))
        })?;
        Ok((doc, layer, player))
    }

    #[test]
    fn fill_pit_remove_floor_and_repaint_on_the_next_tick_at_both_rates() -> SceneResult<()> {
        let (mut doc, layer, player) = platform()?;
        doc.edit(|e| e.edit_tiles(layer, |m| m.line([-33, -1], [33, -1], 1)))?;
        for rate in [TickRate::HZ_60, TickRate::HZ_120] {
            let mut p = ScenePlayer::new(&doc, rate)?;
            assert_eq!(p.tile_layer(layer).unwrap().collision_boxes().len(), 1);
            assert_eq!(
                p.tile_stats(),
                SceneTileStats {
                    layers: 1,
                    tiles: 67,
                    chunks: 6,
                    boxes: 1
                }
            );
            let feet = y(&p, player);
            p.step(Input::default());
            assert!(p.character(player).unwrap().state().grounded);
            p.edit_tiles(layer, |m| m.line([-1, -1], [0, -1], 3))?;
            assert_eq!(p.tile_layer(layer).unwrap().collision_boxes().len(), 2);
            assert_eq!(p.tile_stats().boxes, 2);
            // Same outer dimensions, different interior. Never treat an
            // AABB covering all the terrain as a solid floor.
            for _ in 0..rate.hz() / 3 {
                p.step(Input::default());
            }
            assert!(!p.character(player).unwrap().state().grounded);
            assert!(y(&p, player) < feet - 0.5);
            p.edit_tiles(layer, |m| {
                m.clear();
                Ok(())
            })?;
            p.set_local(player, doc.node(player)?.local)?;
            p.step(Input::default());
            assert!(!p.character(player).unwrap().state().grounded);
            assert_eq!(p.body(layer).unwrap().geometry().size, Vec3::ZERO);
            p.edit_tiles(layer, |m| m.line([-2, -1], [1, -1], 1))?;
            p.set_local(player, doc.node(player)?.local)?;
            p.step(Input::default());
            assert!(p.character(player).unwrap().state().grounded);
            assert!((y(&p, player) - feet).abs() < 0.01);
            p.step(Input {
                action: true,
                ..Default::default()
            });
            assert!(p.character(player).unwrap().state().jumped);
        }
        Ok(())
    }

    #[test]
    fn empty_layer_can_be_painted_before_first_tick_and_erased() -> SceneResult<()> {
        let (doc, layer, player) = platform()?;
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
        p.edit_tiles(layer, |m| m.line([-1, -1], [0, -1], 2))?;
        p.step(Input::default());
        assert!(p.character(player).unwrap().state().grounded);
        p.edit_tiles(layer, |m| m.fill([0, -1], 0))?;
        for _ in 0..60 {
            p.step(Input::default());
        }
        assert!(y(&p, player) < 0.);
        assert_eq!(p.physics_stats().unwrap().invalid, 0);
        Ok(())
    }

    #[test]
    fn offset_and_scaled_terrain_supports_real_dynamic_body_and_reports_layer_id() -> SceneResult<()>
    {
        let mut doc = SceneDocument::new("Terrain contacts")?;
        let (floor, ball) = doc.edit(|e| {
            let mut m = TileMap2D::new(0.5).unwrap();
            m.rectangle([-4, -1], [3, -1], 1).unwrap();
            m.paint([12, -1], 2).unwrap();
            let floor = e.add_tilemap("Ground", m)?;
            let node = e.node(floor)?;
            node.local.scale = vec3(2., 1.5, 1.);
            node.local.translation = vec3(0., 1., 0.);
            node.set(
                Body::KEY,
                Body {
                    offset: vec3(0., 0.5, 0.),
                    ..Body::fixed(BodySpace::Planar)
                },
            )?;
            let ball = e.insert("Ball", None)?;
            e.node(ball)?.local.translation = vec3(0., 4., 0.);
            e.node(ball)?.set(
                Body::KEY,
                Body {
                    shape: BodyShape::Ball,
                    ..Body::dynamic(BodySpace::Planar)
                },
            )?;
            Ok((floor, ball))
        })?;
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        let mut contact = false;
        for _ in 0..240 {
            p.step(Input::default());
            contact |= p
                .collisions()
                .iter()
                .any(|c| c.started && c.other(ball) == Some(floor));
        }
        assert!(contact);
        assert!((y(&p, ball) - 2.25).abs() < 0.01, "{}", y(&p, ball));
        assert!(p.body(ball).unwrap().sleeping());
        p.edit_tiles(floor, |m| m.fill([-4, -1], 0))?;
        for _ in 0..60 {
            p.step(Input::default());
        }
        assert!(y(&p, ball) < 0., "ball still at {}", y(&p, ball));
        Ok(())
    }
}

#[test]
fn camera_stream_publishes_whole_windows_only_and_keeps_gameplay_separate()
-> Result<(), Box<dyn std::error::Error>> {
    use std::{io::Cursor, sync::mpsc, time::Duration};
    let mut source = TileMap2D::default();
    source.line([-48, 0], [47, 0], 3)?;
    let mut file = Vec::new();
    source.write_archive(&mut file)?;
    let archive = TileArchive::read(Cursor::new(file))?;
    let (notify, wake) = mpsc::channel();
    let mut stream = TileStream::with_wake(archive, 2, move || {
        let _ = notify.send(());
    })?;
    let mut doc = SceneDocument::new("Scenery")?;
    let (id, other) = doc.edit(|e| {
        let id = e.add_tilemap("Clouds", stream.layout().clone())?;
        let other = e.add_tilemap("Signs", TileMap2D::new(2.).unwrap())?;
        Ok((id, other))
    })?;
    let mut p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    assert!(
        p.stream_visible_tiles(other, &mut stream, lens(), 0)
            .is_err()
    );
    assert!(stream.target().is_none());
    let wait = || wake.recv_timeout(Duration::from_secs(5)).unwrap();
    let initial = p.stream_visible_tiles(id, &mut stream, lens(), 0)?;
    wait();
    let stats = match initial {
        Some(stats) => stats,
        None => p.stream_visible_tiles(id, &mut stream, lens(), 0)?.unwrap(),
    };
    assert_eq!(stats.loaded, 2);
    assert_eq!(p.tile_stats().tiles, 32);
    assert!(
        p.stream_visible_tiles(id, &mut stream, lens(), 0)?
            .is_none()
    );
    let prior = p.tilemap(id).unwrap().clone();
    stream.request(TileMap2D::DOMAIN);
    wait();
    assert!(
        p.update_tile_stream(id, &mut stream, TileMap2D::DOMAIN)
            .is_err()
    );
    assert_eq!(p.tilemap(id).unwrap(), &prior);
    assert!(!stream.pending());
    let camera = SceneCamera::Planar {
        center: vec2(16., 0.),
        points_per_unit: 32.,
    }
    .lens(Vec2::splat(256.))
    .unwrap();
    let next = p.stream_visible_tiles(id, &mut stream, camera, 0)?;
    wait();
    let stats = match next {
        Some(stats) => stats,
        None => p.stream_visible_tiles(id, &mut stream, camera, 0)?.unwrap(),
    };
    assert_eq!((stats.loaded, stats.reused), (1, 1));
    let m = p.tilemap(id).unwrap();
    assert_eq!(m.at([-1, 0]), 0);
    assert_eq!(m.at([31, 0]), 3);
    assert!(doc.node(id)?.tilemap()?.unwrap().is_empty());

    #[cfg(feature = "physics2d")]
    {
        doc.edit(|e| {
            e.edit_tiles(id, |m| m.line([-2, 0], [2, 0], 1))?;
            e.set_tile_collision(id, true)
        })?;
        let mut active = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        let error = active
            .stream_visible_tiles(id, &mut stream, lens(), 0)
            .unwrap_err();
        assert!(error.to_string().contains("collision"), "{error}");
        assert_eq!(active.tile_stats().boxes, 1);
        assert_eq!(active.tilemap(id).unwrap().at([-1, 0]), 1);
    }
    Ok(())
}

#[cfg(feature = "2d")]
#[test]
#[ignore = "Release CPU timings. Run alone with --ignored --nocapture."]
fn terrain_costs() -> Result<(), Box<dyn std::error::Error>> {
    use std::{hint::black_box, io::BufWriter, time::Instant};
    fn measure<T>(what: &str, samples: usize, mut action: impl FnMut(usize) -> T) {
        for i in 0..16 {
            black_box(action(i));
        }
        let mut ns = Vec::with_capacity(samples);
        for i in 0..samples {
            let start = Instant::now();
            black_box(action(i));
            ns.push(start.elapsed().as_nanos() as u64);
        }
        ns.sort_unstable();
        let us = |percent: usize| ns[(percent * samples).div_ceil(100) - 1] as f64 / 1000.;
        println!(
            "TERRAIN {what} n={samples} p50_us={:.3} p95_us={:.3} p99_us={:.3}",
            us(50),
            us(95),
            us(99)
        );
    }
    let mut map = TileMap2D::default();
    map.set_sheet(Some(TileSheet::new("atlas".parse()?, 8, 8)?))?;
    for x in -512..512 {
        map.line([x, -512], [x, 511], 1 + (x & 1) as u16)?;
    }
    assert_eq!(map.len(), 1 << 20);
    assert_eq!(map.chunk_count(), 4096);
    assert_eq!(
        map.collision_rectangles()?,
        [TileRect::new([-512, -512], [512, 512])]
    );
    let mut file = tempfile::tempfile()?;
    map.write_archive(BufWriter::new(&mut file))?;
    let len = file.metadata()?.len();
    let mut archive = TileArchive::read(file)?;
    let window = |i: usize| {
        let x = ((i % 48) as i32 - 24) * 16;
        TileRect::new([x, -96], [x + 192, 96])
    };
    let initial = archive.load(window(0), 144)?;
    assert_eq!(initial.stats.bytes, 144 * 512);
    let next = archive.load(window(1), 144)?;
    assert_eq!(
        (next.stats.loaded, next.stats.reused, next.stats.bytes),
        (12, 132, 6144)
    );
    println!(
        "TERRAIN file bytes={len} window_bytes={} shift_bytes={} reused={}",
        initial.stats.bytes, next.stats.bytes, next.stats.reused
    );
    measure("file_shift", 384, |i| archive.load(window(i), 144).unwrap());
    measure("file_repeat", 256, |_| {
        archive.load(window(47), 144).unwrap()
    });
    measure("colliders", 80, |_| map.collision_rectangles().unwrap());
    measure("cell_edit", 640, |_| {
        let mut edit = map.clone();
        edit.erase([0, 0]).unwrap();
        edit
    });
    measure("save_json", 32, |_| serde_json::to_vec(&map).unwrap());
    let mut doc = SceneDocument::new("Cost")?;
    let id = doc.edit(|e| e.add_tilemap("Field", map))?;
    let player = ScenePlayer::new(&doc, TickRate::HZ_120)?;
    let mut d = Draw2D::new(vec2(1920., 1080.));
    for (what, ppu, count) in [("camera", 32., 384), ("overview", 1., 96)] {
        let camera = |i: usize| {
            SceneCamera::Planar {
                center: vec2((i % 48) as f32 - 24., 0.),
                points_per_unit: ppu,
            }
            .lens(d.size())
            .unwrap()
        };
        let lenses = (0..48).map(camera).collect::<Vec<_>>();
        let visible = lenses[0].draw_scene_preview(&mut d, &player, None);
        assert_eq!(d.batches(), 1);
        println!(
            "TERRAIN {what} chunks={} quads={} stride={} batches={}",
            visible.chunks,
            visible.quads,
            visible.stride,
            d.batches()
        );
        measure(what, count, |i| {
            d.begin(d.size());
            let stats = lenses[i % 48].draw_scene_preview(&mut d, &player, None);
            black_box(&d);
            stats
        });
    }
    measure("pick", 1024, |i| {
        lens().tile_cell(&player, id, vec2((i % 256) as f32, 20.))
    });
    Ok(())
}
