use bevy::math::{Rect, Vec2, vec2};
use rnkit_physics2d::*;

const DT: f32 = 1. / 60.;
fn body() -> Rect {
    Rect::from_corners(Vec2::ZERO, vec2(5., 10.))
}
fn floor() -> Platform {
    Platform::ledge(1, vec2(-60., 10.), 140.)
}
#[test]
fn continuous_sweep_on_a_one_pixel_target_in_both_frames_of_reference() {
    let p = Platform::ledge(2, vec2(-50., 100.), 140.).moving(vec2(0., -50.));
    let d = vec2(10., 1200.);
    let hit = cast_box(body(), d, p).unwrap();
    assert_eq!(hit.time, 90. / 1250.);
    let result = move_box(body(), d, &[p], false);
    assert_eq!(result.displacement, vec2(10., 40.));
    assert_eq!(result.ground, Some(2));
    assert!(cast_box(body(), -d, floor()).is_none());
    assert!(cast_box(body(), Vec2::Y, Platform::ledge(1, Vec2::ZERO, 10.)).is_none());
    assert_eq!(move_box(body(), d, &[p], true).displacement, d);
}
#[test]
fn slide_against_a_wall_and_resolve_a_corner_in_any_input_order() {
    let wall = Platform::solid(2, Rect::from_corners(vec2(55., -20.), vec2(58., 200.)));
    let ground = Platform::solid(1, Rect::from_corners(vec2(-30., 60.), vec2(115., 65.)));
    for surfaces in [[wall, ground], [ground, wall]] {
        let r = move_box(body(), Vec2::splat(100.), &surfaces, false);
        assert_eq!(r.wall, Some(2));
        assert_eq!(r.ground, Some(1));
        assert_eq!(r.displacement, vec2(50., 50.));
        assert!(!r.crushed);
    }
}
#[test]
fn platform_carries_both_axes_without_a_jump_and_releases_when_dropping() {
    let mut m = Motor2d::new(vec2(0., 10.), Vec2::splat(10.));
    let tune = Platformer::default();
    let idle = Movement2d::default();
    assert!(m.step(idle, &tune, &[floor()], DT).landed);
    let mut p = floor().moving(vec2(2., -1.));
    for _ in 0..60 {
        let event = m.step(idle, &tune, &[p], DT);
        assert!(!event.landed);
        assert!(m.grounded());
        p.bounds = p.at(1.);
    }
    assert_eq!(m.feet, vec2(120., -50.));
    m.step(Movement2d { drop: true, ..idle }, &tune, &[p], DT);
    assert!(!m.grounded());
    assert!(m.feet.y > p.bounds.min.y);
}
#[test]
fn late_jump_buffered_landing_and_dash_have_single_edges() {
    let tune = Platformer::default();
    let mut m = Motor2d::new(vec2(0., 10.), Vec2::splat(10.));
    let idle = Movement2d::default();
    let jump = Movement2d { jump: true, ..idle };
    m.step(idle, &tune, &[floor()], DT);
    for _ in 0..3 {
        m.step(idle, &tune, &[], DT);
    }
    assert!(m.step(jump, &tune, &[], DT).jumped);
    assert!(!m.step(jump, &tune, &[], DT).jumped);
    m.feet.y = 9.;
    m.velocity.y = 150.;
    assert!(m.step(jump, &tune, &[floor()], DT).landed);
    assert!(m.step(idle, &tune, &[floor()], DT).jumped);
    let dash = Movement2d { dash: true, ..idle };
    assert!(m.step(dash, &tune, &[], DT).dashed);
    assert!(!m.step(dash, &tune, &[], DT).dashed);
}
#[test]
fn tile_merging_preserves_distinct_ledge_tops_and_ids() {
    use TileKind::*;
    let map = [
        Solid, Solid, Ledge, Ledge, Solid, Solid, Ledge, Ledge, Empty, Empty, Empty, Empty,
    ];
    let out = TileCollisions::bake(&map, 4, Vec2::ZERO, Vec2::splat(5.), 0).unwrap();
    assert_eq!(out.occupied, 8);
    assert_eq!(out.platforms.len(), 3);
    assert_eq!(out.platforms[0].bounds.size(), Vec2::splat(10.));
    assert_eq!(out.platforms[2].id, 2);
    assert!(TileCollisions::bake(&map, 5, Vec2::ZERO, Vec2::ONE, 0).is_none());
    assert!(TileCollisions::bake(&map, 4, Vec2::ZERO, Vec2::ONE, u32::MAX).is_none());
}
