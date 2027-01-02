//! Verify public character authoring and fixed-tick gameplay without graphics.
use rnkit_game::{prelude::*, scene::*};

fn add_character(e: &mut Edit, c: Character, at: Vec3) -> SceneResult<NodeId> {
    let id = e.insert("Player", None)?;
    let n = e.node(id)?;
    n.local.translation = at;
    c.attach(n)?;
    Ok(id)
}

#[test]
fn missing_backend_names_the_feature_before_the_first_tick() -> SceneResult<()> {
    for (c, feature, enabled) in [
        (
            Character::platformer(),
            "physics2d",
            cfg!(feature = "physics2d"),
        ),
        (
            Character::walker(),
            "physics3d",
            cfg!(feature = "physics3d"),
        ),
    ] {
        let mut doc = SceneDocument::new("Character")?;
        let id = doc.edit(|e| add_character(e, c, Vec3::ZERO))?;
        let result = ScenePlayer::new(&doc, TickRate::HZ_60);
        if enabled {
            let p = result?;
            assert_eq!(p.character(id).unwrap().settings(), &c);
            assert_eq!(p.physics_stats().unwrap().characters, 1);
            assert!(p.omitted_components().is_empty());
        } else {
            assert!(
                matches!(result,Err(SceneError::Component(node,why)) if node==id && why.contains(feature))
            );
        }
    }
    Ok(())
}

#[cfg(any(feature = "physics2d", feature = "physics3d"))]
mod play {
    use super::*;

    struct TouchScene(ScenePlayer);
    impl GameScene for TouchScene {
        type Command = ();
        type Event = ();
        fn update(&mut self, ctx: &mut GameContext<Self>) {
            self.0.step_context(ctx);
        }
    }

