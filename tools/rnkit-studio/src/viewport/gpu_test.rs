//! Run the real editor viewport through the public scene bridge even on a
//! build machine with no window manager. This does not exercise native UI.
use super::{Command, Event, Snapshot, Viewport};
use rnkit_game::{
    GameHandle, SceneRunner, TickRate,
    bevy::{
        camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget},
        prelude::*,
        render::{
            RenderPlugin,
            pipelined_rendering::PipelinedRenderingPlugin,
            render_resource::{TextureFormat, TextureUsages},
            renderer::{RenderAdapter, RenderAdapterInfo},
            view::screenshot::{Screenshot, ScreenshotCaptured},
        },
        time::TimeUpdateStrategy,
        window::{ExitCondition, PrimaryWindow},
    },
    gpu::{NativeImageTarget, resize_native_window},
    scene::{SceneDocument, Shape},
};
use rnkit_studio::{Editor, Playback, Project, ScreenPreset, ViewMode};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

struct Panel {
    app: App,
    handle: GameHandle<Command>,
    events: mpsc::Receiver<Event>,
    target: RenderTarget,
}

impl Panel {
    fn mount(viewport: Viewport) -> Self {
        Self::mount_with(viewport, |_| {})
    }

    fn mount_with(viewport: Viewport, configure: impl FnOnce(&mut App)) -> Self {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<rnkit_game::bevy::winit::WinitPlugin>()
                .disable::<rnkit_game::bevy::log::LogPlugin>()
                .disable::<PipelinedRenderingPlugin>(),
        );
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        let (tx, events) = mpsc::channel();
        let runner = SceneRunner::new(viewport).on_event(move |event| {
            let _ = tx.send(event);
        });
        let handle = runner.handle();
        runner.mount(&mut app);
        configure(&mut app);
        app.add_systems(
            PostUpdate,
            NativeImageTarget::redirect.before(CameraUpdateSystems),
        );
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            10,
        )));
        app.finish();
        app.cleanup();
        let info = app.world().resource::<RenderAdapterInfo>();
        let adapter = app.world().resource::<RenderAdapter>();
        let x4 = |format| {
            adapter
                .get_texture_format_features(format)
                .flags
                .sample_count_supported(4)
        };
        eprintln!(
            "STUDIO GPU {:?} {:?} {} ray_query={} msaa4_rgba8={} msaa4_hdr={} msaa4_depth={}",
            info.backend,
            info.device_type,
            info.name,
            adapter
                .features()
                .contains(rnkit_game::gpu::wgpu::Features::EXPERIMENTAL_RAY_QUERY),
            x4(TextureFormat::Rgba8UnormSrgb),
            x4(TextureFormat::Rgba16Float),
            x4(TextureFormat::Depth32Float),
        );
        let mut image = Image::new_target_texture(400, 300, TextureFormat::Bgra8UnormSrgb, None);
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let texture = app.world_mut().resource_mut::<Assets<Image>>().add(image);
        let scale = 1.5;
        resize_native_window(app.world_mut(), window, UVec2::new(400, 300), Some(scale));
        let target = RenderTarget::Image(ImageRenderTarget {
            handle: texture.clone(),
            scale_factor: scale,
        });
        app.insert_resource(NativeImageTarget { texture, scale });
        for _ in 0..4 {
            app.update();
        }
        Self {
            app,
            handle,
            events,
            target,
        }
    }

    fn edit(&mut self, command: Command) -> Box<Snapshot> {
        self.events.try_iter().for_each(drop);
        assert!(self.handle.send(command).is_ok());
        for _ in 0..8 {
            self.app.update();
            if let Some(s) = self.events.try_iter().find_map(|event| match event {
                Event::Snapshot(state) => Some(state),
                Event::Notice(n) => panic!("Unexpected notice: {n}"),
                _ => None,
            }) {
                return s;
            }
        }
        panic!("No reply to a Studio command");
    }

    fn pixels(&mut self, mode: ViewMode) {
        // A 1-unit box at the origin spans 108 pixels in the planar
        // viewport. In perspective it projects to under 80 pixels. This
        // catches stale 2D overlays, absent 3D rendering and stale DPI.
        self.check_pixels(
            &format!("{mode:?}"),
            [(200, 150), (246, 150), (285, 150)],
            |samples| samples.map(is_red) == [true, mode == ViewMode::Planar, false],
        );
    }

    fn phone(&mut self, mode: ViewMode, rotated: bool, guides: bool) {
        // The phone's physical bounds are x=131..269 in portrait or
        // y=58..242 in landscape. Sample the side, top and a safe edge.
        let (outside, inside, guide) = if rotated {
            ((200, 10), (15, 150), (24, 150))
        } else {
            ((15, 150), (200, 10), (200, 18))
        };
        let label = format!("{mode:?} phone rotated={rotated} guides={guides}");
        self.check_pixels(
            &label,
            [(200, 150), outside, inside, guide],
            |[center, band, scene, edge]| {
                let matte = [17, 19, 25, 255];
                let close =
                    |a: [u8; 4], b: [u8; 4]| a.into_iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
                is_red(center)
                    && close(band, matte)
                    && !close(scene, matte)
                    && scene[3] == 255
                    && (mode == ViewMode::Spatial
                        || (close(scene, [29, 34, 45, 255])
                            && if guides {
                                edge[1] > scene[1] + 10
                            } else {
                                close(edge, scene)
                            }))
            },
        );
    }

    fn readback(&mut self, deadline: Instant) -> Image {
        let (tx, rx) = mpsc::sync_channel(1);
        self.app
            .world_mut()
            .spawn(Screenshot(self.target.clone()))
            .observe(move |shot: On<ScreenshotCaptured>| {
                let _ = tx.try_send(shot.image.clone());
            });
        let image = loop {
            self.app.update();
            if let Ok(image) = rx.try_recv() {
                break image;
            }
            assert!(Instant::now() < deadline, "Studio readback timeout");
            std::thread::sleep(Duration::from_millis(2));
        };
        assert_eq!(image.size(), UVec2::new(400, 300));
        image
    }

    fn check_pixels<const N: usize>(
        &mut self,
        label: &str,
        points: [(u32, u32); N],
        matches: impl Fn([[u8; 4]; N]) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(40);
        let mut valid = 0;
        loop {
            let image = self.readback(deadline);
            let samples =
                points.map(|(x, y)| image.get_color_at(x, y).unwrap().to_srgba().to_u8_array());
            valid = if matches(samples) { valid + 1 } else { 0 };
            if valid == 2 {
                eprintln!("STUDIO FRAME {label} rgba={samples:?}");
                break;
            }
            // Before the readback gives up without saying what it saw.
            assert!(
                Instant::now() + Duration::from_secs(5) < deadline,
                "Stale or missing {label} frame {samples:?}"
            );
        }
    }
}

fn is_red([r, g, b, a]: [u8; 4]) -> bool {
    r > g.max(b).saturating_add(32) && a > 240
}

#[test]
#[ignore = "requires a working GPU with texture readback"]
fn editor_commands_reach_the_gpu_and_survive_detach() {
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let file = project.file.clone();
    let editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_120).unwrap();
    let factory = Viewport::factory(editor);
    let mut panel = Panel::mount(factory());
    let added = panel.edit(Command::Add(Some(Shape::Box), false));
    assert_eq!(added.tree.len(), 1);
    assert!(panel.edit(Command::Undo).tree.is_empty());
    let mut form = panel.edit(Command::Redo).form.unwrap();
    form.name = "시점 검사".into();
    form.primitive.as_mut().unwrap().color = [226, 45, 21];
    let saved = panel.edit(Command::WithChanges(
        Box::new(form),
        Box::new(Command::Save),
    ));
    assert!(!saved.dirty);
    let data = std::fs::read(&file).unwrap();
    let doc = SceneDocument::load(&file).unwrap();
    assert_eq!(doc.nodes().next().unwrap().1.name, "시점 검사");
    assert_eq!(panel.edit(Command::Play).state, Playback::Playing);
    let pause = panel.edit(Command::Pause);
    assert_eq!(pause.state, Playback::Paused);
    assert!(pause.tick > 0);
    panel.pixels(ViewMode::Planar);
    assert_eq!(panel.edit(Command::Step).tick, pause.tick + 1);
    let phone = panel.edit(Command::Screen(ScreenPreset::Phone));
    assert_eq!(phone.screen.preset, ScreenPreset::Phone);
    assert!(phone.screen.guides);
    panel.phone(ViewMode::Planar, false, true);
    assert!(!panel.edit(Command::ScreenGuides).screen.guides);
    panel.phone(ViewMode::Planar, false, false);
    assert!(panel.edit(Command::RotateScreen).screen.rotated);
    panel.phone(ViewMode::Planar, true, false);
    assert!(panel.edit(Command::ScreenGuides).screen.guides);
    panel.phone(ViewMode::Planar, true, true);
    assert!(panel.edit(Command::Mode(ViewMode::Spatial)).screen.rotated);
    panel.phone(ViewMode::Spatial, true, true);
    let portrait = panel.edit(Command::RotateScreen);
    assert!(!portrait.screen.rotated);
    let home = panel.edit(Command::Home);
    assert_eq!(home.tick, pause.tick + 1);
    assert_eq!(home.state, Playback::Paused);
    assert_eq!(home.screen, portrait.screen);
    assert!(!home.dirty);
    panel.phone(ViewMode::Spatial, false, true);
    panel.edit(Command::Screen(ScreenPreset::Free));
    for mode in [ViewMode::Spatial, ViewMode::Planar] {
        assert_eq!(panel.edit(Command::Mode(mode)).mode, mode);
        panel.pixels(mode);
    }
    let stopped = panel.edit(Command::Stop);
    assert_eq!(stopped.state, Playback::Editing);
    assert_eq!(stopped.tick, 0);
    assert_eq!(panel.edit(Command::Duplicate).tree.len(), 2);
    let tablet = panel.edit(Command::Screen(ScreenPreset::Tablet)).screen;
    assert_eq!(panel.edit(Command::Play).state, Playback::Playing);
    let old = panel.handle.pinned().unwrap();
    drop(panel);
    assert!(old.send(Command::Save).is_err());
    let next = factory();
    assert_eq!(next.model().playback(), Playback::Editing);
    assert_eq!(next.model().rig.screen, tablet);
    assert_eq!(next.model().history().scene().nodes().count(), 2);
    assert_eq!(std::fs::read(file).unwrap(), data);
    eprintln!("STUDIO EDIT saved=1 retained=2 stale_command_rejected=true");
}

