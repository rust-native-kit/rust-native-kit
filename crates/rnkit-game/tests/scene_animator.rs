//! Animation states as a player sees them, without a model file or GPU.
#![cfg(all(feature = "physics2d", feature = "physics3d"))]
use rnkit_game::{prelude::*, scene::*};

fn model() -> Model3D {
    Model3D::new(AssetId::new("model.hero").unwrap())
}
/// As Studio does with the lengths of a real file.
fn seconds(mut graph: AnimatorGraph, lengths: &[f32]) -> AnimatorGraph {
    for s in &mut graph.states {
        s.seconds = lengths[usize::from(s.clip)];
        for m in &mut s.mix {
            m.seconds = lengths[usize::from(m.clip)];
        }
    }
    graph
}
fn scene(graph: &AnimatorGraph) -> (SceneDocument, NodeId) {
    let mut doc = SceneDocument::new("Hero").unwrap();
    let id = doc
        .edit(|e| {
            let id = e.insert("Hero", None)?;
            let node = e.node(id)?;
            node.set(Model3D::KEY, model())?;
            node.set(AnimatorGraph::KEY, graph)?;
            Ok(id)
        })
        .unwrap();
    (SceneDocument::parse(&doc.bytes().unwrap()).unwrap(), id)
}
fn poses(player: &ScenePlayer, id: NodeId) -> Vec<PoseLayer> {
    let mut out = Vec::new();
    player.poses(id, &mut out);
    let sum: f32 = out.iter().map(|p| p.weight).sum();
    assert!((sum - 1.).abs() < 1e-4, "{out:?}");
    out
}

#[test]
fn an_attack_fades_in_reports_its_hit_once_and_returns_at_its_end() {
    let graph = seconds(
        AnimatorGraph::new(
            [
                AnimatorState::new("Idle", 0),
                AnimatorState::new("Attack", 1).once().event(0.4, "hit"),
            ],
            [
                AnimatorTransition::any("Attack").on("attack").fade(0.1),
                AnimatorTransition::new("Attack", "Idle")
                    .after(1.)
                    .fade(0.2),
            ],
        ),
        &[2., 0.5],
    );
    let (doc, id) = scene(&graph);
    assert_eq!(
        doc.model_selections()
            .unwrap()
            .values()
            .next()
            .unwrap()
            .len(),
        2,
        "both clips are checked and packed"
    );
    for hz in [60, 120] {
        let mut player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
        let mut hits = Vec::new();
        let mut idle_again = None;
        for tick in 0..hz * 2 {
            if tick == hz / 2 || tick == hz / 2 + 3 {
                player.trigger_animation(id, "attack").unwrap();
            }
            player.step(Input::default());
            let state = player.animator(id).unwrap().state().to_owned();
            hits.extend(player.animation_events().iter().map(|e| {
                assert_eq!((e.node, &*e.name), (id, "hit"));
                tick
            }));
            if tick == hz / 2 + hz / 20 {
                // Halfway through the fade both poses are visible.
                let p = poses(&player, id);
                assert_eq!(p.len(), 2, "{p:?}");
                assert!((p[1].weight - 0.5).abs() < 0.2);
            }
            if state == "Idle" && tick > hz && idle_again.is_none() {
                idle_again = Some(tick);
            }
        }
        assert_eq!(hits.len(), 2, "{hz} Hz: the second trigger waits its turn");
        let first = f64::from(hits[0]) / f64::from(hz);
        assert!((first - 0.7).abs() < 0.03, "{hz} Hz: {first}");
        // Attack from 0.5 to 1.0, back to idle, and at once the second one.
        assert!(idle_again.is_some());
    }
}

#[test]
fn walking_and_running_keep_step_and_the_same_place_at_any_rate() {
    let graph = seconds(
        AnimatorGraph::new(
            [AnimatorState::new("Move", 0).mix("pace", &[(0., 0), (2., 1), (6., 2)])],
            [],
        ),
        &[3., 1., 0.6],
    );
    let (doc, id) = scene(&graph);
    let mut ends = Vec::new();
    for hz in [30, 60, 120] {
        let mut player = ScenePlayer::new(&doc, TickRate::new(hz)).unwrap();
        player.set_animation_value(id, "pace", 4.).unwrap();
        for _ in 0..hz * 10 {
            player.step(Input::default());
        }
        let p = poses(&player, id);
        assert_eq!([p[0].clip, p[1].clip], [1, 2]);
        assert!((p[0].weight - 0.5).abs() < 1e-5);
        // Both feet touch the ground at the same share of the clip.
        assert!((p[0].seconds / 1. - p[1].seconds / 0.6).abs() < 1e-4);
        ends.push(player.animator(id).unwrap().progress());
    }
    // A round takes 0.8 s halfway between 1.0 and 0.6.
    assert!(ends.iter().all(|e| (e - 12.5).abs() < 0.01), "{ends:?}");
}