    #[test]
    fn one_script_drives_the_same_two_finger_jump_on_portrait_and_landscape()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"{"version":1,"hz":60,"repeat":true,"steps":[
            {"ticks":3},
            {"ticks":5,"pointers":[{"id":1,"phase":"down","at":[125,-74]}]},
            {"ticks":8,"pointers":[
                {"id":2,"phase":"down","at":[-50,-50]},
                {"id":2,"phase":"up","at":[-50,-50]}]},
            {"ticks":1,"pointers":[{"id":1,"phase":"up","at":[125,-74]}]}
        ]}"#;
        let input = InputScript::parse(source.as_bytes())?;
        for character in characters() {
            let mut doc = SceneDocument::new("Touch")?;
            let id = doc.edit(|e| {
                let id = e.add_player_and_floor(character.space(), Vec3::ZERO)?;
                e.add_touch_controls(id)?;
                Ok(id)
            })?;
            let mut reference = None;
            for (size, insets) in [
                (
                    vec2(390., 844.),
                    Insets {
                        top: 47.,
                        bottom: 34.,
                        ..Default::default()
                    },
                ),
                (
                    vec2(844., 390.),
                    Insets {
                        left: 47.,
                        right: 47.,
                        bottom: 21.,
                        ..Default::default()
                    },
                ),
            ] {
                let player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
                let start = position(&player, id);
                let mut game = SceneTest::with_viewport(TouchScene(player), size, insets)?;
                for invalid in [
                    source.replace("125,", "2000,"),
                    source.replace(":60,", ":120,"),
                ] {
                    let bad = InputScript::parse(invalid.as_bytes())?;
                    assert!(
                        game.play_input_with(&bad, |_, _| panic!(
                            "invalid scripts must not reach the observer"
                        ))
                        .is_err()
                    );
                    assert_eq!(game.ticks(), 0);
                    assert_eq!(position(&game.scene().0, id), start);
                }
                let r = game.play_input(&input)?;
                assert_eq!((r.ticks, r.pointers, game.ticks()), (17, 4, 17));
                let p = &game.scene().0;
                let end = position(p, id);
                assert!(end.x > start.x + 0.1);
                assert_eq!(state(p, id).last_jump, Some(9));
                assert!(!state(p, id).grounded);
                assert!(p.ui().movement().is_none());
                if let Some(old) = reference {
                    assert_eq!(end, old);
                }
                reference = Some(end);
                game.advance_ticks(60, Input::default());
                assert!(state(&game.scene().0, id).grounded);
                let mut visits = 0;
                let mut jumped = Vec::new();
                let again = game.play_input_with(&input, |tick, scene| {
                    visits += 1;
                    assert_eq!(tick, 77 + visits);
                    assert_eq!(scene.0.ticks(), tick);
                    if state(&scene.0, id).jumped {
                        jumped.push(tick);
                    }
                })?;
                assert_eq!(again, r);
                assert_eq!(visits, 17);
                assert_eq!(jumped, vec![86]);
            }
        }
        Ok(())
    }

    #[test]
    fn phone_stick_and_jump_share_a_tick_and_release_on_rotation_and_pause() -> SceneResult<()> {
        for c in characters() {
            let mut doc = SceneDocument::new("Phone")?;
            let (id, stick) = doc.edit(|e| {
                let id = e.add_player_and_floor(c.space(), Vec3::ZERO)?;
                Ok((id, e.add_touch_controls(id)?))
            })?;
            let player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
            let jump = player.button("Jump")?;
            let mut session = SceneRunner::new(TouchScene(player)).session();
            let event = |id, phase, position| PointerEvent {
                id,
                phase,
                position,
            };
            for (size, insets) in [
                (
                    vec2(240., 420.),
                    Insets {
                        left: 10.,
                        right: 10.,
                        bottom: 14.,
                        top: 8.,
                    },
                ),
                (
                    vec2(390., 844.),
                    Insets {
                        left: 0.,
                        right: 0.,
                        bottom: 34.,
                        top: 47.,
                    },
                ),
                (
                    vec2(844., 390.),
                    Insets {
                        left: 47.,
                        right: 47.,
                        bottom: 21.,
                        top: 0.,
                    },
                ),
            ] {
                assert!(session.game.viewport(size, insets));
                session.step(Input::default());
                let player = &session.game.scene.0;
                let hud = Hud::new(size, insets, 1.).unwrap();
                assert_eq!(player.ui().movement(), None);
                let views = player.ui().views().collect::<Vec<_>>();
                assert_eq!(
                    views.len(),
                    if c.mode == CharacterMode::Walker {
                        2
                    } else {
                        3
                    }
                );
                for (i, v) in views.iter().enumerate() {
                    assert_eq!(v.rect, v.visible_rect);
                    assert!(
                        v.rect.min.cmpge(hud.safe.min).all()
                            && v.rect.max.cmple(hud.safe.max).all()
                    );
                    assert!(v.rect.size().min_element() >= 44.);
                    for b in &views[..i] {
                        assert!(
                            (v.rect.max.min(b.rect.max) - v.rect.min.max(b.rect.min)).min_element()
                                <= 0.,
                            "overlap on {size:?}"
                        );
                    }
                }
                let point = |id| views.iter().find(|v| v.id == id).unwrap().rect.center();
                let thumb = point(stick.0) + Vec2::X * 53.;
                let fire = point(jump);
                let start = position(player, id).x;
                session.game.pointer(event(11, Contact::Down, thumb));
                session.game.pointer(event(22, Contact::Down, fire));
                session.game.pointer(event(22, Contact::Up, fire));
                session.step(Input::default());
                let player = &session.game.scene.0;
                assert!(player.ui().clicked(jump));
                assert!(state(player, id).jumped && state(player, id).velocity.x > 0.);
                assert!(!state(player, id).dashed);
                for _ in 0..10 {
                    session.step(Input::default());
                }
                let player = &session.game.scene.0;
                assert!(!state(player, id).jumped && position(player, id).x > start + 0.1);
                assert!(player.ui().captured(11));
                assert!(
                    session
                        .game
                        .viewport(vec2(size.y, size.x), Insets::default())
                );
                session.step(Input::default());
                assert_eq!(session.game.scene.0.ui().movement(), None);
                for _ in 0..55 {
                    session.step(Input::default());
                }
                let player = &session.game.scene.0;
                assert!(state(player, id).grounded);
                assert!(state(player, id).velocity.x.abs() < 0.01);
                let point = player
                    .ui()
                    .views()
                    .find(|v| v.id == stick.0)
                    .unwrap()
                    .rect
                    .center();
                session
                    .game
                    .pointer(event(4, Contact::Down, point + Vec2::X * 30.));
                session.step(Input::default());
                assert!(session.game.scene.0.ui().captured(4));
                session.pause(true);
                session.pause(false);
                session.step(Input::default());
                assert_eq!(session.game.scene.0.ui().movement(), None);
            }
        }
        Ok(())
    }

    #[test]
    fn one_tick_retains_short_hud_press_but_reset_flushes_pending_edges() -> SceneResult<()> {
        for c in characters() {
            let mut doc = SceneDocument::new("Inputs")?;
            let id = doc.edit(|e| {
                let id = e.add_player_and_floor(c.space(), Vec3::ZERO)?;
                e.add_touch_controls(id)?;
                Ok(id)
            })?;
            let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
            let hud = Hud::new(vec2(430., 320.), Insets::default(), 1.);
            let jump = p.button("Jump")?;
            p.step(Input::default());
            let point = p
                .begin_ui(hud, false)
                .views()
                .find(|v| v.id == jump)
                .unwrap()
                .rect
                .center();
            for reset in [true, false] {
                for phase in [Contact::Down, Contact::Up] {
                    p.begin_ui(hud, false).pointer(PointerEvent {
                        id: 1,
                        phase,
                        position: point,
                    });
                }
                let _ = p.begin_ui(hud, reset);
                p.step(Input::default());
                assert_eq!(state(&p, id).jumped, !reset);
                assert_eq!(p.ui().clicked(jump), !reset);
                p.step(Input::default());
                assert!(!state(&p, id).jumped && !p.ui().clicked(jump));
            }
        }
        Ok(())
    }

    fn add(e: &mut Edit, at: Vec3, size: Vec3, b: Body) -> SceneResult<NodeId> {
        let id = e.insert("Obstacle", None)?;
        let n = e.node(id)?;
        n.local.translation = at;
        n.set(
            Body::KEY,
            Body {
                shape: BodyShape::Box,
                size,
                ..b
            },
        )?;
        Ok(id)
    }
    fn grounded(c: Character) -> SceneResult<(SceneDocument, NodeId, NodeId)> {
        let mut doc = SceneDocument::new("Stage")?;
        let (id, floor) = doc.edit(|e| {
            let floor = add(
                e,
                -Vec3::Y * 0.5,
                vec3(30., 1., 30.),
                Body::fixed(c.space()),
            )?;
            let id = add_character(e, c, Vec3::Y * c.body().size.y * 0.5)?;
            Ok((id, floor))
        })?;
        Ok((doc, id, floor))
    }
    fn position(p: &ScenePlayer, id: NodeId) -> Vec3 {
        p.node(id).unwrap().world.transform_point3(Vec3::ZERO)
    }
    fn state(p: &ScenePlayer, id: NodeId) -> CharacterState {
        p.character(id).unwrap().state()
    }
    fn direction(direction: Vec2) -> Input {
        Input {
            direction,
            ..Default::default()
        }
    }
    fn jump() -> Input {
        Input {
            action: true,
            ..Default::default()
        }
    }
    fn characters() -> impl Iterator<Item = Character> {
        [Character::platformer(), Character::walker()]
            .into_iter()
            .filter(|c| match c.space() {
                BodySpace::Planar => cfg!(feature = "physics2d"),
                BodySpace::Spatial => cfg!(feature = "physics3d"),
            })
    }
    #[test]
    fn first_tick_floor_then_a_single_jump_and_landing_at_both_rates() -> SceneResult<()> {
        for c in characters() {
            let (doc, id, _) = grounded(c)?;
            for rate in [TickRate::HZ_60, TickRate::HZ_120] {
                let mut p = ScenePlayer::new(&doc, rate)?;
                let start = position(&p, id);
                p.step(Input::default());
                let s = state(&p, id);
                assert!(
                    s.grounded && s.landed,
                    "initial {rate:?} {:?} {s:?} {:?}",
                    c.mode,
                    position(&p, id)
                );
                assert_eq!(p.camera_target(c.space()), Some(id));
                p.step(jump());
                assert!(state(&p, id).jumped && !state(&p, id).grounded);
                let mut peak = 0f32;
                for _ in 0..rate.hz() {
                    p.step(Input::default());
                    assert!(!state(&p, id).jumped);
                    peak = peak.max(position(&p, id).y - start.y);
                }
                let end = state(&p, id);
                assert!(end.grounded, "{end:?}");
                assert_eq!(end.last_jump, Some(2));
                assert!(end.last_land.unwrap() > 2);
                assert!(
                    (peak - c.jump_height).abs() < 0.085,
                    "{peak} expected {} at {rate:?}",
                    c.jump_height
                );
                assert!(
                    (position(&p, id) - start).length() < 0.015,
                    "{:?} {start:?}",
                    position(&p, id)
                );
            }
        }
        Ok(())
    }

    #[test]
    fn sensors_report_contacts_and_masks_let_the_actor_through_until_the_wall() -> SceneResult<()> {
        for c in characters() {
            let (mut doc, id, _) = grounded(c)?;
            let sensor = doc.edit(|e| {
                let block = Body::fixed(c.space());
                let tall = vec3(0.2, 5., 2.);
                let sensor = add(
                    e,
                    vec3(1., 1., 0.),
                    tall,
                    Body {
                        sensor: true,
                        ..block
                    },
                )?;
                add(e, vec3(2., 1., 0.), tall, Body { mask: 2, ..block })?;
                add(e, vec3(3., 1., 0.), tall, block)?;
                Ok(sensor)
            })?;
            let mut p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
            for _ in 0..150 {
                p.step(direction(Vec2::X));
            }
            let end = position(&p, id);
            let status = state(&p, id);
            assert!(status.grounded && status.wall, "{end:?} {status:?}");
            assert!((2.49..2.6).contains(&end.x), "{end:?}");
            let (_, event) = p.last_collision(sensor).expect("trigger contact");
            assert!(event.sensor && !event.started);
            assert_eq!(event.other(sensor), Some(id));
            assert_eq!(p.physics_stats().unwrap().invalid, 0);
        }
        Ok(())
    }

    #[cfg(feature = "physics2d")]
    #[test]
    fn top_down_has_normalized_diagonals_and_a_camera_interpolated_once() -> SceneResult<()> {
        let c = Character {
            camera_lag: 0.,
            acceleration: 1000.,
            ..Character::top_down()
        };
        let mut doc = SceneDocument::new("Map")?;
        let id = doc.edit(|e| add_character(e, c, vec3(4., 1., 8.)))?;
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        let base = SceneCamera::Planar {
            center: Vec2::splat(-9.),
            points_per_unit: 73.,
        };
        let pos = |p: &ScenePlayer| match p.follow_camera(base) {
            SceneCamera::Planar {
                center,
                points_per_unit,
            } => {
                assert_eq!(points_per_unit, 73.);
                center
            }
            _ => panic!("wrong dimension"),
        };
        assert_eq!(pos(&p), Vec2::splat(-9.));
        let mut from = Vec2::ZERO;
        for _ in 0..60 {
            from = position(&p, id).truncate();
            p.step(direction(Vec2::ONE));
        }
        let v = position(&p, id);
        assert_eq!(v.z, 8.);
        let delta = v.truncate() - vec2(4., 1.);
        assert!(
            (delta.length() - c.speed).abs() < 1e-4 && delta.x > 0. && delta.y < 0.,
            "{delta:?}"
        );
        let to = v.truncate();
        for t in [1., 0., 0.5, 0.5, 0.9] {
            p.interpolate(t);
            assert!(pos(&p).distance(from.lerp(to, t)) < 1e-4);
            assert!(pos(&p).distance(position(&p, id).truncate()) < 1e-4);
            let point = p
                .follow_camera(base)
                .lens(vec2(640., 360.))
                .unwrap()
                .project(position(&p, id))
                .unwrap();
            assert!(point.distance(vec2(320., 180.)) < 0.01);
        }
        assert!(p.camera_target(BodySpace::Spatial).is_none());
        Ok(())
    }

    #[cfg(feature = "physics2d")]
    #[test]
    fn rides_kinematic_support_and_dashes_without_falling_through_it() -> SceneResult<()> {
        let c = Character::platformer();
        let (mut doc, id, floor) = grounded(c)?;
        doc.edit(|e| {
            let n = e.node(floor)?;
            n.set(
                Body::KEY,
                Body::kinematic(BodySpace::Planar).with_box(vec3(8., 1., 1.)),
            )?;
            Ok(())
        })?;
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
        p.step(Input::default());
        for _ in 0..60 {
            p.move_by(floor, Vec3::X * 0.025)?;
            p.step(Input::default());
            assert!(state(&p, id).grounded);
        }
        let start = position(&p, id);
        assert!((start.x - 1.5).abs() < 0.002, "{start:?}");
        p.step(Input {
            secondary: true,
            ..Default::default()
        });
        assert!(state(&p, id).dashed);
        assert_eq!(p.body(floor).unwrap().geometry().size.x, 8.);
        for _ in 0..15 {
            p.step(Input::default());
            assert!(!state(&p, id).dashed);
        }
        assert!(position(&p, id).x - start.x > 1.55);
        assert!(state(&p, id).grounded);
        for _ in 0..90 {
            p.step(direction(Vec2::X));
        }
        assert!(position(&p, id).x > 6.);
        assert!(!state(&p, id).grounded);
        Ok(())
    }

    #[test]
    fn scripted_commands_are_one_tick_only_and_ignore_local_input() -> SceneResult<()> {
        for c in characters() {
            let (doc, id, floor) = grounded(c.scripted())?;
            let mut p = ScenePlayer::new(&doc, TickRate::HZ_120)?;
            for _ in 0..12 {
                p.step(direction(Vec2::NEG_X));
            }
            assert!(position(&p, id).x.abs() < 0.001);
            p.queue_character(id, direction(Vec2::NEG_X))?;
            p.queue_character(id, direction(Vec2::X))?;
            assert!(p.queue_character(floor, jump()).is_err());
            assert!(p.queue_character(id, direction(Vec2::NAN)).is_err());
            p.step(jump());
            assert!(!state(&p, id).jumped);
            assert!(state(&p, id).velocity.x > 0.);
            p.step(direction(Vec2::X));
            assert!(
                state(&p, id).velocity.x.abs() < 0.003,
                "{:?}",
                state(&p, id)
            );
            p.queue_character(id, jump())?;
            p.step(Input::default());
            assert!(state(&p, id).jumped);
            assert_eq!(p.camera_target(c.space()), None);
        }
        Ok(())
    }

    #[cfg(feature = "physics3d")]
    #[test]
    fn camera_retracts_at_solid_wall_only_and_smoothly_returns() -> SceneResult<()> {
        let c = Character {
            camera_pitch: 0.,
            ..Character::walker()
        };
        let (mut doc, id, _) = grounded(c)?;
        let behind = doc.edit(|e| {
            let block = Body::fixed(c.space());
            for (z, b) in [
                (
                    0.6,
                    Body {
                        sensor: true,
                        ..block
                    },
                ),
                (1., Body { mask: 4, ..block }),
            ] {
                add(e, vec3(0., 2., z), vec3(5., 4., 0.1), b)?;
            }
            add(e, vec3(0., 2., 2.), vec3(5., 4., 0.1), block)
        })?;
        let mut p = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        let base = SceneCamera::Spatial {
            pose: rnkit_game::render::CameraPose {
                eye: Vec3::X,
                target: Vec3::ZERO,
            },
            fov_y: 0.7,
        };
        let distance = |p: &ScenePlayer| match p.follow_camera(base) {
            SceneCamera::Spatial { pose, fov_y } => {
                assert_eq!(fov_y, 0.7);
                pose.eye.distance(pose.target)
            }
            _ => unreachable!(),
        };
        p.step(Input::default());
        let close = distance(&p);
        assert!((1.7..1.9).contains(&close), "{close}");
        p.move_by(behind, Vec3::X * 20.)?;
        p.step(Input::default());
        assert!(distance(&p) > close && distance(&p) < 3.);
        for _ in 0..80 {
            p.step(direction(Vec2::NEG_Y));
        }
        assert!((distance(&p) - c.camera_distance).abs() < 0.001);
        assert!(position(&p, id).z < -5.);
        p.move_by(behind, vec3(-20., 0., position(&p, id).z))?;
        p.step(Input::default());
        assert!(distance(&p) < 2., "{}", distance(&p));
        Ok(())
    }
}

