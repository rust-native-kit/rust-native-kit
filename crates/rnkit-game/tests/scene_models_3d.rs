//! Exercise the actual Bevy GLB loader, world instancing and animation
//! schedules. This test needs no GPU, desktop event loop or asset plug-in mock.
#![cfg(all(feature = "window", feature = "3d"))]

#[path = "../../rnkit-game-assets/tests/fixtures/crystal.rs"]
mod crystal;
use rnkit_game::{
    GameContext, GameScene, Input, SceneRunner, Session, TickRate, assets,
    bevy::{
        animation::{AnimationPlugin, AnimationTargetId},
        asset::AssetPlugin,
        gltf::GltfPlugin,
        mesh::MeshPlugin,
        prelude::*,
        world_serialization::WorldSerializationPlugin,
    },
    render::CameraPose,
    scene::{
        self, Model3D, ModelPlayback, NodeId, RenderNode, SceneCamera, SceneDocument, ScenePlayer,
        SceneSource,
    },
    streaming::{self, ModelLibrary, ModelProject},
};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

struct Level {
    root: PathBuf,
    player: ScenePlayer,
    revision: u64,
    spatial: bool,
}
impl GameScene for Level {
    type Command = String;
    type Event = ();
    fn update(&mut self, _: &mut GameContext<Self>) {}
}
impl SceneSource for Level {
    fn scene_camera(&self) -> SceneCamera {
        if self.spatial {
            SceneCamera::Spatial {
                pose: CameraPose {
                    eye: Vec3::Z * 8.,
                    target: Vec3::ZERO,
                },
                fov_y: 1.,
            }
        } else {
            SceneCamera::Planar {
                center: Vec2::ZERO,
                points_per_unit: 120.,
            }
        }
    }
    fn scene_nodes(&self) -> &[RenderNode] {
        self.player.nodes()
    }
    fn scene_player(&self) -> Option<&ScenePlayer> {
        Some(&self.player)
    }
}

type Run = Session<SceneRunner<Level>>;

struct Fixture {
    dir: tempfile::TempDir,
    app: App,
    ids: [NodeId; 2],
}
impl Fixture {
    fn project() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_owned();
        fs::write(root.join("stone.glb"), crystal::glb()).unwrap();
        fs::write(
            root.join("assets.json"),
            r#"{"version":1,"assets":[{"id":"stone","kind":"glb","source":"stone.glb"}]}"#,
        )
        .unwrap();
        let model = Model3D::from_info(
            "stone".parse().unwrap(),
            &assets::inspect_glb(&crystal::glb()).unwrap(),
        )
        .unwrap();
        let mut doc = SceneDocument::new("Jade").unwrap();
        let ids = doc
            .edit(|e| {
                let parent = e.insert("Frame", None)?;
                e.node(parent)?.local.scale = Vec3::new(1.5, 1., 1.);
                let a = e.insert("Left", Some(parent))?;
                let b = e.insert("Right", None)?;
                for (id, x) in [(a, -2.), (b, 2.)] {
                    let node = e.node(id)?;
                    node.local.translation.x = x;
                    node.set(Model3D::KEY, &model)?;
                    node.set(scene::Primitive::KEY, scene::Primitive::default())?;
                }
                Ok([a, b])
            })
            .unwrap();
        let mut player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
        player
            .play_model(ids[1], 1, ModelPlayback::PingPong)
            .unwrap();
        let level = Level {
            root,
            player,
            spatial: true,
            revision: 1,
        };
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            WorldSerializationPlugin,
            MeshPlugin,
            ImagePlugin::default(),
            AnimationPlugin,
            GltfPlugin::default(),
        ))
        .init_asset::<StandardMaterial>()
        .insert_resource(SceneRunner::new(level).session());
        streaming::project_models::<Level>(
            &mut app,
            |g| ModelProject::new(&g.player, &g.root, "assets.json").revision(g.revision),
            Some(|message| message),
        )
        .unwrap();
        scene::install_scene_renderer::<Level>(&mut app);
        app.finish();
        app.cleanup();
        let mut result = Self { dir, app, ids };
        result.wait();
        result
    }
    fn wait(&mut self) {
        let start = Instant::now();
        for i in 0..10000 {
            self.app.update();
            let bank = self.bank();
            if !bank.is_loading() {
                for _ in 0..5 {
                    self.app.update();
                }
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "loading did not settle after {i} updates"
            );
            std::thread::yield_now();
        }
        panic!("GLB loading did not finish");
    }
    fn bank(&self) -> &ModelLibrary {
        self.app.world().resource::<ModelLibrary>()
    }
    fn edit(&mut self, f: impl FnOnce(&mut Level)) {
        f(&mut self.app.world_mut().resource_mut::<Run>().game.scene);
    }
    fn poses(&mut self) -> Vec<(Entity, Vec3, Vec3)> {
        let world = self.app.world_mut();
        let mut query=world.query_filtered::<(Entity,&Name,&Transform,&GlobalTransform),With<AnimationTargetId>>();
        let mut poses = query
            .iter(world)
            .filter(|(_, name, _, _)| name.as_str() == "Crystal")
            .map(|(e, _, t, g)| (e, t.translation, g.translation()))
            .collect::<Vec<_>>();
        poses.sort_by(|a, b| a.2.x.total_cmp(&b.2.x));
        poses
    }
    fn count<T: Component>(&mut self) -> usize {
        let world = self.app.world_mut();
        world
            .query_filtered::<Entity, With<T>>()
            .iter(world)
            .count()
    }
}

