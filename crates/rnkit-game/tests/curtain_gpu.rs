//! The curtain between two levels covers text, and captions have colors.
#![cfg(all(feature = "2d", feature = "window", any(windows, target_os = "macos")))]
use bevy::{
    camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget},
    prelude::*,
    render::{
        RenderPlugin,
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::{ExitCondition, PrimaryWindow},
};
use rnkit_game::{
    FrameTime, GameContext, GameScene, SceneRunner, Session, TickRate,
    gpu::NativeImageTarget,
    scene::{ChangeStyle, Curtain, SceneChange},
    sprites::Draw2D,
    ui::{Hud, Insets, Widget, WidgetKind, WidgetNode, WidgetTree},
};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

const SIZE: Vec2 = vec2(320., 192.);
struct Stage {
    ui: WidgetTree,
    curtain: Curtain,
}
impl GameScene for Stage {
    type Command = ();
    type Event = ();
    fn update(&mut self, _: &mut GameContext<Self>) {}
    fn present(&self, draw: &mut Draw2D, _: FrameTime) {
        draw.clear(Color::srgb_u8(20, 90, 200));
        rnkit_game::ui::draw_hud(&self.ui, draw);
        self.curtain.draw(draw, 1.);
    }
}
struct Photo(Image);
impl Photo {
    fn at(&self, x: u32, y: u32) -> [u8; 3] {
        let [r, g, b, _] = self.0.get_color_at(x, y).unwrap().to_srgba().to_u8_array();
        [r, g, b]
    }
    fn count(&self, part: std::ops::Range<u32>, like: impl Fn([u8; 3]) -> bool) -> usize {
        let all = part.flat_map(|x| (60..132).map(move |y| (x, y)));
        all.filter(|&(x, y)| like(self.at(x, y))).count()
    }
}

#[test]
#[ignore = "requires a 2D adapter with a working readback path"]
fn the_curtain_covers_text_and_captions_have_colors() {
    let caption = Widget {
        kind: WidgetKind::Label,
        label: "[#ff2020]WWW[/]WWW".into(),
        anchor: Vec2::splat(0.5),
        pivot: Vec2::splat(0.5),
        offset: Vec2::ZERO,
        size: vec2(300., 80.),
        font_size: 40.,
        text_color: [255; 3],
        ..Widget::default()
    };
    let mut ui = WidgetTree::new([WidgetNode::new(1, caption)]).unwrap();
    ui.layout(Hud::new(SIZE, Insets::default(), 1.).unwrap())
        .unwrap();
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
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .disable::<PipelinedRenderingPlugin>(),
    );
    let mut window = Window::default();
    window.resolution.set(SIZE.x, SIZE.y);
    app.world_mut().spawn((window, PrimaryWindow));
    SceneRunner::new(Stage {
        ui,
        curtain: Curtain::default(),
    })
    .mount(&mut app);
    app.add_systems(
        PostUpdate,
        NativeImageTarget::redirect.before(CameraUpdateSystems),
    );
    app.finish();
    app.cleanup();
    let mut image = Image::new_target_texture(
        SIZE.x as u32,
        SIZE.y as u32,
        TextureFormat::Bgra8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let target = RenderTarget::Image(ImageRenderTarget {
        handle: handle.clone(),
        scale_factor: 1.,
    });
    app.insert_resource(NativeImageTarget {
        texture: handle,
        scale: 1.,
    });
    let mut photo = |style: Option<(ChangeStyle, u32)>, name: &str| {
        let mut game = app
            .world_mut()
            .resource_mut::<Session<SceneRunner<Stage>>>();
        let curtain = &mut game.game.scene.curtain;
        *curtain = Curtain::default();
        if let Some((style, ticks)) = style {
            let change = SceneChange {
                color: [10, 200, 30],
                ..SceneChange::new(style, 1.)
            };
            curtain.close("next", change);
            for _ in 0..ticks {
                curtain.step(TickRate::HZ_60);
            }
        }
        for _ in 0..4 {
            app.update();
        }
        let (tx, rx) = mpsc::sync_channel(1);
        app.world_mut().spawn(Screenshot(target.clone())).observe(
            move |event: On<ScreenshotCaptured>| {
                let _ = tx.try_send(event.image.clone());
            },
        );
        let limit = Instant::now() + Duration::from_secs(20);
        let image = loop {
            app.update();
            if let Ok(image) = rx.try_recv() {
                break image;
            }
            assert!(Instant::now() < limit, "no picture");
            std::thread::sleep(Duration::from_millis(2));
        };
        if let Some(dir) = std::env::var_os("RNKIT_PICTURES") {
            let path = std::path::Path::new(&dir).join(format!("curtain-{name}.png"));
            let picture = image.clone().try_into_dynamic().unwrap();
            picture.to_rgb8().save(path).unwrap();
        }
        Photo(image)
    };
    let back = [20, 90, 200];
    let green = [10, 200, 30];
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 8);
    let red = |c: [u8; 3]| c[0] > 200 && c[1] < 90 && c[2] < 90;
    let white = |c: [u8; 3]| c.iter().all(|v| *v > 220);

    let open = photo(None, "open");
    assert!(near(open.at(4, 4), back));
    assert!(open.count(0..160, red) > 100 && open.count(160..320, red) < 30);
    assert!(open.count(160..320, white) > 100 && open.count(0..150, white) < 30);

    // Closed, nothing of the text is left.
    for style in [ChangeStyle::Fade, ChangeStyle::Circle, ChangeStyle::Wipe] {
        let shut = photo(Some((style, 30)), "shut");
        assert_eq!(shut.count(0..320, |c| !near(c, green)), 0, "{style:?}");
    }
    let circle = photo(Some((ChangeStyle::Circle, 17)), "circle");
    assert!(near(circle.at(4, 4), green) && near(circle.at(160, 70), back));
    assert!(circle.count(0..320, red) > 20);
    let wipe = photo(Some((ChangeStyle::Wipe, 15)), "wipe");
    assert!(near(wipe.at(4, 4), green) && near(wipe.at(316, 4), back));
    assert!(wipe.count(0..150, red) == 0 && wipe.count(170..320, white) > 100);
    let fade = photo(Some((ChangeStyle::Fade, 15)), "fade").at(4, 4);
    assert!(fade[1] > 110 && fade[1] < 195, "{fade:?}");
    // And everything is back afterwards.
    assert!(near(photo(None, "again").at(4, 4), back));
}
