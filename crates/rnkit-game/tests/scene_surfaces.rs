//! Surfaces from the project folder reach the materials of the renderer,
//! with settings that suit each use of an image. Needs no GPU.
#![cfg(all(feature = "window", feature = "3d"))]

use rnkit_game::{
    GameContext, GameScene, SceneRunner, TickRate,
    bevy::{
        gltf::GltfPlugin, image::ImageSampler, mesh::MeshPlugin, prelude::*,
        render::render_resource::TextureFormat, world_serialization::WorldSerializationPlugin,
    },
    render::CameraPose,
    scene::{
        self, Edit, NodeId, Primitive, RenderNode, SceneCamera, SceneDocument, ScenePlayer,
        SceneSource, Shape, SpriteImage, Surface3D,
    },
    streaming::{self, ModelProject},
};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

struct Level {
    root: PathBuf,
    player: ScenePlayer,
}
impl GameScene for Level {
    type Command = ();
    type Event = ();
    fn update(&mut self, _: &mut GameContext<Self>) {}
}
impl SceneSource for Level {
    fn scene_camera(&self) -> SceneCamera {
        SceneCamera::Spatial {
            pose: CameraPose {
                eye: Vec3::Z * 8.,
                target: Vec3::ZERO,
            },
            fov_y: 1.,
        }
    }
    fn scene_nodes(&self) -> &[RenderNode] {
        self.player.nodes()
    }
    fn scene_player(&self) -> Option<&ScenePlayer> {
        Some(&self.player)
    }
}
type Run = rnkit_game::Session<SceneRunner<Level>>;

fn image(id: &str) -> Option<SpriteImage> {
    Some(SpriteImage {
        id: id.parse().unwrap(),
    })
}
fn shape(e: &mut Edit, name: &str, size: Vec3, surface: &Surface3D) -> scene::SceneResult<NodeId> {
    let id = e.insert(name, None)?;
    let node = e.node(id)?;
    node.local.scale = size;
    node.set(Primitive::KEY, Primitive::new(Shape::Box, [255; 3]))?;
    node.set(Surface3D::KEY, surface)?;
    Ok(id)
}
fn app(root: PathBuf, doc: &SceneDocument) -> App {
    let level = Level {
        root,
        player: ScenePlayer::new(doc, TickRate::HZ_60).unwrap(),
    };
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        AssetPlugin::default(),
        WorldSerializationPlugin,
        MeshPlugin,
        ImagePlugin::default(),
        GltfPlugin::default(),
    ))
    .init_asset::<StandardMaterial>()
    .init_asset::<AnimationClip>()
    .init_asset::<AnimationGraph>()
    .insert_resource(SceneRunner::new(level).session());
    streaming::project_models::<Level>(
        &mut app,
        |g| ModelProject::new(&g.player, &g.root, "assets.json"),
        None,
    )
    .unwrap();
    scene::install_scene_renderer::<Level>(&mut app);
    app.finish();
    app.cleanup();
    app
}
/// The single material that `test` accepts, once images have arrived.
fn wait(app: &mut App, test: impl Fn(&StandardMaterial) -> bool) -> StandardMaterial {
    let start = Instant::now();
    loop {
        app.update();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        if let Some((_, m)) = materials.iter().find(|(_, m)| test(m)) {
            return m.clone();
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "no such material"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn images_arrive_by_role_and_change_while_playing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_owned();
    let mut list = Vec::new();
    for (name, color) in [
        ("wall", [200, 40, 30]),
        ("bumps", [128, 128, 255]),
        ("snow", [255; 3]),
    ] {
        ::image::RgbImage::from_pixel(8, 8, ::image::Rgb(color))
            .save(root.join(format!("{name}.png")))
            .unwrap();
        // As imported by Studio, for sprites.
        list.push(
            scene::json!({"id":name,"kind":"texture","source":format!("{name}.png"),
            "texture":{"nearest":true,"mipmaps":false}}),
        );
    }
    let list = scene::json!({"version":1,"assets":list});
    fs::write(root.join("assets.json"), list.to_string()).unwrap();
    let brick = Surface3D {
        normal_image: image("bumps"),
        tile: 2.,
        ..Surface3D::new("wall".parse().unwrap())
    };
    let glass = Surface3D {
        opacity: 0.4,
        ..Surface3D::default()
    };
    let mut doc = SceneDocument::new("House").unwrap();
    let wall = doc
        .edit(|e| {
            let wall = shape(e, "Wall", Vec3::new(6., 3., 0.2), &brick)?;
            shape(e, "Same wall", Vec3::new(6., 3., 0.2), &brick)?;
            shape(e, "Window", Vec3::ONE, &glass)?;
            Ok(wall)
        })
        .unwrap();
    let mut app = app(root, &doc);
    let made = wait(&mut app, |m| m.base_color_texture.is_some());
    let images = app.world().resource::<Assets<Image>>();
    let color = images
        .get(made.base_color_texture.as_ref().unwrap())
        .unwrap();
    let bumps = images
        .get(made.normal_map_texture.as_ref().unwrap())
        .unwrap();
    assert_eq!(
        color.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb
    );
    assert_eq!(bumps.texture_descriptor.format, TextureFormat::Rgba8Unorm);
    assert_eq!(color.texture_descriptor.mip_level_count, 4);
    let ImageSampler::Descriptor(sampler) = &color.sampler else {
        panic!("default sampler");
    };
    assert_eq!(
        sampler.address_mode_u,
        ::rnkit_game::bevy::image::ImageAddressMode::Repeat
    );
    assert_eq!(sampler.anisotropy_clamp, 8);
    // Two walls share a material and geometry, the window has its own.
    let materials = app.world().resource::<Assets<StandardMaterial>>();
    assert_eq!(materials.len(), 2);
    assert!(
        materials
            .iter()
            .any(|(_, m)| m.alpha_mode == AlphaMode::Blend)
    );
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 2);

    // Winter comes. One wall changes and the other one keeps its image.
    let kept = made.base_color_texture.clone().unwrap();
    let edit = |app: &mut App, surface: Surface3D| {
        let mut run = app.world_mut().resource_mut::<Run>();
        run.game.scene.player.set_surface(wall, surface)
    };
    edit(&mut app, Surface3D::new("snow".parse().unwrap())).unwrap();
    let snow = wait(&mut app, |m| {
        m.base_color_texture.as_ref().is_some_and(|t| *t != kept)
    });
    assert!(snow.normal_map_texture.is_none());
    let old = wait(&mut app, |m| m.normal_map_texture.is_some());
    assert_eq!(old.base_color_texture, Some(kept));
    assert!(
        edit(
            &mut app,
            Surface3D {
                opacity: 3.,
                ..Surface3D::default()
            }
        )
        .is_err()
    );

    // A later mistake does not end the game or remove what is shown.
    edit(&mut app, Surface3D::new("lost".parse().unwrap())).unwrap();
    for _ in 0..50 {
        app.update();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(app.should_exit().is_none());
    wait(&mut app, |m| m.normal_map_texture.is_some());
}

#[test]
fn a_game_that_starts_without_its_images_ends_with_an_error() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("assets.json"),
        r#"{"version":1,"assets":[]}"#,
    )
    .unwrap();
    let mut doc = SceneDocument::new("House").unwrap();
    doc.edit(|e| {
        shape(
            e,
            "Wall",
            Vec3::ONE,
            &Surface3D::new("lost".parse().unwrap()),
        )
    })
    .unwrap();
    let mut app = app(dir.path().to_owned(), &doc);
    let start = Instant::now();
    while app.should_exit().is_none() {
        app.update();
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(app.should_exit().unwrap().is_error());
}