// Both draws see the same projection, scene, light, shadows and editor guides.
// Supply RNKIT_STUDIO_QA_SCENE for a larger self-contained review document.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn editor_camera_draw_modes_agree_after_navigation_and_switches() {
    use rnkit_game::{host::DirectSceneDrawing, scene::Primitive};
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let doc = if let Some(file) = std::env::var_os("RNKIT_STUDIO_QA_SCENE") {
        SceneDocument::load(file).unwrap()
    } else {
        let mut doc = SceneDocument::new("Render comparison").unwrap();
        doc.edit(|edit| {
            for i in 0..65 {
                let id = edit.insert(format!("Mesh {i}"), None)?;
                let node = edit.node(id)?;
                let (shape, color) = if i == 64 {
                    node.local.translation = Vec3::new(0., -0.6, 0.);
                    node.local.scale = Vec3::new(13., 0.2, 13.);
                    (Shape::Box, [136, 146, 162])
                } else {
                    node.local.translation =
                        Vec3::new((i % 8) as f32 - 3.5, 0., (i / 8) as f32 - 3.5) * 1.45;
                    node.local.rotation = Quat::from_rotation_y(i as f32 * 0.2);
                    let k = i % 3;
                    (
                        [Shape::Box, Shape::Cylinder, Shape::Sphere][k],
                        [[229, 34, 77], [42, 197, 152], [23, 94, 212]][k],
                    )
                };
                node.set(Primitive::KEY, Primitive::new(shape, color))?;
            }
            Ok(())
        })
        .unwrap();
        doc
    };
    doc.save(&project.file).unwrap();
    let capture = |direct: bool| {
        let editor = Editor::open(project.clone(), ViewMode::Spatial, TickRate::HZ_120).unwrap();
        let mut panel = Panel::mount_with(Viewport::factory(editor)(), |app| {
            if direct {
                app.insert_resource(DirectSceneDrawing);
            } else {
                app.world_mut().remove_resource::<DirectSceneDrawing>();
            }
        });
        let mut shots = Vec::new();
        for command in [
            Command::FrameAll,
            Command::Orbit(Vec2::new(78., -18.)),
            Command::ZoomAt(1.7, Vec2::new(120., 103.)),
            Command::Mode(ViewMode::Planar),
            Command::Mode(ViewMode::Spatial),
        ] {
            assert!(panel.handle.send(command).is_ok());
            for _ in 0..5 {
                panel.app.update();
            }
            let frame = panel.readback(Instant::now() + Duration::from_secs(30));
            shots.push(frame.data.expect("readback must contain pixels"));
        }
        shots
    };
    let reference = capture(false);
    let actual = capture(true);
    for (i, (a, b)) in reference.iter().zip(&actual).enumerate() {
        assert_eq!(a.len(), 400 * 300 * 4);
        assert_eq!(a.len(), b.len());
        let different = a
            .chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 1))
            .count();
        let exact = a
            .chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(x, y)| x == y)
            .count();
        eprintln!(
            "STUDIO COMPARE nodes={} step={i} identical={exact} beyond_one={different}",
            doc.nodes().len()
        );
        // Shared, coplanar faces can change tie-breaking with batch order.
        assert!(different <= 120, "Too many changed pixels at step {i}");
        if i != 0 {
            assert_ne!(
                actual[i - 1],
                actual[i],
                "Missing navigation update at step {i}"
            );
        }
    }
}

