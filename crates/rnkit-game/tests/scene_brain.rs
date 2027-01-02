//! Behavior rules of a scene, played without any game code.
#![cfg(feature = "physics3d")]
use rnkit_game::{
    bevy::math::{Vec3, vec3},
    prelude::*,
    scene::*,
};

struct Stage {
    doc: SceneDocument,
    guard: NodeId,
    hero: NodeId,
}
fn stage(rules: &str) -> SceneResult<Stage> {
    let mut doc = SceneDocument::new("Yard")?;
    let (guard, hero) = doc.edit(|e| {
        let hero = e.insert("Hero", None)?;
        e.node(hero)?.local = LocalTransform::at(vec3(20., 0., 0.));
        let route = e.insert("Route", None)?;
        for (i, x) in [0., 4.].into_iter().enumerate() {
            let id = e.insert(format!("Stop {i}"), Some(route))?;
            e.node(id)?.local = LocalTransform::at(vec3(x, 0., 0.));
            e.node(id)?.set(Waypoint::KEY, Waypoint::default())?;
        }
        let guard = e.insert("Guard", None)?;
        let node = e.node(guard)?;
        node.set(
            Patrol::KEY,
            Patrol {
                speed: 2.,
                plane: TravelPlane::Xz,
                target: Some(hero),
                ..Patrol::new(route)
            },
        )?;
        node.set(Brain::KEY, Brain::new(rules))?;
        Ok((guard, hero))
    })?;
    let doc = SceneDocument::parse(&doc.bytes()?)?;
    Ok(Stage { doc, guard, hero })
}
fn at(player: &ScenePlayer, id: NodeId) -> Vec3 {
    player.local(id).unwrap().translation
}
fn said(player: &ScenePlayer, id: NodeId) -> Vec<String> {
    let events = player.brain_events(id).iter();
    events.map(|e| e.name.to_string()).collect()
}

#[test]
fn a_guard_patrols_attacks_what_comes_near_and_goes_back() {
    let rules = "if distance < 5\n  chase 1.5\n  say strike\n  wait 0.5\npatrol";
    for hz in [60, 120] {
        let s = stage(rules).unwrap();
        let mut player = ScenePlayer::new(&s.doc, TickRate::new(hz)).unwrap();
        for _ in 0..hz {
            player.step(Input::default());
        }
        assert!((at(&player, s.guard).x - 2.).abs() < 0.05);
        assert_eq!(player.brain(s.guard).unwrap().line(), Some(5));
        // The hero appears beside the route.
        let place = LocalTransform::at(vec3(2., 0., 4.));
        player.set_local(s.hero, place).unwrap();
        let mut strikes = Vec::new();
        for tick in 0..hz * 4 {
            player.step(Input::default());
            if !said(&player, s.guard).is_empty() {
                strikes.push(f64::from(tick) / f64::from(hz));
            }
        }
        // 2.5 m at 2 m/s, then one strike after every half second.
        assert!((strikes[0] - 1.25).abs() < 0.06, "{hz} {strikes:?}");
        for w in strikes.windows(2) {
            assert!((w[1] - w[0] - 0.5).abs() < 0.04, "{hz} {strikes:?}");
        }
        assert!(at(&player, s.guard).distance(place.translation) <= 1.5);
        player
            .set_local(s.hero, LocalTransform::at(vec3(30., 0., 0.)))
            .unwrap();
        for _ in 0..hz * 6 {
            player.step(Input::default());
        }
        assert!(at(&player, s.guard).z.abs() < 0.01, "back on its route");
        assert!(said(&player, s.guard).is_empty());
    }
}

#[test]
fn earlier_rules_interrupt_and_game_code_answers_questions() {
    let rules = "\
if health <= 20
  flee 10
  stand
if alarm > 0
  ask gate
  say open
  set alarm 0
within 0.5
  stand
patrol";
    let s = stage(rules).unwrap();
    let mut player = ScenePlayer::new(&s.doc, TickRate::HZ_60).unwrap();
    player.set_brain_value(s.guard, "health", 100.).unwrap();
    player.step(Input::default());
    assert_eq!(player.brain(s.guard).unwrap().line(), Some(9));
    // Giving up after half a second moves on to the next line.
    for _ in 0..60 {
        player.step(Input::default());
    }
    assert!(at(&player, s.guard).x > 0.5);

    player.set_brain_value(s.guard, "alarm", 1.).unwrap();
    player.step(Input::default());
    let asked = player.brain_events(s.guard).to_vec();
    assert_eq!((&*asked[0].name, asked[0].question), ("gate", true));
    for _ in 0..30 {
        player.step(Input::default());
        assert!(said(&player, s.guard).is_empty(), "asked only once");
        assert_eq!(player.brain(s.guard).unwrap().line(), Some(5));
    }
    player.answer_brain(s.guard, "gate", true).unwrap();
    player.step(Input::default());
    assert_eq!(said(&player, s.guard), ["open"]);
    assert_eq!(player.brain(s.guard).unwrap().value("alarm"), Some(0.));

    let near = at(&player, s.guard) + Vec3::Z * 2.;
    player.set_local(s.hero, LocalTransform::at(near)).unwrap();
    player.set_brain_value(s.guard, "health", 10.).unwrap();
    for _ in 0..60 * 6 {
        player.step(Input::default());
    }
    let away = at(&player, s.guard).distance(near);
    assert!((10. ..10.2).contains(&away), "{away}");
    assert_eq!(player.brain(s.guard).unwrap().line(), Some(3));
    for (name, value) in [("helth", 1.), ("distance", 1.), ("health", f32::NAN)] {
        assert!(player.set_brain_value(s.guard, name, value).is_err());
    }
}

#[test]
fn rules_play_animations_and_mistakes_stop_at_loading() {
    let s = stage("repeat 1\n  play attack\n  wait 1").unwrap();
    let error = ScenePlayer::new(&s.doc, TickRate::HZ_60).err().unwrap();
    assert!(error.to_string().contains("Line 2"), "{error}");
    let mut doc = s.doc.clone();
    let art = doc
        .edit(|e| {
            let art = e.insert("Art", Some(s.guard))?;
            let graph = AnimatorGraph::new(
                [AnimatorState::new("Idle", 0), AnimatorState::new("Hit", 1)],
                [AnimatorTransition::any("Hit").on("attack")],
            );
            e.node(art)?.set(AnimatorGraph::KEY, graph)?;
            e.node(s.guard)?.set(
                Brain::KEY,
                Brain::new("if distance < 30\n  play attack\n  wait 9"),
            )?;
            Ok(art)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    for _ in 0..3 {
        player.step(Input::default());
    }
    assert_eq!(player.animator(art).unwrap().state(), "Hit");

    // Rules need something that moves, and someone to chase.
    let error = doc
        .edit(|e| {
            let id = e.insert("Rock", None)?;
            e.node(id)?.set(Brain::KEY, Brain::new("stand"))
        })
        .unwrap_err();
    assert!(error.to_string().contains("Add a patrol"), "{error}");
    let error = doc
        .edit(|e| {
            let id = e.insert("Dog", None)?;
            e.node(id)?.set(Patrol::KEY, Patrol::default())?;
            e.node(id)?.set(Brain::KEY, Brain::new("chase 2\nstand"))
        })
        .unwrap_err();
    assert!(error.to_string().contains("choose a Target"), "{error}");
}