#[test]
fn instances_share_assets_but_follow_their_own_clips_and_fixed_time() {
    let mut f = Fixture::project();
    assert_eq!(f.bank().last_error(), None);
    assert_eq!(f.bank().usage().files, 1);
    assert_eq!(f.count::<WorldAssetRoot>(), 2);
    // The fallback boxes should not also be drawn in 3D.
    assert_eq!(f.count::<Mesh3d>(), 2);
    assert_eq!(f.app.world().resource::<Assets<AnimationGraph>>().len(), 1);
    let first = f.poses();
    assert_eq!(first.len(), 2);
    f.edit(|g| {
        for _ in 0..60 {
            g.player.step(Input::default());
        }
    });
    f.app.update();
    let poses = f.poses();
    assert!(poses[0].1.abs_diff_eq(Vec3::Y * 0.625, 0.001), "{poses:?}");
    assert!(poses[1].1.abs_diff_eq(Vec3::X * 0.625, 0.001), "{poses:?}");
    assert!(poses[0].2.abs_diff_eq(Vec3::new(-3., 0.625, 0.), 0.001));
    for _ in 0..20 {
        f.app.update();
    }
    assert_eq!(poses, f.poses());
    f.edit(|g| g.player.step(Input::default()));
    f.app.update();
    assert!((f.poses()[0].1.y - 1.25 * 61. / 120.).abs() < 0.001);
    let a = f.ids[0];
    f.edit(|g| g.player.play_model(a, 1, ModelPlayback::Once).unwrap());
    f.app.update();
    let swapped = f.poses();
    assert_eq!(swapped[0].0, first[0].0);
    assert!(swapped[0].1.abs_diff_eq(Vec3::ZERO, 0.001));
    f.edit(|g| g.player.play_model(a, 0, ModelPlayback::Still).unwrap());
    f.app.update();
    assert!(f.poses()[0].1.abs_diff_eq(Vec3::ZERO, 0.001));
}