#[test]
fn a_character_walks_jumps_and_lands_without_any_code() {
    let graph = AnimatorGraph::new(
        [
            AnimatorState::new("Stand", 0),
            AnimatorState::new("Walk", 1),
            AnimatorState::new("Air", 2),
        ],
        [
            AnimatorTransition::any("Air").below("grounded", 0.5),
            AnimatorTransition::new("Air", "Stand").above("grounded", 0.5),
            AnimatorTransition::new("Stand", "Walk").above("speed", 0.3),
            AnimatorTransition::new("Walk", "Stand").below("speed", 0.3),
        ],
    );
    for character in [Character::walker(), Character::platformer()] {
        let space = if character.mode == CharacterMode::Walker {
            BodySpace::Spatial
        } else {
            BodySpace::Planar
        };
        let mut doc = SceneDocument::new("Walk").unwrap();
        // The picture is a child, as it usually is offset from the body.
        let art = doc
            .edit(|e| {
                let floor = e.insert("Floor", None)?;
                let node = e.node(floor)?;
                node.local = LocalTransform {
                    scale: vec3(60., 1., 60.),
                    ..LocalTransform::at(vec3(0., -0.5, 0.))
                };
                node.set(Body::KEY, Body::fixed(space))?;
                let hero = e.insert("Hero", None)?;
                let node = e.node(hero)?;
                node.local = LocalTransform::at(vec3(0., 1.2, 0.));
                character.attach(node)?;
                let art = e.insert("Art", Some(hero))?;
                let node = e.node(art)?;
                node.set(Model3D::KEY, model())?;
                node.set(AnimatorGraph::KEY, &graph)?;
                Ok(art)
            })
            .unwrap();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
        let mut seen = Vec::<String>::new();
        for tick in 0..300 {
            player.step(Input {
                direction: if (90..150).contains(&tick) {
                    Vec2::X
                } else {
                    Vec2::ZERO
                },
                action: tick == 200,
                ..Input::default()
            });
            let state = player.animator(art).unwrap().state();
            if tick > 60 && seen.last().is_none_or(|s| s != state) {
                seen.push(state.into());
            }
        }
        assert_eq!(
            seen,
            ["Stand", "Walk", "Stand", "Air", "Stand"],
            "{space:?}"
        );
    }
}

#[test]
fn interrupting_a_fade_never_jumps() {
    let graph = seconds(
        AnimatorGraph::new((0..6).map(|i| AnimatorState::new(format!("S{i}"), i)), []),
        &[1.; 6],
    );
    let (doc, id) = scene(&graph);
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    let mut before = [0f32; 6];
    before[0] = 1.;
    for tick in 0..240 {
        if tick % 7 == 3 && tick < 200 {
            let next = format!("S{}", tick / 7 % 6);
            player.animator_mut(id).unwrap().play(&next, 0.3).unwrap();
        }
        player.step(Input::default());
        let mut now = [0f32; 6];
        for p in poses(&player, id) {
            now[usize::from(p.clip)] += p.weight;
        }
        for (a, b) in before.iter().zip(now) {
            // One 18th of the fade, and a little for the faintest layer.
            assert!((a - b).abs() < 0.16, "tick {tick}: {before:?} {now:?}");
        }
        before = now;
    }
    assert_eq!(poses(&player, id).len(), 1, "a finished fade costs nothing");
    assert!(player.animator_mut(id).unwrap().play("S9", 0.).is_err());
    let error = player.set_animation_value(id, "sped", 1.).unwrap_err();
    assert!(error.to_string().contains("sped"), "{error}");
}