#[cfg(feature = "physics2d")]
#[test]
fn tile_and_rectangle_starters_match_during_the_walk_and_jump() -> SceneResult<()> {
    let player = |tiles: bool, rate| -> SceneResult<_> {
        let mut doc = SceneDocument::new("Studio starter")?;
        let id = doc.edit(|edit| {
            if tiles {
                edit.add_player_on_tiles(Vec3::ZERO)
            } else {
                edit.add_player_and_floor(BodySpace::Planar, Vec3::ZERO)
            }
        })?;
        let scene = ScenePlayer::new(&doc, rate)?;
        assert_eq!(scene.tile_stats().boxes, usize::from(tiles));
        assert_eq!(scene.tile_stats().tiles, if tiles { 28 } else { 0 });
        Ok((scene, id))
    };
    for rate in [TickRate::HZ_60, TickRate::HZ_120] {
        let (mut tiled, a) = player(true, rate)?;
        let (mut flat, b) = player(false, rate)?;
        for i in 0..(rate.hz() * 2) {
            let input = Input {
                direction: if i < rate.hz() / 2 {
                    Vec2::X
                } else {
                    Vec2::ZERO
                },
                action: i == rate.hz() / 4,
                ..Default::default()
            };
            tiled.step(input);
            flat.step(input);
            let state = tiled.character(a).unwrap().state();
            let reference = flat.character(b).unwrap().state();
            assert_eq!(
                (state.grounded, state.last_jump, state.last_land),
                (reference.grounded, reference.last_jump, reference.last_land),
                "{rate:?} tick {i}"
            );
            let position = tiled.local(a)?.translation;
            let expected = flat.local(b)?.translation;
            assert!(
                position.distance(expected) < 0.001,
                "{rate:?} tick {i}: {position:?} vs {expected:?}"
            );
        }
        let final_state = tiled.character(a).unwrap().state();
        assert!(
            final_state.grounded
                && final_state.last_jump.is_some()
                && final_state.last_land > final_state.last_jump
        );
    }
    Ok(())
}