impl Panel {
    fn await_import<T>(&mut self, select: impl Fn(Event) -> Option<T>) -> T {
        let limit = Instant::now() + Duration::from_secs(10);
        let mut last = None;
        loop {
            for event in self.events.try_iter() {
                if let Event::Notice(notice) = event {
                    last = Some(notice);
                } else if let Some(v) = select(event) {
                    return v;
                }
            }
            assert!(
                Instant::now() < limit,
                "No worker result. Last notice {last:?}"
            );
            self.app.update();
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

#[test]
#[ignore = "requires a working GPU with texture readback"]
fn editor_sprites_respect_cell_corners_mirroring_and_preview_ticks() -> anyhow::Result<()> {
    use rnkit_game::scene::Sprite2D;
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("orientation.png");
    let colors = [
        [240, 25, 20, 255],
        [20, 240, 25, 255],
        [25, 20, 240, 255],
        [240, 240, 20, 255],
        [20, 240, 240, 255],
    ];
    image::RgbaImage::from_fn(64, 32, |x, y| {
        let index = if x >= 32 {
            4
        } else {
            (x / 16 + 2 * (y / 16)) as usize
        };
        image::Rgba(colors[index])
    })
    .save(&source)?;
    let editor = Editor::open(
        Project::open(dir.path())?,
        ViewMode::Spatial,
        TickRate::HZ_120,
    )?;
    let mut panel = Panel::mount(Viewport::factory(editor)());
    assert!(
        panel
            .edit(Command::AddImage("orientation.png".into(), source))
            .importing
    );
    let id = panel.await_import(|e| match e {
        Event::AssetAdded(id) => Some(id),
        _ => None,
    });
    let take = |e| match e {
        Event::VisualPrepared(sprite) => Some(sprite),
        _ => None,
    };
    assert!(
        panel
            .edit(Command::RequestVisual(id.clone(), None))
            .importing
    );
    let ready = panel.await_import(take);
    let placed = panel.edit(Command::PlaceVisual(ready));
    assert_eq!(placed.mode, ViewMode::Planar);
    assert!(placed.tree[0].sprite);
    let mut form = placed.form.unwrap();
    form.set_field_text(Sprite2D::KEY, "columns", "2")?;
    form.set_field_text(Sprite2D::KEY, "fps", "12")?;
    panel.edit(Command::Apply(Box::new(form)));
    let corners = [(152, 103), (248, 103), (152, 197), (248, 197)];
    let matches = |indices: [usize; 4]| {
        move |samples: [[u8; 4]; 4]| {
            samples.into_iter().zip(indices).all(|(sample, i)| {
                sample
                    .into_iter()
                    .zip(colors[i])
                    .all(|(a, b)| a.abs_diff(b) < 14)
            })
        }
    };
    let start = panel.edit(Command::Seek(9));
    assert_eq!(start.live.unwrap().sprite_frame, Some(0));
    panel.check_pixels("Sprite cell 0", corners, matches([0, 1, 2, 3]));
    let next = panel.edit(Command::Step);
    assert_eq!(next.tick, 10);
    assert_eq!(next.live.unwrap().sprite_frame, Some(1));
    panel.check_pixels("Sprite cell 1", corners, matches([4; 4]));
    let mut form = panel.edit(Command::Stop).form.unwrap();
    form.set_field_text(Sprite2D::KEY, "flip_x", "true")?;
    let edited = panel.edit(Command::Apply(Box::new(form)));
    let selected = edited.form.unwrap().id;
    panel.edit(Command::Seek(0));
    panel.check_pixels("Sprite mirrored", corners, matches([1, 0, 3, 2]));
    panel.edit(Command::Stop);
    assert!(
        panel
            .edit(Command::RequestVisual(id, Some(selected)))
            .importing
    );
    let ready = panel.await_import(take);
    panel.edit(Command::ClearSelection);
    let rejected = panel.edit(Command::PlaceVisual(ready));
    assert!(rejected.form.is_none());
    assert!(
        panel
            .events
            .try_iter()
            .any(|e| matches!(e,Event::Notice(text) if text.contains("selection changed")))
    );
    assert_eq!(rejected.tree.len(), 1);
    Ok(())
}

/// The panel for conversations, as it comes out of the menu.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn a_dialogue_panel_shows_at_once_and_only_once() -> anyhow::Result<()> {
    use rnkit_game::ui::Widget;
    let dir = tempfile::tempdir()?;
    let project = Project::open(dir.path())?;
    let editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60)?;
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let made = panel.edit(Command::Preset(rnkit_studio::ObjectPreset::Dialogue));
    assert_eq!(made.tree.len(), 6);
    for (row, text) in [
        ("Speaker", "촌장"),
        (
            "Line",
            "약초 [#ffd24a]세 개[/]만 구해 주겠나? 숲 안쪽 샘 옆에 자란다네.",
        ),
        ("Choice 1", "네, 해 볼게요."),
        ("Choice 2", "돈으로 드릴게요."),
        ("Choice 3", "다음에요."),
    ] {
        let id = made.tree.iter().find(|n| n.name == row).unwrap().id;
        let mut form = panel.edit(Command::Select(id)).form.unwrap();
        form.set_field_text(Widget::KEY, "label", text)?;
        panel.edit(Command::Apply(Box::new(form)));
    }
    panel.edit(Command::ClearSelection);
    // The dark panel, and a choice that is lighter.
    panel.check_pixels(
        "Dialogue panel",
        [(200, 290), (60, 190)],
        |[panel, side]| panel[2] > panel[0] && side[2] > side[0],
    );
    if let Some(dir) = std::env::var_os("RNKIT_PICTURES") {
        // The view of the test is low. Show the upper half.
        let id = made.tree.iter().find(|n| n.name == "Dialogue").unwrap().id;
        let mut form = panel.edit(Command::Select(id)).form.unwrap();
        form.set_field_text(Widget::KEY, "offset", "0,70")?;
        panel.edit(Command::Apply(Box::new(form)));
        panel.edit(Command::ClearSelection);
        for _ in 0..5 {
            panel.readback(Instant::now() + Duration::from_secs(20));
        }
        let image = panel.readback(Instant::now() + Duration::from_secs(20));
        let path = std::path::Path::new(&dir).join("dialogue.png");
        image.try_into_dynamic()?.to_rgb8().save(path)?;
    }
    let again = panel.edit(Command::Preset(rnkit_studio::ObjectPreset::Dialogue));
    assert_eq!(again.tree.len(), 6);
    Ok(())
}

/// An icon for a button or a picture on a card, also over a 3D scene.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn an_image_shows_inside_a_control_over_a_3d_scene() -> anyhow::Result<()> {
    use rnkit_game::ui::Widget;
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("icon.png");
    let colors = [
        [240, 25, 20, 255],
        [20, 240, 25, 255],
        [25, 20, 240, 255],
        [240, 240, 20, 255],
    ];
    image::RgbaImage::from_fn(32, 32, |x, y| {
        image::Rgba(colors[(x / 16 + 2 * (y / 16)) as usize])
    })
    .save(&source)?;
    let editor = Editor::open(
        Project::open(dir.path())?,
        ViewMode::Spatial,
        TickRate::HZ_60,
    )?;
    let mut panel = Panel::mount(Viewport::factory(editor)());
    panel.edit(Command::AddImage("icon.png".into(), source));
    let image = panel.await_import(|e| match e {
        Event::AssetAdded(id) => Some(id),
        _ => None,
    });
    let made = panel.edit(Command::Preset(rnkit_studio::ObjectPreset::HudButton));
    let mut form = made.form.unwrap();
    let id = form.id;
    for (field, value) in [
        ("label", ""),
        ("anchor", "0.5,0.5"),
        ("pivot", "0.5,0.5"),
        ("offset", "0,0"),
        ("size", "120,60"),
    ] {
        form.set_field_text(Widget::KEY, field, value)?;
    }
    panel.edit(Command::Apply(Box::new(form)));
    panel.edit(Command::RequestVisual(image, Some(id)));
    let ready = panel.await_import(|e| match e {
        Event::VisualPrepared(sprite) => Some(sprite),
        _ => None,
    });
    let placed = panel.edit(Command::PlaceVisual(ready));
    // It stays the control it was, in the view it was made in.
    assert_eq!(placed.mode, ViewMode::Spatial);
    assert_eq!(placed.tree.len(), 1);
    // A square in the middle of a wide button, not stretched.
    let near = |sample: [u8; 4], color: [u8; 4]| {
        sample
            .into_iter()
            .zip(color)
            .all(|(a, b)| a.abs_diff(b) < 14)
    };
    let corners = [(188, 138), (212, 138), (188, 162), (212, 162)];
    panel.check_pixels("Icon in a button", corners, move |found| {
        found.into_iter().zip(colors).all(|(a, b)| near(a, b))
    });
    let sides = [(130, 150), (145, 150), (255, 150), (270, 150)];
    panel.check_pixels("Button beside its icon", sides, move |found| {
        found.iter().all(|s| colors.iter().all(|c| !near(*s, *c)))
    });
    Ok(())
}

#[path = "../../../../crates/rnkit-game-assets/tests/fixtures/crystal.rs"]
mod crystal;

#[test]
#[ignore = "requires a working GPU with texture readback"]
fn editor_models_use_the_selected_clip_and_scrub_in_game_time() -> anyhow::Result<()> {
    use rnkit_game::{Session, scene::Model3D};
    let dir = tempfile::tempdir()?;
    let source = dir.path().join("stone.glb");
    std::fs::write(&source, crystal::glb())?;
    let editor = Editor::open(
        Project::open(dir.path())?,
        ViewMode::Planar,
        TickRate::HZ_120,
    )?;
    let mut panel = Panel::mount(Viewport::factory(editor)());
    assert!(
        panel
            .edit(Command::AddModel("Stone.glb".into(), source))
            .importing
    );
    let id = panel.await_import(|e| match e {
        Event::AssetAdded(id) => Some(id),
        _ => None,
    });
    let take = |e| match e {
        Event::VisualPrepared(ready) => Some(ready),
        _ => None,
    };
    assert!(
        panel
            .edit(Command::RequestVisual(id.clone(), None))
            .importing
    );
    let ready = panel.await_import(take);
    let placed = panel.edit(Command::PlaceVisual(ready));
    assert_eq!(placed.mode, ViewMode::Spatial);
    let form = placed.form.unwrap();
    assert_eq!(
        form.model_info().unwrap().clips[1].name.as_deref(),
        Some("Slide")
    );
    let selected = form.id;
    panel.edit(Command::Align(Vec3::Z));
    panel.edit(Command::Zoom(0.7));
    let rig = panel
        .app
        .world()
        .resource::<Session<SceneRunner<Viewport>>>()
        .game
        .scene
        .model()
        .rig;
    let lens = rig.lens().expect("valid free or device preview camera");
    let points = [Vec3::ZERO, Vec3::Y * 1.25, Vec3::X * 1.25].map(|world| {
        let p = lens.project(world).unwrap() / rig.size * Vec2::new(400., 300.);
        (p.x.round() as u32, p.y.round() as u32)
    });
    eprintln!("GLB samples {points:?}");
    let green =
        |[r, g, b, a]: [u8; 4]| g > r.saturating_add(25) && g > b.saturating_add(9) && a > 240;
    let samples = |index| {
        move |colors: [[u8; 4]; 3]| colors.map(green) == std::array::from_fn(|i| i == index)
    };
    panel.edit(Command::Seek(0));
    panel.check_pixels("GLB rest", points, samples(0));
    let lift = panel.edit(Command::Seek(120));
    assert_eq!(lift.live.unwrap().model.unwrap().time, Some(1.));
    panel.check_pixels("GLB Lift", points, samples(1));
    let mut p = panel.edit(Command::Stop).form.unwrap();
    p.set_field_text(Model3D::KEY, "clip", "1")?;
    panel.edit(Command::Apply(Box::new(p)));
    panel.edit(Command::Seek(119));
    let slide = panel.edit(Command::Step);
    assert_eq!(slide.tick, 120);
    assert_eq!(slide.live.unwrap().model.unwrap().clip, Some(1));
    panel.check_pixels("GLB Slide", points, samples(2));
    panel.edit(Command::Seek(0));
    panel.check_pixels("GLB rewind", points, samples(0));
    panel.edit(Command::Stop);
    // Editing the range reaches a model that is already on screen.
    use rnkit_game::scene::DrawDistance;
    for (to, shown) in [("0", true), ("3", false), ("1000", true)] {
        let mut p = panel.edit(Command::Select(selected)).form.unwrap();
        if !p.component_attached(DrawDistance::KEY) {
            p.add_component(DrawDistance::KEY)?;
        }
        p.set_field_text(DrawDistance::KEY, "to", to)?;
        panel.edit(Command::Apply(Box::new(p)));
        panel.edit(Command::Seek(0));
        panel.check_pixels(&format!("GLB up to {to} m"), points, move |colors| {
            colors.map(green)[0] == shown
        });
        panel.edit(Command::Stop);
    }
    for _ in 0..3 {
        panel.edit(Command::Undo);
    }
    assert!(
        panel
            .edit(Command::RequestVisual(id, Some(selected)))
            .importing
    );
    let delayed = panel.await_import(take);
    panel.edit(Command::Refresh);
    let stale = panel.edit(Command::PlaceVisual(delayed));
    assert!(
        panel
            .events
            .try_iter()
            .any(|e| matches!(e, Event::Notice(s) if s.contains("changed")))
    );
    assert_eq!(stale.tree.len(), 1);
    Ok(())
}

