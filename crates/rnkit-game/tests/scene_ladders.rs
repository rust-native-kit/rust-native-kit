//! Players and guards on ladders, in 3D and in a side view.
#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::{
    bevy::math::{Vec2, Vec3, vec2, vec3},
    prelude::*,
    scene::*,
};

fn block(e: &mut Edit, space: BodySpace, at: Vec3, size: Vec3) -> SceneResult<NodeId> {
    let id = e.insert("Block", None)?;
    let node = e.node(id)?;
    node.local = LocalTransform::at(at);
    node.set(Body::KEY, Body::fixed(space).with_box(size))?;
    Ok(id)
}
fn ladder(e: &mut Edit, foot: Vec3, top: Vec3, both_ways: bool) -> SceneResult<NodeId> {
    let end = e.insert("Top", None)?;
    e.node(end)?.local = LocalTransform::at(top);
    let id = e.insert("Ladder", None)?;
    let node = e.node(id)?;
    node.local = LocalTransform::at(foot);
    node.set(
        NavigationLink::KEY,
        NavigationLink {
            both_ways,
            speed: 2.,
            ..NavigationLink::new(LinkKind::Climb, end)
        },
    )?;
    Ok(id)
}
fn at(player: &ScenePlayer, id: NodeId) -> Vec3 {
    player.node(id).unwrap().world.w_axis.truncate()
}
/// Hold a direction for some seconds. Returns whether the ladder was used.
fn hold(player: &mut ScenePlayer, id: NodeId, way: Vec2, jump: bool, seconds: f32) -> bool {
    let mut climbed = false;
    let hz = player.tick_rate().hz();
    for _ in 0..(seconds * hz as f32) as u32 {
        let input = Input {
            direction: way,
            action: jump,
            ..Input::default()
        };
        let before = at(player, id);
        player.queue_character(id, input).unwrap();
        player.step(Input::default());
        let moved = at(player, id).distance(before) * hz as f32;
        let on = player.character(id).unwrap().state().climbing.is_some();
        assert!(!on || moved < 7.1, "no leap at {before}, {moved} m/s");
        climbed |= on;
    }
    climbed
}

/// The hero stands at the foot of a platform 4 m high. Up is +X in 3D.
fn deep(both_ways: bool, hz: u32) -> (ScenePlayer, NodeId) {
    let mut doc = SceneDocument::new("Deep").unwrap();
    let hero = doc
        .edit(|e| {
            let space = BodySpace::Spatial;
            block(e, space, vec3(0., -0.5, 0.), vec3(60., 1., 20.))?;
            block(e, space, vec3(17., 2., 0.), vec3(30., 4., 6.))?;
            ladder(e, vec3(1.5, 0., 0.), vec3(2.5, 4., 0.), both_ways)?;
            let hero = e.insert("Hero", None)?;
            let node = e.node(hero)?;
            node.local = LocalTransform::at(vec3(-1., 0.95, 0.));
            Character::walker().scripted().attach(node)?;
            Ok(hero)
        })
        .unwrap();
    let player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
    (player, hero)
}

#[test]
fn a_walker_climbs_up_waits_and_comes_down_at_every_tick_rate() {
    for hz in [30, 60, 120] {
        let (mut p, id) = deep(true, hz);
        let up = vec2(1., 0.);
        assert!(hold(&mut p, id, up, false, 1.6));
        let middle = at(&p, id);
        assert!(middle.y > 1.4 && middle.y < 4.2, "{hz} {middle}");
        // Without input the character stays where it is, without falling.
        assert!(hold(&mut p, id, Vec2::ZERO, false, 1.));
        assert!(at(&p, id).distance(middle) < 0.05, "{hz}");
        assert!(p.character(id).unwrap().state().velocity.length() < 1e-3);
        hold(&mut p, id, up, false, 2.5);
        let state = p.character(id).unwrap().state();
        let top = at(&p, id);
        assert!(state.grounded && state.climbing.is_none());
        assert!((top.y - 4.9).abs() < 0.03 && top.x > 2.5, "{hz} {top}");
        // Back over the edge and down the ladder instead of falling.
        assert!(hold(&mut p, id, -up, false, 2.5));
        hold(&mut p, id, -up, false, 3.5);
        let low = at(&p, id);
        assert!((low.y - 0.9).abs() < 0.03 && low.x < 1.5, "{hz} {low}");
    }
}

#[test]
fn jumping_lets_go_and_passing_by_does_not_grab() {
    let (mut p, id) = deep(true, 60);
    assert!(hold(&mut p, id, vec2(1., 0.), false, 1.3));
    let high = at(&p, id).y;
    assert!(high > 1.8 && high < 4., "{high}");
    hold(&mut p, id, Vec2::ZERO, true, 0.05);
    assert!(!hold(&mut p, id, Vec2::ZERO, false, 1.2), "it falls");
    let low = at(&p, id);
    assert!((low.y - 0.9).abs() < 0.05, "{low}");
    // Across the foot of the ladder.
    let (mut p, id) = deep(true, 60);
    p.set_local(id, LocalTransform::at(vec3(1.2, 0.95, -2.)))
        .unwrap();
    assert!(!hold(&mut p, id, vec2(0., 1.), false, 0.8));
    assert!(at(&p, id).z > 1.);
}