/// The mouse turns the view, and forward is where it looks.
#[cfg(feature = "physics3d")]
#[test]
fn a_first_person_character_walks_where_it_looks() -> SceneResult<()> {
    use rnkit_game::scene::{CharacterView, SceneCamera};
    for view in [CharacterView::FirstPerson, CharacterView::Orbit] {
        let mut doc = SceneDocument::new("Eyes")?;
        let hero = doc.edit(|e| {
            let hero = e.insert("Hero", None)?;
            let rules = Character {
                view,
                ..Character::first_person()
            };
            e.node(hero)?.local.translation.y = 0.9;
            let shape = Primitive::new(Shape::Cylinder, [90; 3]);
            e.node(hero)?.set(Primitive::KEY, shape)?;
            rules.attach(e.node(hero)?)?;
            let floor = e.insert("Floor", None)?;
            let node = e.node(floor)?;
            node.local.translation.y = -0.5;
            node.local.scale = vec3(40., 1., 40.);
            node.set(Body::KEY, Body::fixed(BodySpace::Spatial))?;
            Ok(hero)
        })?;
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_60)?;
        let forward = Input {
            direction: -Vec2::Y,
            ..Input::default()
        };
        // A quarter turn to the right.
        player.look(vec2(90. / 0.15, 0.));
        player.step(forward);
        player.look(Vec2::ZERO);
        for _ in 0..60 {
            player.step(forward);
        }
        let at = player.node(hero).unwrap().world.w_axis;
        assert!(at.x > 3. && at.z.abs() < 0.05, "{view:?} {at}");
        let base = SceneCamera::Spatial {
            pose: rnkit_game::render::CameraPose {
                eye: Vec3::Z,
                target: Vec3::ZERO,
            },
            fov_y: 1.,
        };
        let SceneCamera::Spatial { pose, .. } = player.follow_camera(base) else {
            panic!("a 3D camera");
        };
        let ahead = (pose.target - pose.eye).normalize();
        assert!(ahead.x > 0.99, "{view:?} {ahead}");
        let first = view == CharacterView::FirstPerson;
        assert_eq!((pose.eye.x - at.x).abs() < 0.2, first);
        assert_eq!(player.node(hero).unwrap().primitive.is_none(), first);
        assert_eq!(player.captures_cursor(), first);
        // Nobody looks around during a conversation.
        player.hold_character(true);
        assert!(!player.captures_cursor());
    }
    Ok(())
}