/// Brightness and color come from real pixels, so a light that is created but
/// never reaches the GPU, or a fog that hides the background, cannot pass.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn authored_lights_and_fog_change_the_picture() {
    use rnkit_game::scene::{Environment, Light3D, LocalTransform, Primitive};
    use rnkit_studio::ObjectPreset;
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let mut doc = SceneDocument::new("Night").unwrap();
    doc.edit(|e| {
        let floor = e.insert("Floor", None)?;
        let node = e.node(floor)?;
        node.local.translation = Vec3::new(0., -0.6, 0.);
        node.local.scale = Vec3::new(9., 0.2, 6.);
        node.set(Primitive::KEY, Primitive::new(Shape::Box, [180, 180, 180]))?;
        for x in -2..=2 {
            let id = e.insert(format!("Pillar {x}"), None)?;
            let node = e.node(id)?;
            node.local.translation = Vec3::new(x as f32 * 1.6, 0.4, -1.);
            node.local.scale = Vec3::new(0.5, 1.8, 0.5);
            node.set(
                Primitive::KEY,
                Primitive::new(Shape::Cylinder, [210, 210, 215]),
            )?;
        }
        let air = e.insert("Environment", None)?;
        e.node(air)?.set(
            Environment::KEY,
            Environment {
                background: [6, 8, 16],
                ambient: 0.05,
                default_sun: false,
                ..Environment::default()
            },
        )?;
        for (name, x, color) in [("Red", -2.4, [255, 60, 40]), ("Blue", 2.4, [50, 90, 255])] {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.visible = false;
            node.local = LocalTransform::at(Vec3::new(x, 1.2, 0.6));
            node.set(
                Light3D::KEY,
                Light3D {
                    color,
                    range: 5.,
                    shadows: true,
                    ..Light3D::default()
                },
            )?;
        }
        Ok(())
    })
    .unwrap();
    doc.save(&project.file).unwrap();
    let editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let deadline = Instant::now() + Duration::from_secs(60);
    // The floor below each light and the sky, as average RGB.
    let shot = |panel: &mut Panel, name: &str| {
        panel.edit(Command::ClearSelection);
        let mut image = panel.readback(deadline);
        for _ in 0..3 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(format!("lights-{name}.png"));
            image
                .clone()
                .try_into_dynamic()
                .unwrap()
                .to_rgb8()
                .save(file)
                .unwrap();
        }
        let mean = |x: std::ops::Range<u32>, y: std::ops::Range<u32>| {
            let mut sum = [0_f32; 3];
            let mut count = 0.;
            for y in y {
                for x in x.clone() {
                    let c = image.get_color_at(x, y).unwrap().to_srgba();
                    sum[0] += c.red * 255.;
                    sum[1] += c.green * 255.;
                    sum[2] += c.blue * 255.;
                    count += 1.;
                }
            }
            sum.map(|v| v / count)
        };
        let frame = [
            mean(80..125, 105..118),
            mean(225..285, 160..195),
            mean(180..220, 4..12),
        ];
        eprintln!(
            "STUDIO LIGHT {name} left={:?} right={:?} sky={:?}",
            frame[0], frame[1], frame[2]
        );
        frame
    };
    let dark = shot(&mut panel, "dark");
    assert!(dark[0].iter().chain(&dark[1]).all(|v| *v < 60.));
    panel.edit(Command::Reveal);
    let lit = shot(&mut panel, "points");
    assert!(lit[0][0] > dark[0][0] + 40. && lit[0][0] > lit[0][2] * 1.5);
    assert!(lit[1][2] > dark[1][2] + 40. && lit[1][2] > lit[1][0] * 1.5);

    let spot = panel.edit(Command::Preset(ObjectPreset::SpotLight));
    assert_eq!(
        spot.tree.last().map(|r| (r.light, r.name.as_str())),
        Some((true, "Spot light"))
    );
    shot(&mut panel, "spot");
    panel.edit(Command::Undo);
    let sun = panel.edit(Command::Preset(ObjectPreset::Sun));
    assert!(sun.dirty);
    let day = shot(&mut panel, "sun");
    assert!(day[0][1] > lit[0][1] + 40. && day[1][1] > lit[1][1] + 40.);
    // Undo takes the light away again, on the GPU too.
    panel.edit(Command::Undo);
    let night = shot(&mut panel, "undo");
    assert!((night[0][1] - lit[0][1]).abs() < 4.);

    // Asking for an environment selects the one that exists.
    let mut form = panel
        .edit(Command::Preset(ObjectPreset::Environment))
        .form
        .unwrap();
    assert_eq!(form.name, "Environment");
    for (field, value) in [
        ("fog", "true"),
        ("fog_color", "#60a070"),
        ("fog_start", "0"),
        ("fog_end", "6"),
        ("background", "#60a070"),
    ] {
        form.set_field_text(Environment::KEY, field, value).unwrap();
    }
    let foggy = panel.edit(Command::Apply(Box::new(form)));
    assert!(foggy.dirty);
    let fog = shot(&mut panel, "fog");
    for area in fog {
        assert!(
            area[1] > area[0] + 15. && area[1] > area[2] + 10.,
            "{area:?}"
        );
    }
}

/// Guides are only useful if they can be told apart from the scene.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn the_selected_joint_shows_its_pivot_and_limits() {
    use rnkit_game::scene::{Body, BodySpace, Joint, Primitive};
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let mut doc = SceneDocument::new("Door").unwrap();
    let door = doc
        .edit(|e| {
            let id = e.insert("Door", None)?;
            let node = e.node(id)?;
            node.local.scale = Vec3::new(2., 1.4, 0.15);
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [70, 110, 160]))?;
            node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
            node.set(
                Joint::KEY,
                Joint::default()
                    .at(Vec3::new(-0.5, 0., 0.))
                    .along(Vec3::Y)
                    .between(-20., 100.),
            )?;
            Ok(id)
        })
        .unwrap();
    doc.save(&project.file).unwrap();
    let editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let deadline = Instant::now() + Duration::from_secs(60);
    let count = |panel: &mut Panel, command: Command| {
        panel.edit(command);
        let mut image = panel.readback(deadline);
        for _ in 0..3 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join("joint.png");
            image
                .clone()
                .try_into_dynamic()
                .unwrap()
                .to_rgb8()
                .save(file)
                .unwrap();
        }
        (0..300)
            .flat_map(|y| (0..400).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
                r > 200 && (130..205).contains(&g) && b < 130
            })
            .count()
    };
    let without = count(&mut panel, Command::ClearSelection);
    let with = count(&mut panel, Command::Select(door));
    eprintln!("STUDIO JOINT guide pixels {without} -> {with}");
    assert!(with > without + 150);
}

