//! Measure the SDK's retained presenter independently of a graphics driver.
use super::*;
use rnkit_game::bevy::prelude::{
    App, Assets, Entity, Mesh, Mesh3d, MeshMaterial3d, Projection, StandardMaterial,
    TransformPlugin, With,
};

struct View {
    player: ScenePlayer,
    camera: SceneCamera,
}
impl GameScene for View {
    type Command = ();
    type Event = ();
    fn update(&mut self, _: &mut GameContext<Self>) {}
}
impl SceneSource for View {
    fn scene_camera(&self) -> SceneCamera {
        self.camera
    }
    fn scene_nodes(&self) -> &[RenderNode] {
        self.player.nodes()
    }
    fn scene_player(&self) -> Option<&ScenePlayer> {
        Some(&self.player)
    }
}

fn camera() -> SceneCamera {
    SceneCamera::Spatial {
        pose: rnkit_game::render::CameraPose {
            eye: vec3(3., 4., 6.),
            target: Vec3::ZERO,
        },
        fov_y: 0.8,
    }
}

fn host(player: ScenePlayer) -> App {
    let mut app = App::new();
    app.add_plugins(TransformPlugin);
    app.init_resource::<Assets<Mesh>>();
    app.init_resource::<Assets<StandardMaterial>>();
    app.insert_resource(
        SceneRunner::new(View {
            player,
            camera: camera(),
        })
        .session(),
    );
    install_scene_renderer::<View>(&mut app);
    app.update();
    app
}

fn view(app: &mut App) -> &mut View {
    &mut app
        .world_mut()
        .resource_mut::<Session<SceneRunner<View>>>()
        .into_inner()
        .game
        .scene
}

fn assert_displayed(app: &mut App) {
    app.update();
    let matrix = |m: Mat4| {
        m.to_cols_array()
            .map(|n| if n == 0. { 0 } else { n.to_bits() })
    };
    let mut expected: Vec<_> = view(app)
        .player
        .nodes()
        .iter()
        .filter(|n| n.visible && n.primitive.is_some())
        .map(|n| matrix(n.world))
        .collect();
    let mut actual: Vec<_> = app
        .world_mut()
        .query_filtered::<&GlobalTransform, With<Mesh3d>>()
        .iter(app.world())
        .map(|g| matrix(g.to_matrix()))
        .collect();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(&expected) {
        assert_eq!(a, b);
    }
}

#[test]
fn presenter_tracks_sparse_edits_samples_and_skipped_updates() {
    let (doc, root, child) = doc();
    let mut app = host(ScenePlayer::new(&doc, TickRate::HZ_120).unwrap());
    let mesh = |app: &mut App| {
        app.world_mut()
            .query_filtered::<Entity, With<Mesh3d>>()
            .single(app.world())
            .unwrap()
    };
    let first = mesh(&mut app);
    assert_displayed(&mut app);
    view(&mut app)
        .player
        .set_local(root, LocalTransform::at(Vec3::X * 4.))
        .unwrap();
    assert_displayed(&mut app);
    assert_eq!(first, mesh(&mut app));
    for i in 1..=2 {
        view(&mut app)
            .player
            .set_local(child, LocalTransform::at(Vec3::Y * i as f32))
            .unwrap();
    }
    assert_displayed(&mut app);
    view(&mut app).player.step(Input::default());
    for alpha in [0.25, 0.5, 0.75, 1.] {
        view(&mut app).player.interpolate(alpha);
        assert_displayed(&mut app);
    }
    let part = view(&mut app).player.instance().entity(child).unwrap();
    let material = |app: &App| {
        app.world()
            .get::<MeshMaterial3d<StandardMaterial>>(first)
            .unwrap()
            .0
            .id()
    };
    let old = material(&app);
    view(&mut app).player.configure(|world, _| {
        world
            .entity_mut(part)
            .insert(Primitive::new(Shape::Sphere, [25, 98, 130]));
    });
    assert_displayed(&mut app);
    assert_ne!(old, material(&app));
    app.world_mut().despawn(first);
    assert_displayed(&mut app);
    assert_ne!(first, mesh(&mut app));
    view(&mut app).player.configure(|world, _| {
        world.entity_mut(part).insert(NodeVisible(false));
    });
    assert_displayed(&mut app);
    view(&mut app).player = ScenePlayer::new(&doc, TickRate::HZ_120).unwrap();
    assert_displayed(&mut app);
    view(&mut app).camera = SceneCamera::Planar {
        center: Vec2::ZERO,
        points_per_unit: 70.,
    };
    app.update();
    assert_eq!(
        app.world_mut().query::<&Mesh3d>().iter(app.world()).count(),
        0
    );
    view(&mut app).camera = camera();
    assert_displayed(&mut app);
    // Camera-only edits are independent of the node stamp.
    if let SceneCamera::Spatial { fov_y, .. } = &mut view(&mut app).camera {
        *fov_y = 1.1;
    }
    app.update();
    assert!(
        matches!(app.world_mut().query::<&Projection>().single(app.world()).unwrap(),Projection::Perspective(p) if p.fov==1.1)
    );
}

#[test]
fn presenter_handles_dense_motion_and_same_sequence_in_a_new_world() {
    let (player, _, _) = fixture(4096);
    let mut app = host(player);
    view(&mut app).player.step(Input::default());
    view(&mut app).player.interpolate(0.125);
    assert_displayed(&mut app);
    let (mut replacement, _, _) = fixture(4096);
    replacement.step(Input::default());
    replacement.interpolate(0.875);
    view(&mut app).player = replacement;
    assert_displayed(&mut app);
}

#[test]
#[ignore = "CPU cost only, no render backend"]
fn retained_presentation_cost() {
    let (player, _, leaf) = fixture(0);
    let mut app = host(player);
    let meshes = app.world_mut().query::<&Mesh3d>().iter(app.world()).count();
    assert_eq!(meshes, 4096);
    measure("present_static", |_| app.update());
    measure("present_drag", |i| {
        app.world_mut()
            .resource_mut::<Session<SceneRunner<View>>>()
            .game
            .scene
            .player
            .set_local(leaf, LocalTransform::at(vec3(i as f32 * 0.01, 1., 0.)))
            .unwrap();
        app.update();
    });
    let meshes = app.world_mut().query::<&Mesh3d>().iter(app.world()).count();
    assert_eq!(meshes, 4096);
}