#[test]
fn a_sprite_switches_cells_and_holds_the_last_one() {
    let mut doc = SceneDocument::new("Sheet").unwrap();
    let graph = AnimatorGraph::new(
        [
            AnimatorState::new("Run", 4).frames(4),
            AnimatorState::new("Fall", 12).frames(3).once(),
        ],
        [AnimatorTransition::new("Run", "Fall").on("fall")],
    );
    let id = doc
        .edit(|e| {
            let id = e.insert("Hero", None)?;
            let node = e.node(id)?;
            node.set(
                Sprite2D::KEY,
                Sprite2D {
                    columns: 4,
                    rows: 4,
                    fps: 10,
                    ..Sprite2D::new(AssetId::new("sprite.hero").unwrap())
                },
            )?;
            node.set(AnimatorGraph::KEY, &graph)?;
            Ok(id)
        })
        .unwrap();
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    assert_eq!(player.sprite_frame(id), Some(4));
    let mut cells = Vec::new();
    for tick in 0..90 {
        if tick == 48 {
            player.trigger_animation(id, "fall").unwrap();
        }
        player.step(Input::default());
        let cell = player.sprite_frame(id).unwrap();
        if cells.last() != Some(&cell) {
            cells.push(cell);
        }
    }
    assert_eq!(cells, [4, 5, 6, 7, 4, 5, 6, 7, 4, 12, 13, 14]);
    // A state past the sheet is refused when saving.
    let error = doc
        .edit(|e| {
            let mut bad = graph.clone();
            bad.states[1].frames = 9;
            e.node(id)?.set(AnimatorGraph::KEY, bad)
        })
        .unwrap_err();
    assert!(error.to_string().contains("last of 16 cells"), "{error}");
}

#[test]
fn a_body_part_attacks_while_the_rest_walks() {
    let mut graph = AnimatorGraph::new(
        [
            AnimatorState::new("Stand", 0),
            AnimatorState::new("Walk", 1),
        ],
        [
            AnimatorTransition::new("Stand", "Walk").above("pace", 0.1),
            AnimatorTransition::any("Stand").on("attack").fade(0.),
        ],
    )
    .part(
        "Upper",
        "Spine",
        [
            AnimatorState::empty("Free"),
            AnimatorState::new("Attack", 2).once().event(0.5, "hit"),
        ],
        [
            AnimatorTransition::new("Free", "Attack")
                .on("attack")
                .fade(0.2),
            AnimatorTransition::new("Attack", "Free")
                .after(1.)
                .fade(0.2),
        ],
    );
    graph.states[0].seconds = 1.;
    graph.states[1].seconds = 1.;
    graph.parts[0].states[1].seconds = 0.6;
    let (doc, id) = scene(&graph);
    let clips = doc.model_selections().unwrap();
    assert_eq!(
        clips.values().next().unwrap().len(),
        3,
        "an empty state needs no clip"
    );
    let mut player = ScenePlayer::new(&doc, TickRate::HZ_60).unwrap();
    player.set_animation_value(id, "pace", 1.).unwrap();
    let mut covered = Vec::new();
    let mut hits = 0;
    for tick in 0..120 {
        if tick == 30 {
            player.trigger_animation(id, "attack").unwrap();
        }
        player.step(Input::default());
        hits += player.animation_events().len();
        let mut share = 0.;
        player.part_poses(id, |bone, poses| {
            assert_eq!(bone, "Spine");
            assert!(poses.iter().all(|p| p.clip == 2));
            share = poses.iter().map(|p| p.weight).sum();
        });
        covered.push(share);
        // The rest of the body is always complete by itself.
        poses(&player, id);
        if tick == 30 {
            // One trigger reaches the body and the part.
            let animator = player.animator(id).unwrap();
            assert_eq!(animator.state(), "Stand");
            assert_eq!(animator.part("Upper").unwrap().state(), "Attack");
        }
    }
    assert_eq!(hits, 1);
    assert_eq!((covered[29], covered[119]), (0., 0.));
    assert!(covered[45] > 0.99, "{covered:?}");
    assert!(
        covered.windows(2).all(|w| (w[0] - w[1]).abs() < 0.1),
        "no jumps"
    );
    assert_eq!(player.animator(id).unwrap().state(), "Walk");
    let animator = &mut *player.animator_mut(id).unwrap();
    animator.play_part("Upper", "Attack", 0.).unwrap();
    assert!(animator.play_part("Lower", "Attack", 0.).is_err());

    let part = |bone: &str, state: AnimatorState| {
        let graph = AnimatorGraph::new([AnimatorState::new("Stand", 0)], []);
        graph.part("Upper", bone, [state], []).validate()
    };
    assert!(part("", AnimatorState::empty("Free")).is_err());
    part("Spine", AnimatorState::empty("Free")).unwrap();
    let whole = AnimatorGraph::new([AnimatorState::empty("Free")], []);
    assert!(whole.validate().unwrap_err().contains("body part"));
}