/// Two clips mixed half and half show the model between both of their places.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn an_animator_mixes_clips_on_the_gpu() {
    use rnkit_game::scene::{AnimatorGraph, AnimatorState, Model3D};
    let deadline = Instant::now() + Duration::from_secs(90);
    // Center of all green pixels. At one second the model is 1.25 m up in the
    // first clip and 1.25 m to the right in the second.
    let center = |name: &str, points: &[(f32, u16)], tick: u64| {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open(dir.path()).unwrap();
        let source = dir.path().join("gem.glb");
        std::fs::write(&source, crystal::glb()).unwrap();
        let asset = project.add_model("Gem.glb", &source).unwrap();
        let info = project.model_definition(&asset).unwrap();
        let model = Model3D::from_info(asset, &info).unwrap();
        let mut graph = AnimatorGraph::new([AnimatorState::new("Move", 0).mix("lean", points)], []);
        graph.bind(&model, &info).unwrap();
        let mut doc = SceneDocument::new("Gem").unwrap();
        doc.edit(|e| {
            let id = e.insert("Gem", None)?;
            e.node(id)?.set(Model3D::KEY, &model)?;
            e.node(id)?.set(AnimatorGraph::KEY, &graph)
        })
        .unwrap();
        doc.save(&project.file).unwrap();
        project.check_models(&doc).unwrap();
        let mut editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
        editor.select(None).unwrap();
        let mut panel = Panel::mount(Viewport::factory(editor)());
        panel.edit(Command::Align(Vec3::Z));
        panel.edit(Command::Zoom(0.6));
        panel.edit(Command::Seek(tick));
        let mut image = panel.readback(deadline);
        for _ in 0..12 {
            std::thread::sleep(Duration::from_millis(10));
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(format!("mix-{name}.png"));
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8().save(file).unwrap();
        }
        let (mut sum, mut count) = (Vec2::ZERO, 0.);
        for y in 0..300 {
            // The axis guide in the corner is green as well.
            for x in 0..290 {
                let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
                if g > r.saturating_add(25) && g > b.saturating_add(9) {
                    sum += Vec2::new(x as f32, y as f32);
                    count += 1.;
                }
            }
        }
        assert!(count > 100., "{name}: {count} pixels");
        sum / count
    };
    let rest = center("rest", &[(0., 0)], 0);
    let [lift, slide, both] = [
        center("lift", &[(0., 0)], 60),
        center("slide", &[(0., 1)], 60),
        // The value starts at 0, halfway between.
        center("both", &[(-1., 0), (1., 1)], 60),
    ]
    .map(|p| p - rest);
    eprintln!("STUDIO MIX {rest} up {lift} right {slide} between {both}");
    assert!(lift.y < -25. && lift.x.abs() < 4.);
    assert!(slide.x > 25. && slide.y.abs() < 4.);
    assert!(both.distance((lift + slide) * 0.5) < 6.);
}

/// Night, a lamp, a crate and what the crate hides, in real pixels.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn flat_lights_shade_the_scene_but_not_the_hud() {
    use rnkit_game::scene::{Ambient2D, Body, BodySpace, Light2D, Primitive};
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let mut doc = SceneDocument::new("Cellar").unwrap();
    let mut shape = |name: &str, at: Vec3, scale: Vec3, solid: bool| {
        doc.edit(|e| {
            let id = e.insert(name, None)?;
            let node = e.node(id)?;
            node.local.translation = at;
            node.local.scale = scale;
            node.set(
                Primitive::KEY,
                Primitive::new(Shape::Rectangle, [200, 200, 200]),
            )?;
            if solid {
                node.set(Body::KEY, Body::fixed(BodySpace::Planar))?;
            }
            Ok(id)
        })
        .unwrap()
    };
    shape("Wall", Vec3::ZERO, Vec3::new(8., 6., 1.), false);
    shape("Crate", Vec3::X * 0.3, Vec3::new(0.3, 0.3, 1.), true);
    let lamp = doc
        .edit(|e| {
            let id = e.insert("Lamp", None)?;
            e.node(id)?.local.translation = Vec3::NEG_X * 0.5;
            Ok(id)
        })
        .unwrap();
    doc.save(&project.file).unwrap();
    let mut editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60).unwrap();
    editor.select(None).unwrap();
    // The view frames the wall, 41 pixels to a meter. A corner of it, beside
    // the lamp, on the crate and behind it.
    let points = [(350, 260), (180, 118), (212, 150), (236, 150)];
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let deadline = Instant::now() + Duration::from_secs(60);
    let shot = |panel: &mut Panel, name: &str| {
        let mut image = panel.readback(deadline);
        for _ in 0..3 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(name);
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8().save(file).unwrap();
        }
        image
    };
    let gray = |image: &Image, x: u32, y: u32| {
        let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
        (u32::from(r) + u32::from(g) + u32::from(b)) / 3
    };
    let day = shot(&mut panel, "flat-day.png");
    let set = |panel: &mut Panel, light: &[(&str, &str)], ambient: &str| {
        let mut form = panel.edit(Command::Select(lamp)).form.unwrap();
        if !form.component_attached(Light2D::KEY) {
            form.add_component(Light2D::KEY).unwrap();
            form.add_component(Ambient2D::KEY).unwrap();
        }
        for (key, value) in light {
            form.set_field_text(Light2D::KEY, key, value).unwrap();
        }
        form.set_field_text(Ambient2D::KEY, "color", "#ffffff")
            .unwrap();
        form.set_field_text(Ambient2D::KEY, "brightness", ambient)
            .unwrap();
        panel.edit(Command::Apply(Box::new(form)));
        panel.edit(Command::ClearSelection);
    };
    let white = [("color", "#ffffff"), ("range", "2"), ("brightness", "0")];
    set(&mut panel, &white, "1");
    let same = shot(&mut panel, "flat-same.png");
    set(&mut panel, &[("brightness", "1")], "1");
    let bright = shot(&mut panel, "flat-bright.png");
    set(&mut panel, &[], "0.1");
    let night = shot(&mut panel, "flat-night.png");
    set(&mut panel, &[("shadows", "false")], "0.1");
    let through = shot(&mut panel, "flat-through.png");
    for (name, image) in [
        ("day", &day),
        ("same", &same),
        ("bright", &bright),
        ("night", &night),
        ("through", &through),
    ] {
        eprintln!(
            "STUDIO FLAT {name} {:?}",
            points.map(|(x, y)| gray(image, x, y))
        );
    }
    for (x, y) in points {
        assert!(
            gray(&same, x, y).abs_diff(gray(&day, x, y)) <= 2,
            "ambient of one"
        );
    }
    let at = |image: &Image, i: usize| gray(image, points[i].0, points[i].1);
    assert!(at(&bright, 1) > at(&day, 1) + 15);
    // A tenth of the light, in linear space, is 73 of 200.
    assert!(at(&night, 0).abs_diff(68) < 12);
    assert!(at(&night, 1) > at(&night, 0) + 60);
    assert!(
        at(&night, 3) < at(&through, 3).saturating_sub(10),
        "behind the crate"
    );
}

/// A paused game shows the triangles of the ground and where a crate stands.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn a_paused_game_shows_mesh_triangles_and_contact_points() {
    use rnkit_game::scene::{Body, BodyShape, BodySpace, CollisionMesh, Primitive};
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let points: Vec<_> = (0..25)
        .map(|i| Vec3::new((i % 5) as f32 - 2., 0., (i / 5) as f32 - 2.))
        .collect();
    let triangles = (0..16)
        .map(|i| i / 4 * 5 + i % 4)
        .flat_map(|a| [[a, a + 5, a + 1], [a + 1, a + 5, a + 6]])
        .collect();
    let mesh = CollisionMesh::surface(points, triangles).unwrap();
    let mut doc = SceneDocument::new("Ground").unwrap();
    let [ground, cube] = doc
        .edit(|e| {
            let ground = e.insert("Ground", None)?;
            let node = e.node(ground)?;
            let body = Body::fixed(BodySpace::Spatial);
            node.set(Body::KEY, body.with_points(BodyShape::Mesh, &mesh))?;
            node.set(CollisionMesh::KEY, &mesh)?;
            let cube = e.insert("Cube", None)?;
            let node = e.node(cube)?;
            node.local.translation = Vec3::Y * 0.6;
            node.set(Primitive::KEY, Primitive::new(Shape::Box, [70, 110, 160]))?;
            node.set(Body::KEY, Body::dynamic(BodySpace::Spatial))?;
            Ok([ground, cube])
        })
        .unwrap();
    doc.save(&project.file).unwrap();
    let editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let deadline = Instant::now() + Duration::from_secs(60);
    let shot = |panel: &mut Panel, name: &str| {
        let mut image = panel.readback(deadline);
        for _ in 0..3 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(name);
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8().save(file).unwrap();
        }
        let count = |f: fn([u8; 4]) -> bool| {
            (0..300)
                .flat_map(|y| (0..400).map(move |x| (x, y)))
                .filter(|&(x, y)| f(image.get_color_at(x, y).unwrap().to_srgba().to_u8_array()))
                .count()
        };
        (
            count(|[r, g, b, _]| g > 170 && r < 150 && (120..225).contains(&b)),
            count(|[r, g, b, _]| r > 220 && (150..215).contains(&g) && b < 130),
        )
    };
    panel.edit(Command::ClearSelection);
    let plain = shot(&mut panel, "mesh-off.png");
    panel.edit(Command::Select(ground));
    let wires = shot(&mut panel, "mesh-on.png");
    panel.edit(Command::Select(cube));
    let edit = shot(&mut panel, "contact-off.png");
    panel.edit(Command::Play);
    for _ in 0..90 {
        panel.readback(deadline);
    }
    panel.edit(Command::Pause);
    panel.edit(Command::Select(cube));
    let paused = shot(&mut panel, "contact-on.png");
    eprintln!("STUDIO CONTACT wires {plain:?} -> {wires:?}, points {edit:?} -> {paused:?}");
    assert!(wires.0 > plain.0 + 400);
    assert!(paused.1 > edit.1 + 40);
}