#[test]
fn failed_reimport_keeps_the_last_file_then_recovers_and_releases_assets() {
    let mut f = Fixture::project();
    let old = f.poses();
    let revision = f.bank().revision();
    let path = f.dir.path().join("stone.glb");
    fs::write(&path, b"glTF").unwrap();
    f.edit(|g| g.revision += 1);
    f.wait();
    assert!(f.bank().last_error().unwrap().contains("stone.glb"));
    assert_eq!(f.bank().revision(), revision);
    assert_eq!(f.poses(), old);
    fs::write(&path, crystal::glb()).unwrap();
    f.edit(|g| g.revision += 1);
    f.wait();
    assert_eq!(f.bank().last_error(), None);
    assert!(f.bank().revision() > revision);
    assert_ne!(f.poses()[0].0, old[0].0);
    f.edit(|g| g.spatial = false);
    f.wait();
    assert_eq!(f.count::<Mesh3d>(), 0);
    assert_eq!(f.count::<AnimationPlayer>(), 0);
    assert_eq!(f.bank().usage().files, 1);
    f.edit(|g| g.spatial = true);
    f.wait();
    assert_eq!(f.count::<Mesh3d>(), 2);
    f.edit(|g| {
        g.player =
            ScenePlayer::new(&SceneDocument::new("Empty").unwrap(), TickRate::HZ_120).unwrap()
    });
    f.wait();
    assert_eq!(f.bank().usage().files, 0);
    assert_eq!(f.count::<WorldAssetRoot>(), 0);
    assert_eq!(f.count::<AnimationPlayer>(), 0);
    for _ in 0..8 {
        f.app.update();
    }
    assert_eq!(f.app.world().resource::<Assets<AnimationGraph>>().len(), 0);
    assert_eq!(f.app.world().resource::<Assets<AnimationClip>>().len(), 0);
    assert_eq!(f.app.world().resource::<Assets<WorldAsset>>().len(), 0);
    assert_eq!(f.app.world().resource::<Assets<Mesh>>().len(), 0);
}

#[path = "support/resident.rs"]
mod resident;

fn swap_level(f: &mut Fixture, alternate: &mut ScenePlayer) {
    f.edit(|g| std::mem::swap(&mut g.player, alternate));
}

fn assert_released(f: &mut Fixture) {
    f.wait();
    for _ in 0..8 {
        f.app.update();
    }
    assert_eq!(f.bank().last_error(), None);
    assert_eq!(f.bank().usage().files, 0);
    assert_eq!(f.count::<WorldAssetRoot>(), 0);
    assert_eq!(f.count::<AnimationPlayer>(), 0);
    assert_eq!(f.count::<Mesh3d>(), 0);
    let world = f.app.world();
    assert_eq!(world.resource::<Assets<AnimationGraph>>().len(), 0);
    assert_eq!(world.resource::<Assets<AnimationClip>>().len(), 0);
    assert_eq!(world.resource::<Assets<WorldAsset>>().len(), 0);
    assert_eq!(world.resource::<Assets<Mesh>>().len(), 0);
    assert_eq!(world.resource::<Assets<StandardMaterial>>().len(), 0);
}

#[test]
fn pending_load_cannot_publish_over_a_more_recent_empty_scene() {
    let mut f = Fixture::project();
    let mut empty =
        ScenePlayer::new(&SceneDocument::new("Empty").unwrap(), TickRate::HZ_120).unwrap();
    swap_level(&mut f, &mut empty);
    assert_released(&mut f);
    for updates in 1..=8 {
        swap_level(&mut f, &mut empty);
        for _ in 0..updates {
            f.app.update();
        }
        swap_level(&mut f, &mut empty);
        assert_released(&mut f);
    }
    swap_level(&mut f, &mut empty);
    f.wait();
    assert_eq!(f.poses().len(), 2);
}

#[test]
#[ignore = "500 GLB load/unload cycles, run with --test-threads=1"]
fn release_animated_models_500_times() {
    let mut f = Fixture::project();
    let mut empty =
        ScenePlayer::new(&SceneDocument::new("Empty").unwrap(), TickRate::HZ_120).unwrap();
    let cycles = if std::env::var_os("RNKIT_LONG_TEST").is_some() {
        10_000usize
    } else {
        500
    };
    for i in 1..=cycles + 20 {
        if i > 1 {
            swap_level(&mut f, &mut empty);
            f.wait();
        }
        assert_eq!(f.bank().last_error(), None);
        assert_eq!(f.bank().usage().files, 1);
        assert_eq!(f.count::<Mesh3d>(), 2);
        assert_eq!(f.poses().len(), 2);
        assert_eq!(f.app.world().resource::<Assets<AnimationGraph>>().len(), 1);
        swap_level(&mut f, &mut empty);
        assert_released(&mut f);
        if i >= 20 && (i - 20).is_multiple_of(cycles / 5) {
            resident::sample("GLB_RELEASE", i - 20);
        }
    }
}
