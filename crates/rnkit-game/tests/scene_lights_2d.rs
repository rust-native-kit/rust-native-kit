//! 2D light from the saved scene to the drawing commands.
#![cfg(all(feature = "2d", feature = "physics2d"))]
use rnkit_game::{bevy::math::Rect, prelude::*, scene::*, sprites::Draw2D};

fn lens() -> SceneLens {
    SceneCamera::Planar {
        center: Vec2::ZERO,
        points_per_unit: 20.,
    }
    .lens(vec2(400., 300.))
    .unwrap()
}
fn put(e: &mut Edit, name: &str, at: Vec2) -> SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    e.node(id)?.local = LocalTransform::at(at.extend(0.));
    Ok(id)
}
fn drawn(player: &ScenePlayer) -> Draw2D {
    let mut draw = Draw2D::new(vec2(400., 300.));
    draw.rect(
        Rect::from_corners(Vec2::ZERO, draw.size()),
        rnkit_game::bevy::color::Color::WHITE,
    );
    lens().draw_lights(&mut draw, player);
    draw
}
/// Lights and the points that outline them. Shadows add points.
fn shape(player: &ScenePlayer) -> (usize, usize) {
    let draw = drawn(player);
    let light = draw.illumination().unwrap();
    (light.lights(), light.outline_points())
}

#[test]
fn a_scene_without_light_is_drawn_as_before() {
    let doc = SceneDocument::new("Day").unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    assert!(!player.has_lights_2d() && player.ambient_2d().is_none());
    assert!(drawn(&player).illumination().is_none());
    assert!(player.set_ambient_2d(Ambient2D::default()).is_err());
}

#[test]
fn lights_are_culled_changed_and_hidden_during_play() {
    let mut doc = SceneDocument::new("Night").unwrap();
    let [near, edge, far] = doc
        .edit(|e| {
            let mut add = |name: &str, x: f32| {
                let id = put(e, name, vec2(x, 0.))?;
                e.node(id)?.set(Light2D::KEY, Light2D::default())?;
                SceneResult::Ok(id)
            };
            // The view is 20 m wide, the range 6 m.
            Ok([add("Near", 0.)?, add("Edge", 15.)?, add("Far", 17.)?])
        })
        .unwrap();
    let doc = SceneDocument::parse(&doc.bytes().unwrap()).unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    assert_eq!(player.lights_2d().count(), 3);
    assert_eq!(player.ambient_2d(), Some(Ambient2D::default()));
    assert_eq!(shape(&player).0, 2);
    let off = Light2D {
        brightness: 0.,
        ..Light2D::default()
    };
    player.set_light_2d(near, off).unwrap();
    assert_eq!(player.light_2d(near), Some(off));
    assert_eq!(shape(&player).0, 1);
    let wide = Light2D {
        range: 9.,
        ..Light2D::default()
    };
    player.set_light_2d(far, wide).unwrap();
    assert_eq!(shape(&player).0, 2);
    let bad = Light2D { range: 0., ..wide };
    assert!(player.set_light_2d(edge, bad).is_err());
    // Identical frames compare equal, so an idle view uploads nothing.
    assert!(drawn(&player) == drawn(&player));
}