/// A near and a far version share a place. Moving the camera swaps them.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn the_far_version_of_an_object_replaces_the_near_one() {
    use rnkit_game::scene::{DrawDistance, Primitive};
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let mut doc = SceneDocument::new("Distances").unwrap();
    doc.edit(|e| {
        for (name, color, from, to) in [
            ("Near", [230, 40, 30], 0., 12.),
            ("Far", [30, 200, 50], 12., 0.),
        ] {
            // The range of the group also counts for what is inside it.
            let group = e.insert(name, None)?;
            let range = DrawDistance {
                from,
                to,
                fade: 0.5,
            };
            e.node(group)?.set(DrawDistance::KEY, range)?;
            let ball = e.insert(format!("{name} ball"), Some(group))?;
            let node = e.node(ball)?;
            node.local.scale = Vec3::splat(2.);
            node.set(Primitive::KEY, Primitive::new(Shape::Sphere, color))?;
        }
        Ok(())
    })
    .unwrap();
    doc.save(&project.file).unwrap();
    let editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
    let mut panel = Panel::mount(Viewport::factory(editor)());
    // On the upper half of the ball, away from the grid on the ground.
    let center = [(200, 141)];
    let green = |[c]: [[u8; 4]; 1]| c[1] > c[0].saturating_add(40);
    panel.edit(Command::Home);
    panel.edit(Command::ClearSelection);
    panel.check_pixels("near version", center, |[c]| is_red(c));
    let middle = Vec2::new(200. / 1.5, 100.);
    // Camera moves send no snapshot. Far out and back again, twice.
    for _ in 0..2 {
        assert!(panel.handle.send(Command::ZoomAt(0.4, middle)).is_ok());
        panel.check_pixels("far version", center, green);
        assert!(panel.handle.send(Command::ZoomAt(2.5, middle)).is_ok());
        panel.check_pixels("near version again", center, |[c]| is_red(c));
    }
}

/// The built-in font only has Latin letters. A missing letter is drawn as the
/// same empty box every time, so different words would look alike.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn korean_and_japanese_captions_use_the_fonts_of_the_device() {
    use rnkit_game::ui::Widget;
    let shot = |label: &str| {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open(dir.path()).unwrap();
        let mut doc = SceneDocument::new("Text").unwrap();
        doc.edit(|e| {
            let id = e.insert("Label", None)?;
            e.node(id)?.set(
                Widget::KEY,
                Widget {
                    label: label.into(),
                    font_size: 30.,
                    anchor: Vec2::splat(0.5),
                    pivot: Vec2::splat(0.5),
                    offset: Vec2::ZERO,
                    size: Vec2::new(200., 60.),
                    fill: [10, 10, 10],
                    text_color: [255, 255, 255],
                    ..Widget::default()
                },
            )
        })
        .unwrap();
        doc.save(&project.file).unwrap();
        let editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60).unwrap();
        let mut panel = Panel::mount(Viewport::factory(editor)());
        let deadline = Instant::now() + Duration::from_secs(40);
        let mut image = panel.readback(deadline);
        for _ in 0..6 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(format!("text-{label}.png"));
            image
                .clone()
                .try_into_dynamic()
                .unwrap()
                .to_rgb8()
                .save(file)
                .unwrap();
        }
        (110..190)
            .flat_map(|y| (60..340).map(move |x| (x, y)))
            .map(|(x, y)| image.get_color_at(x, y).unwrap().to_srgba().green > 0.5)
            .collect::<Vec<_>>()
    };
    for (a, b) in [("점수", "시작"), ("にほ", "スタ")] {
        let (a_pixels, b_pixels) = (shot(a), shot(b));
        let ink = a_pixels.iter().filter(|v| **v).count();
        let differ = a_pixels
            .iter()
            .zip(&b_pixels)
            .filter(|(a, b)| a != b)
            .count();
        eprintln!("STUDIO TEXT {a} ink={ink} differs from {b} in {differ}");
        assert!(ink > 150 && differ > ink / 3, "{a} {ink} {differ}");
    }
}

/// Long captions break into lines inside their box and share a side.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn captions_wrap_and_align_inside_their_box() {
    use rnkit_game::ui::{TextAlign, Widget, WidgetKind};
    // Rows and columns of the box, 60..340 by 60..240 in pixels, with text.
    let ink = |name: &str, label: &str, align: TextAlign| {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open(dir.path()).unwrap();
        let mut doc = SceneDocument::new("Text").unwrap();
        doc.edit(|e| {
            let id = e.insert("Story", None)?;
            e.node(id)?.set(
                Widget::KEY,
                Widget {
                    kind: WidgetKind::Panel,
                    label: label.into(),
                    font_size: 15.,
                    wrap: true,
                    align,
                    anchor: Vec2::splat(0.5),
                    pivot: Vec2::splat(0.5),
                    offset: Vec2::ZERO,
                    size: Vec2::new(187., 120.),
                    fill: [10, 10, 10],
                    text_color: [255, 255, 255],
                    ..Widget::default()
                },
            )
        })
        .unwrap();
        doc.save(&project.file).unwrap();
        let mut editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60).unwrap();
        editor.select(None).unwrap();
        let mut panel = Panel::mount(Viewport::factory(editor)());
        let deadline = Instant::now() + Duration::from_secs(40);
        let mut image = panel.readback(deadline);
        for _ in 0..6 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(format!("wrap-{name}.png"));
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8().save(file).unwrap();
        }
        let white = |x: u32, y: u32| image.get_color_at(x, y).unwrap().to_srgba().green > 0.5;
        let rows: Vec<bool> = (60..240).map(|y| (62..338).any(|x| white(x, y))).collect();
        let lines = rows.windows(2).filter(|w| !w[0] && w[1]).count();
        let columns: Vec<u32> = (0..400)
            .filter(|&x| (62..238).any(|y| white(x, y)))
            .collect();
        (lines, columns[0], *columns.last().unwrap())
    };
    let story = "숲 속 깊은 곳에 오래된 문이 하나 있었다. 아무도 그 문을 연 적이 없었고, 열쇠가 어디 있는지도 몰랐다.";
    let (lines, left, right) = ink("start", story, TextAlign::Start);
    eprintln!("STUDIO WRAP {lines} lines from {left} to {right}");
    assert!((3..=7).contains(&lines) && left >= 62 && right <= 338);
    let short = "하나\n둘";
    let start = ink("short-start", short, TextAlign::Start);
    let end = ink("short-end", short, TextAlign::End);
    eprintln!("STUDIO ALIGN {start:?} {end:?}");
    // A gap inside a letter can count as another line.
    assert!(start.0 >= 2 && start.0 == end.0);
    assert!(start.1 < 80 && start.2 < 160 && end.1 > 240 && end.2 > 320);
}

/// The line being carried out stands out while the rules play.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn a_playing_brain_shows_its_current_line() {
    use rnkit_game::scene::{Brain, Patrol};
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let mut doc = SceneDocument::new("Guard").unwrap();
    let guard = doc
        .edit(|e| {
            let id = e.insert("Guard", None)?;
            e.node(id)?.set(Patrol::KEY, Patrol::default())?;
            let rules = "if home > 5\n  return\nrepeat 1\n  wait 0.5\n  stand";
            e.node(id)?.set(Brain::KEY, Brain::new(rules))?;
            Ok(id)
        })
        .unwrap();
    doc.save(&project.file).unwrap();
    let editor = Editor::open(project, ViewMode::Planar, TickRate::HZ_60).unwrap();
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut bars = Vec::new();
    for tick in [10, 60] {
        panel.edit(Command::Seek(tick));
        panel.edit(Command::Select(guard));
        let mut image = panel.readback(deadline);
        for _ in 0..5 {
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let file = std::path::Path::new(&folder).join(format!("brain-{tick}.png"));
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8().save(file).unwrap();
        }
        let rows: Vec<u32> = (100..300)
            .filter(|&y| {
                let row = (200..400).filter(|&x| {
                    let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
                    r.abs_diff(38) < 6 && g.abs_diff(92) < 6 && b.abs_diff(78) < 6
                });
                row.count() > 60
            })
            .collect();
        assert!(!rows.is_empty(), "no highlighted line at tick {tick}");
        bars.push(rows[0]);
    }
    eprintln!("STUDIO BRAIN highlighted rows {bars:?}");
    // One line further down, 15 points at a scale of 1.5.
    assert!((20..=25).contains(&(bars[1] - bars[0])));
}