#[test]
fn a_one_way_ladder_only_leads_up() {
    let (mut p, id) = deep(false, 60);
    assert!(hold(&mut p, id, vec2(1., 0.), false, 4.5));
    assert!((at(&p, id).y - 4.9).abs() < 0.03);
    assert!(
        !hold(&mut p, id, vec2(-1., 0.), false, 2.),
        "it falls instead"
    );
}

#[test]
fn a_platformer_climbs_through_the_floor_above_and_grabs_in_a_jump() {
    for hz in [60, 120] {
        let mut doc = SceneDocument::new("Side").unwrap();
        let id = doc
            .edit(|e| {
                let space = BodySpace::Planar;
                block(e, space, vec3(0., -0.5, 0.), vec3(20., 1., 1.))?;
                block(e, space, vec3(0., 3.75, 0.), vec3(20., 0.5, 1.))?;
                ladder(e, Vec3::ZERO, vec3(0., 4., 0.), true)?;
                let hero = e.insert("Hero", None)?;
                let node = e.node(hero)?;
                node.local = LocalTransform::at(vec3(0.2, 0.76, 0.));
                Character::platformer().scripted().attach(node)?;
                Ok(hero)
            })
            .unwrap();
        let mut p = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
        // Screen directions: up is negative.
        let (up, down) = (vec2(0., -1.), vec2(0., 1.));
        assert!(!hold(&mut p, id, vec2(-1., 0.), false, 0.1), "walking past");
        assert!(hold(&mut p, id, up, false, 1.));
        let middle = at(&p, id);
        assert!(
            middle.x.abs() < 0.01 && middle.y > 2.3 && middle.y < 3.1,
            "{middle}"
        );
        hold(&mut p, id, up, false, 1.5);
        assert!((at(&p, id).y - 4.75).abs() < 0.02, "{}", at(&p, id));
        hold(&mut p, id, Vec2::ZERO, false, 0.3);
        assert!(p.character(id).unwrap().grounded());
        assert!(hold(&mut p, id, down, false, 1.));
        // Let go with a jump, and catch the ladder again on the way down.
        hold(&mut p, id, Vec2::ZERO, true, 0.02);
        assert!(!hold(&mut p, id, Vec2::ZERO, false, 0.1));
        hold(&mut p, id, down, false, 2.5);
        hold(&mut p, id, Vec2::ZERO, false, 0.3);
        assert!((at(&p, id).y - 0.75).abs() < 0.02, "{}", at(&p, id));
        hold(&mut p, id, Vec2::ZERO, true, 0.1);
        assert!(hold(&mut p, id, up, false, 0.3), "out of a jump");
    }
}

#[test]
fn a_guard_with_its_own_feet_crosses_ladders_and_jumps() {
    for kind in [LinkKind::Climb, LinkKind::Jump] {
        let goal = vec3(5., 4.9, 1.);
        let mut doc = SceneDocument::new("Guard").unwrap();
        let (id, link) = doc
            .edit(|e| {
                let space = BodySpace::Spatial;
                let ground = block(e, space, vec3(0., -0.5, 0.), vec3(20., 1., 20.))?;
                block(e, space, vec3(5., 2., 0.), vec3(6., 4., 6.))?;
                let link = ladder(e, vec3(1., 0., 0.), vec3(3., 4., 0.), true)?;
                let mut settings = e
                    .node(link)?
                    .read::<NavigationLink>(NavigationLink::KEY)?
                    .unwrap();
                settings.kind = kind;
                e.node(link)?.set(NavigationLink::KEY, settings)?;
                let route = e.insert("Route", None)?;
                let stop = e.insert("Stop", Some(route))?;
                e.node(stop)?.local = LocalTransform::at(goal);
                e.node(stop)?.set(Waypoint::KEY, Waypoint::default())?;
                let id = e.insert("Guard", None)?;
                let node = e.node(id)?;
                node.local = LocalTransform::at(vec3(-5., 0.95, 3.));
                Character::walker().scripted().attach(node)?;
                let patrol = Patrol {
                    speed: 4.,
                    mode: TravelMode::Once,
                    plane: TravelPlane::Xz,
                    drive: PatrolDrive::Intent,
                    ..Patrol::new(route)
                };
                node.set(Patrol::KEY, patrol)?;
                let floor = FloorNavigation {
                    climb: true,
                    ..FloorNavigation::new(ground)
                };
                node.set(FloorNavigation::KEY, floor)?;
                Ok((id, link))
            })
            .unwrap();
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let mut used = false;
        for _ in 0..60 * 12 {
            let way = p.patrol(id).unwrap().intent().offset;
            let input = Input {
                direction: vec2(way.x, way.z).normalize_or_zero(),
                ..Input::default()
            };
            p.queue_character(id, input).unwrap();
            p.step(Input::default());
            used |= p.character(id).unwrap().state().climbing == Some(link);
        }
        let end = at(&p, id);
        assert!(used && end.distance(goal) < 0.4, "{kind:?} ended at {end}");
    }
}