#[test]
fn only_solid_bodies_on_the_chosen_layers_cast_shadows() {
    let build = |body: Body, light: Light2D, at: Vec2| {
        let mut doc = SceneDocument::new("Shadow").unwrap();
        doc.edit(|e| {
            let id = put(e, "Crate", vec2(3., 0.))?;
            e.node(id)?.set(Body::KEY, body)?;
            let id = put(e, "Lamp", at)?;
            e.node(id)?.set(Light2D::KEY, light)
        })
        .unwrap();
        shape(&ScenePlayer::new(&doc, TickRate::HZ_60).unwrap()).1
    };
    let solid = Body::fixed(BodySpace::Planar);
    let lamp = Light2D::default();
    let open = build(
        solid,
        Light2D {
            shadows: false,
            ..lamp
        },
        Vec2::ZERO,
    );
    assert!(build(solid, lamp, Vec2::ZERO) > open);
    for (body, light, at) in [
        (
            Body {
                sensor: true,
                ..solid
            },
            lamp,
            Vec2::ZERO,
        ),
        (
            Body { layers: 2, ..solid },
            Light2D {
                blocked_by: 1,
                ..lamp
            },
            Vec2::ZERO,
        ),
        // A lamp inside the crate shines out of it.
        (solid, lamp, vec2(3.1, 0.1)),
        (solid, lamp, vec2(-5., 0.)),
    ] {
        assert_eq!(build(body, light, at), open, "{body:?} {at}");
    }
    // Every shape has an outline.
    for shape in [BodyShape::Ball, BodyShape::Capsule, BodyShape::Box] {
        let body = Body {
            shape,
            size: vec3(1., 2., 1.),
            ..solid
        };
        assert!(build(body, lamp, Vec2::ZERO) > open, "{shape:?}");
    }
}

#[test]
fn doors_and_dug_tiles_change_the_shadow() {
    let mut doc = SceneDocument::new("Cave").unwrap();
    let mut map = TileMap2D::new(1.).unwrap();
    map.rectangle([-6, 2], [6, 4], 1).unwrap();
    let tiles = doc
        .edit(|e| {
            let tiles = e.add_tilemap("Rock", map)?;
            e.set_tile_collision(tiles, true)?;
            let id = put(e, "Lamp", Vec2::ZERO)?;
            e.node(id)?.set(Light2D::KEY, Light2D::default())?;
            Ok(tiles)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let before = shape(&player).1;
    player
        .edit_tiles(tiles, |map| map.rectangle([-1, 2], [1, 4], 0))
        .unwrap();
    assert!(shape(&player).1 > before, "a hole adds two corners");
}

/// `cargo test --profile play --test scene_lights_2d -- --ignored --nocapture`
#[test]
#[ignore = "timing"]
fn measure_the_cost_of_lights_and_shadows() {
    for (lights, shadows) in [(16, false), (16, true), (64, true), (256, true)] {
        let mut doc = SceneDocument::new("Cost").unwrap();
        let mut map = TileMap2D::new(0.5).unwrap();
        for i in 0..1200i32 {
            let cell = [(i * 37) % 80 - 40, (i * 53) % 60 - 30];
            map.paint(cell, 1).unwrap();
        }
        doc.edit(|e| {
            let tiles = e.add_tilemap("Rock", map)?;
            e.set_tile_collision(tiles, true)?;
            for i in 0..200 {
                let at = vec2((i * 7 % 40) as f32 - 20., (i * 11 % 30) as f32 - 15.);
                let id = put(e, "Crate", at)?;
                e.node(id)?.set(Body::KEY, Body::fixed(BodySpace::Planar))?;
            }
            for i in 0..lights {
                let at = vec2((i * 13 % 20) as f32 - 9.8, (i * 7 % 15) as f32 - 7.3);
                let id = put(e, "Lamp", at)?;
                let light = Light2D {
                    range: 5.,
                    shadows,
                    ..Light2D::default()
                };
                e.node(id)?.set(Light2D::KEY, light)?;
            }
            Ok(())
        })
        .unwrap();
        let player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let mut draw = Draw2D::new(vec2(400., 300.));
        let mut times: Vec<_> = (0..300)
            .map(|_| {
                draw.begin(vec2(400., 300.));
                let start = std::time::Instant::now();
                lens().draw_lights(&mut draw, &player);
                start.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let light = draw.illumination().unwrap();
        println!(
            "LIGHT2D {lights} shadows={shadows}: p50 {:.3} p95 {:.3} ms, {} corners",
            times[150],
            times[285],
            light.outline_points()
        );
    }
}