/// Two stones follow one skeleton. The body lifts both, and a part that starts
/// at the second one slides it instead.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn a_body_part_moves_apart_from_the_rest_on_the_gpu() {
    use rnkit_game::scene::{AnimatorGraph, AnimatorState, Model3D};
    let (mut doc, data) = crystal::parts();
    doc["nodes"][1]["children"] = serde_json::json!([2, 3]);
    let nodes = doc["nodes"].as_array_mut().unwrap();
    nodes.push(serde_json::json!({"name": "Twin", "mesh": 0}));
    for clip in doc["animations"].as_array_mut().unwrap() {
        clip["channels"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"sampler": 0, "target": {"node": 3, "path": "translation"}}));
    }
    let glb = crystal::encode(&doc, &data);
    let deadline = Instant::now() + Duration::from_secs(60);
    let green = |bone: Option<&str>| {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open(dir.path()).unwrap();
        let source = dir.path().join("twins.glb");
        std::fs::write(&source, &glb).unwrap();
        let asset = project.add_model("Twins.glb", &source).unwrap();
        let info = project.model_definition(&asset).unwrap();
        assert_eq!(info.bones, ["Crystal", "Stand", "Twin"]);
        let model = Model3D::from_info(asset, &info).unwrap();
        let mut graph = AnimatorGraph::new([AnimatorState::new("Lift", 0)], []);
        let bad = graph
            .clone()
            .part("Arm", "Elbow", [AnimatorState::new("Slide", 1)], []);
        let error = bad.clone().bind(&model, &info).unwrap_err();
        assert!(
            error.contains("Elbow") && error.contains("Crystal, Stand, Twin"),
            "{error}"
        );
        if let Some(bone) = bone {
            graph = graph.part("Arm", bone, [AnimatorState::new("Slide", 1)], []);
        }
        graph.bind(&model, &info).unwrap();
        let mut scene = SceneDocument::new("Twins").unwrap();
        scene
            .edit(|e| {
                let id = e.insert("Twins", None)?;
                e.node(id)?.set(Model3D::KEY, &model)?;
                e.node(id)?.set(AnimatorGraph::KEY, &graph)
            })
            .unwrap();
        scene.save(&project.file).unwrap();
        let mut editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
        editor.select(None).unwrap();
        let mut panel = Panel::mount(Viewport::factory(editor)());
        panel.edit(Command::Align(Vec3::Z));
        panel.edit(Command::Zoom(0.6));
        panel.edit(Command::Seek(60));
        let mut image = panel.readback(deadline);
        for _ in 0..14 {
            std::thread::sleep(Duration::from_millis(10));
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let name = format!("part-{}.png", bone.unwrap_or("none"));
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8()
                .save(std::path::Path::new(&folder).join(name))
                .unwrap();
        }
        // At rest, lifted, and slid. See the test that mixes both clips.
        [(199, 150), (199, 118), (231, 150)].map(|(x, y)| {
            let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
            g > r.saturating_add(25) && g > b.saturating_add(9)
        })
    };
    let both = green(None);
    let apart = green(Some("Twin"));
    let whole = green(Some("Stand"));
    eprintln!("STUDIO PART together {both:?} apart {apart:?} from the root {whole:?}");
    assert_eq!(both, [false, true, false]);
    assert_eq!(apart, [false, true, true]);
    assert_eq!(whole, [false, false, true]);
}

/// A stone at the end of two bones follows a goal, and returns without one.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn a_hand_reaches_its_goal_on_the_gpu() {
    use rnkit_game::scene::{Model3D, Reach, ReachKind};
    let (mut doc, data) = crystal::parts();
    // Upper and lower bone of one meter each, bent a little, with a stone.
    doc["nodes"] = serde_json::json!([
        {"name": "Upper", "children": [1]},
        {"name": "Lower", "children": [2], "translation": [0.1, -1.0, 0.0]},
        {"name": "Hand", "mesh": 0, "translation": [-0.1, -1.0, 0.0], "scale": [0.3, 0.3, 0.3]},
    ]);
    doc["scenes"] = serde_json::json!([{"nodes": [0]}]);
    doc["scene"] = serde_json::json!(0);
    doc.as_object_mut().unwrap().remove("animations");
    let glb = crystal::encode(&doc, &data);
    let deadline = Instant::now() + Duration::from_secs(60);
    let stone = |goal: Option<f32>, weight: f32| {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open(dir.path()).unwrap();
        let source = dir.path().join("arm.glb");
        std::fs::write(&source, &glb).unwrap();
        let asset = project.add_model("Arm.glb", &source).unwrap();
        let info = project.model_definition(&asset).unwrap();
        let model = Model3D::from_info(asset, &info).unwrap();
        let mut scene = SceneDocument::new("Arm").unwrap();
        scene
            .edit(|e| {
                let arm = e.insert("Arm", None)?;
                e.node(arm)?.set(Model3D::KEY, &model)?;
                e.node(arm)?.local.translation.y = -1.6;
                // Both places exist every time, so that the view stays the same.
                for x in [-0.4, 0.4] {
                    let id = e.insert("Goal", None)?;
                    e.node(id)?.local.translation = vec3(x, -3.1, 0.);
                    if goal == Some(x) {
                        let reach = Reach {
                            model: Some(arm),
                            weight,
                            ..Reach::new(ReachKind::Reach, "Hand")
                        };
                        e.node(id)?.set(Reach::KEY, reach)?;
                    }
                }
                Ok(())
            })
            .unwrap();
        scene.save(&project.file).unwrap();
        let mut editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
        editor.select(None).unwrap();
        let mut panel = Panel::mount(Viewport::factory(editor)());
        panel.edit(Command::Align(Vec3::Z));
        let mut image = panel.readback(deadline);
        for _ in 0..14 {
            std::thread::sleep(Duration::from_millis(10));
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let name = format!("reach-{}-{weight}.png", goal.unwrap_or(0.));
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8()
                .save(std::path::Path::new(&folder).join(name))
                .unwrap();
        }
        // Middle of the green stone.
        let (mut sum, mut count) = (Vec2::ZERO, 0.);
        for y in 0..image.height() {
            for x in 0..image.width() {
                let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
                // Not the green axis of the view.
                let gizmo = vec2(x as f32, y as f32).distance(vec2(311., 88.)) < 74.;
                if !gizmo && g > r.saturating_add(25) && g > b.saturating_add(9) {
                    sum += vec2(x as f32, y as f32);
                    count += 1.;
                }
            }
        }
        assert!(count > 20., "the stone is visible");
        sum / count
    };
    let rest = stone(None, 1.);
    let idle = stone(Some(0.4), 0.);
    let right = stone(Some(0.4), 1.);
    let left = stone(Some(-0.4), 1.);
    let half = stone(Some(0.4), 0.5);
    eprintln!("STUDIO REACH rest {rest} idle {idle} half {half} right {right} left {left}");
    assert!(rest.distance(idle) < 1.5);
    // The shoulder is in the middle of the picture.
    assert!((rest.x - 200.).abs() < 6.);
    // Both goals are at the same height, mirrored around the shoulder.
    assert!((right.y - left.y).abs() < 3. && right.y < rest.y - 10.);
    assert!(((right.x + left.x) * 0.5 - rest.x).abs() < 3.);
    assert!(rest.x + 3. < half.x && half.x < right.x - 3.);
}

/// A foot rises onto a step, and the hips sink so that it reaches a hole.
#[test]
#[ignore = "requires a working GPU with texture readback"]
fn a_foot_stands_on_uneven_ground_on_the_gpu() {
    use rnkit_game::scene::{Body, BodySpace, Model3D, Reach, ReachKind};
    let (mut doc, data) = crystal::parts();
    // Hips and a slightly bent leg of two meters. The foot is a stone.
    doc["nodes"] = serde_json::json!([
        {"name": "Hips", "children": [1], "translation": [0.0, 1.98, 0.0]},
        {"name": "Upper", "children": [2]},
        {"name": "Lower", "children": [3], "translation": [0.0, -0.99, 0.14]},
        {"name": "Foot", "mesh": 0, "translation": [0.0, -0.99, -0.14], "scale": [0.3, 0.3, 0.3]},
    ]);
    doc["scenes"] = serde_json::json!([{"nodes": [0]}]);
    doc["scene"] = serde_json::json!(0);
    doc.as_object_mut().unwrap().remove("animations");
    let glb = crystal::encode(&doc, &data);
    let deadline = Instant::now() + Duration::from_secs(60);
    let stone = |ground: f32, weight: f32| {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open(dir.path()).unwrap();
        let source = dir.path().join("arm.glb");
        std::fs::write(&source, &glb).unwrap();
        let asset = project.add_model("Arm.glb", &source).unwrap();
        let info = project.model_definition(&asset).unwrap();
        let model = Model3D::from_info(asset, &info).unwrap();
        let mut scene = SceneDocument::new("Arm").unwrap();
        scene
            .edit(|e| {
                let hero = e.insert("Hero", None)?;
                e.node(hero)?.set(Model3D::KEY, &model)?;
                let foot = e.insert("Foot", Some(hero))?;
                let reach = Reach {
                    weight,
                    ..Reach::new(ReachKind::Foot, "Foot")
                };
                e.node(foot)?.set(Reach::KEY, reach)?;
                let floor = e.insert("Floor", None)?;
                let node = e.node(floor)?;
                node.local.translation.y = ground - 0.5;
                let size = vec3(1., 1., 1.);
                node.set(Body::KEY, Body::fixed(BodySpace::Spatial).with_box(size))
            })
            .unwrap();
        scene.save(&project.file).unwrap();
        let mut editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
        editor.select(None).unwrap();
        let mut panel = Panel::mount(Viewport::factory(editor)());
        panel.edit(Command::Align(Vec3::Z));
        panel.edit(Command::Seek(60));
        let mut image = panel.readback(deadline);
        for _ in 0..14 {
            std::thread::sleep(Duration::from_millis(10));
            image = panel.readback(deadline);
        }
        if let Some(folder) = std::env::var_os("RNKIT_STUDIO_SHOTS") {
            let name = format!("foot-{ground}-{weight}.png");
            let copy = image.clone().try_into_dynamic().unwrap();
            copy.to_rgb8()
                .save(std::path::Path::new(&folder).join(name))
                .unwrap();
        }
        // Middle of the green stone.
        let (mut sum, mut count) = (Vec2::ZERO, 0.);
        for y in 0..image.height() {
            for x in 0..image.width() {
                let [r, g, b, _] = image.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
                // Not the green axis of the view.
                let gizmo = vec2(x as f32, y as f32).distance(vec2(311., 88.)) < 74.;
                if !gizmo && g > r.saturating_add(25) && g > b.saturating_add(9) {
                    sum += vec2(x as f32, y as f32);
                    count += 1.;
                }
            }
        }
        assert!(count > 20., "the stone is visible");
        sum / count
    };
    let flat = stone(0., 1.).y;
    let idle = stone(0.3, 0.).y;
    let step = stone(0.3, 1.).y;
    let hole = stone(-0.3, 1.).y;
    let deep = stone(-3., 1.).y;
    eprintln!("STUDIO FOOT flat {flat} idle {idle} step {step} hole {hole} deep {deep}");
    assert!((idle - flat).abs() < 0.5 && (deep - flat).abs() < 0.5);
    let (up, down) = (flat - step, hole - flat);
    assert!(up > 10. && (up - down).abs() < 3., "{up} {down}");
}

/// Megabytes of this process in memory, or 0 where it cannot be read.
fn memory() -> f64 {
    let id = std::process::id().to_string();
    let read = |program: &str, args: &[&str]| {
        let output = std::process::Command::new(program)
            .args(args)
            .stderr(std::process::Stdio::inherit())
            .output();
        output.map_or_else(
            |_| String::new(),
            |o| String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    };
    let bytes = if cfg!(target_os = "macos") {
        // What macOS counts for this process, with what it has compressed. The
        // resident size gets smaller whenever another program needs room.
        let text = read("/usr/bin/footprint", &["-f", "bytes", "-p", &id]);
        text.lines()
            .find_map(|line| line.split_once("Footprint:")?.1.split_whitespace().next())
            .and_then(|number| number.parse().ok())
    } else if cfg!(windows) {
        // Its own memory, also when it is not in RAM at the moment.
        let ask = format!("(Get-Process -Id {id}).PrivateMemorySize64");
        let text = read("powershell", &["-NoProfile", "-Command", &ask]);
        text.trim().parse().ok()
    } else {
        let text = read("ps", &["-o", "rss=", "-p", &id]);
        text.trim()
            .parse()
            .ok()
            .map(|kilobytes: f64| kilobytes * 1024.)
    };
    bytes.unwrap_or(0.) / (1024. * 1024.)
}

/// `RNKIT_STUDIO_ROUNDS=2000 cargo test ... a_long_session -- --ignored`
#[test]
#[ignore = "takes minutes, requires a working GPU"]
fn a_long_session_leaves_nothing_behind() {
    use rnkit_game::bevy::{asset::Assets, mesh::Mesh, pbr::StandardMaterial};
    use rnkit_game::scene::Model3D;
    let rounds: u32 = std::env::var("RNKIT_STUDIO_ROUNDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300);
    let dir = tempfile::tempdir().unwrap();
    let project = Project::open(dir.path()).unwrap();
    let source = dir.path().join("crystal.glb");
    std::fs::write(&source, crystal::glb()).unwrap();
    let asset = project.add_model("Crystal.glb", &source).unwrap();
    let info = project.model_definition(&asset).unwrap();
    let model = Model3D::from_info(asset, &info).unwrap();
    let mut scene = SceneDocument::new("Long").unwrap();
    scene
        .edit(|e| {
            let id = e.insert("Crystal", None)?;
            e.node(id)?.set(Model3D::KEY, &model)
        })
        .unwrap();
    scene.save(&project.file).unwrap();
    let editor = Editor::open(project, ViewMode::Spatial, TickRate::HZ_60).unwrap();
    let mut panel = Panel::mount(Viewport::factory(editor)());
    let count = |panel: &mut Panel| {
        let world = panel.app.world_mut();
        let entities = world.query::<()>().iter(world).count();
        [
            entities,
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<StandardMaterial>>().len(),
        ]
    };
    // Not every command answers with a new state.
    let push = |panel: &mut Panel, command| {
        assert!(panel.handle.send(command).is_ok());
        panel.app.update();
        panel.app.update();
    };
    let mut samples = Vec::new();
    let mut slowest = Duration::ZERO;
    let started = Instant::now();
    for round in 0..rounds {
        let begin = Instant::now();
        let shape = [Shape::Box, Shape::Sphere, Shape::Cylinder][round as usize % 3];
        let mut form = panel.edit(Command::Add(Some(shape), false)).form.unwrap();
        form.name = format!("Object {round}");
        let paint = form.primitive.as_mut().unwrap();
        paint.color = [(round % 251) as u8, (round % 83) as u8, 90];
        let keep = panel.edit(Command::Apply(Box::new(form)));
        assert_eq!(keep.tree.len(), 2);
        panel.edit(Command::Duplicate);
        panel.edit(Command::Undo);
        panel.edit(Command::Redo);
        push(&mut panel, Command::Orbit(vec2(3., 1.)));
        push(&mut panel, Command::Play);
        for _ in 0..4 {
            panel.app.update();
        }
        push(&mut panel, Command::Pause);
        push(&mut panel, Command::Step);
        push(&mut panel, Command::Stop);
        panel.edit(Command::Delete);
        let left = panel.edit(Command::Undo).tree.len();
        assert_eq!(left, 3, "round {round}");
        // A landscape that is made, changed, played and taken away.
        use rnkit_studio::{ObjectPreset, TerrainAction, TerrainBrush};
        let land = panel.edit(Command::Preset(ObjectPreset::Terrain));
        let ground = land.terrain.expect("the terrain is selected").id;
        for action in [
            TerrainAction::Hills,
            TerrainAction::Brush(TerrainBrush::Paint),
            TerrainAction::PaintSlopes,
            TerrainAction::Done,
        ] {
            push(&mut panel, Command::Terrain(ground, action));
        }
        panel.edit(Command::Undo);
        panel.edit(Command::Redo);
        for preset in [
            ObjectPreset::Water,
            ObjectPreset::Grass,
            ObjectPreset::Decal,
        ] {
            panel.edit(Command::Preset(preset));
        }
        push(&mut panel, Command::Play);
        for _ in 0..4 {
            panel.app.update();
        }
        push(&mut panel, Command::Stop);
        // Back to the model alone.
        panel.edit(Command::Delete);
        let rest = panel.edit(Command::Undo).tree;
        let extra: Vec<_> = rest.iter().skip(1).map(|n| n.id).collect();
        for id in extra {
            panel.edit(Command::Select(id));
            panel.edit(Command::Delete);
        }
        slowest = slowest.max(begin.elapsed());
        if round % (rounds / 6).max(1) == 0 || round + 1 == rounds {
            for _ in 0..12 {
                panel.app.update();
            }
            let sample = (round, count(&mut panel), memory());
            eprintln!(
                "STUDIO LONG round {:>5}   entities, meshes, materials {:?}   {:.0} MB   {:.0?} so far, slowest round {slowest:.0?}",
                sample.0,
                sample.1,
                sample.2,
                started.elapsed()
            );
            slowest = Duration::ZERO;
            samples.push(sample);
        }
    }
    let (early, late) = (&samples[1], samples.last().unwrap());
    assert_eq!(early.1, late.1, "nothing piles up");
}
