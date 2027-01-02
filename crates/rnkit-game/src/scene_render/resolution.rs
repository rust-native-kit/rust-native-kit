//! Draws the 3D scene with fewer pixels and shows it in full resolution, by
//! choice or whenever the graphics card cannot hold the frame rate. The HUD
//! always stays sharp.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget, visibility::RenderLayers},
    render::{
        camera::MipBias,
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    },
    window::{PrimaryWindow, WindowRef},
};
use rnkit_gpu::NativeImageTarget;
mod pass;

/// How many pixels a 3D scene draws. The picture is rebuilt from several
/// frames, and looks close to a full one from about 0.6.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub enum SceneResolution {
    #[default]
    Full,
    /// Part of the width and height, 0.33 to 1.
    Scale(f32),
    /// As many as this frame rate allows, from half to full resolution. Never
    /// more than the `DisplayRate` of a phone, so infinity follows it.
    Auto { fps: f32 },
}

/// What is drawn right now, for a settings screen or a test.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct SceneScale(pub(super) f32);
impl SceneScale {
    pub fn get(self) -> f32 {
        self.0
    }
}

const STEPS: [f32; 6] = [1., 0.87, 0.77, 0.67, 0.58, 0.5];
/// Frames that decide together, about half a second.
const WINDOW: u32 = 30;

/// Shares of a frame that the graphics card may work, where that is known:
/// when to draw fewer pixels, and how much may then be left to do. A phone also
/// has to stay cool, and an iPhone 17 missed more pictures above this.
const BUSY: f32 = if cfg!(target_os = "ios") { 0.72 } else { 0.85 };
const ROOM: f32 = if cfg!(target_os = "ios") { 0.6 } else { 0.72 };

/// Finds the highest step that holds the frame rate. Often it only knows the
/// time between frames, so it also notices when the card is not to blame.
struct Governor {
    /// Seconds of graphics work in this window.
    work: f32,
    step: usize,
    frames: u32,
    time: f32,
    /// Seconds without a problem, and how many to wait before trying more.
    calm: f32,
    patience: f32,
    /// It just tried one step more.
    trying: bool,
    /// Step and interval when frames became slow. A display shows each frame
    /// for a whole number of refreshes, so a single step often changes
    /// nothing and only the lowest one tells whether pixels matter.
    start: Option<(usize, f32)>,
    /// Seconds to leave the resolution alone, now and next time.
    rest: f32,
    next_rest: f32,
}
impl Default for Governor {
    fn default() -> Self {
        Self {
            work: 0.,
            step: 0,
            frames: 0,
            time: 0.,
            calm: 0.,
            patience: 4.,
            trying: false,
            start: None,
            rest: 0.,
            next_rest: 20.,
        }
    }
}
impl Governor {
    /// `work` are seconds of graphics work since the last call, if known.
    fn frame(&mut self, seconds: f32, work: Option<f32>, fps: f32) -> f32 {
        // A pause, a loading screen or a moved window says nothing.
        if seconds > 0.25 || seconds <= 0. {
            (self.frames, self.time, self.work) = (0, 0., 0.);
            return STEPS[self.step];
        }
        self.frames += 1;
        self.time += seconds;
        self.work += work.unwrap_or(0.);
        self.rest = (self.rest - seconds).max(0.);
        if self.frames >= WINDOW {
            let each = |sum: f32| sum / self.frames as f32;
            let (interval, work) = (each(self.time), each(self.work));
            let goal = 1. / fps.clamp(10., 500.);
            if work > 0. {
                self.decide_by_work(interval, work, goal);
            } else {
                self.decide(interval, goal);
            }
            (self.frames, self.time, self.work) = (0, 0., 0.);
        }
        STEPS[self.step]
    }
    /// Nothing is tried out. Work grows at most with the number of pixels.
    fn decide_by_work(&mut self, interval: f32, work: f32, goal: f32) {
        let now = STEPS[self.step];
        let at = |step: usize| work * (STEPS[step] / now).powi(2);
        // Late with much less work is the fault of something else.
        let late = interval > goal * 1.08 && work > goal * ROOM * 0.85;
        if work > goal * BUSY || late {
            self.calm = 0.;
            let fits = (self.step + 1..STEPS.len()).find(|s| at(*s) <= goal * ROOM);
            self.step = fits.unwrap_or(STEPS.len() - 1);
            return;
        }
        self.calm += self.time;
        if self.step > 0 && self.calm >= 2. && at(self.step - 1) <= goal * ROOM {
            self.calm = 0.;
            self.step -= 1;
        }
    }
    fn decide(&mut self, interval: f32, goal: f32) {
        let last = STEPS.len() - 1;
        let tried = std::mem::take(&mut self.trying);
        if interval <= goal * 1.08 {
            self.start = None;
            if tried {
                self.patience = (self.patience * 0.5).max(4.);
            }
            self.calm += self.time;
            if self.step > 0 && self.calm >= self.patience {
                self.calm = 0.;
                self.trying = true;
                self.step -= 1;
            }
            return;
        }
        self.calm = 0.;
        if tried {
            self.step += 1;
            self.patience = (self.patience * 2.).min(60.);
            return;
        }
        if self.rest > 0. {
            return;
        }
        let (step, before) = *self.start.get_or_insert((self.step, interval));
        if self.step < last {
            // Far too slow deserves more than one step.
            let steps = if interval > goal * 1.6 { 2 } else { 1 };
            self.step = (self.step + steps).min(last);
        } else if interval > before * 0.9 {
            // Fewer pixels changed nothing. Something else is slow.
            self.step = step;
            self.start = None;
            self.rest = self.next_rest;
            self.next_rest = (self.next_rest * 2.).min(120.);
        }
    }
}

/// The camera that shows the small picture of the scene in full size.
#[derive(Component, Clone)]
pub(super) struct Screen {
    eye: Entity,
    image: Handle<Image>,
    /// Put together from several frames.
    steady: bool,
}
/// On a scene camera whose frames are put together by [`Screen`].
#[derive(Component)]
#[require(
    bevy::render::camera::TemporalJitter,
    MipBias,
    bevy::core_pipeline::prepass::DepthPrepass,
    bevy::core_pipeline::prepass::MotionVectorPrepass
)]
pub(super) struct Gathered;

pub(super) fn install(app: &mut App) {
    // A phone has more pixels than it can draw for long without getting hot.
    if app.world().contains_resource::<crate::host::DisplayRate>()
        && !app.world().contains_resource::<SceneResolution>()
    {
        app.insert_resource(SceneResolution::Auto { fps: f32::INFINITY });
    }
    app.init_resource::<SceneResolution>()
        .insert_resource(SceneScale(1.));
    if !app.is_plugin_added::<bevy::render::RenderPlugin>() {
        return;
    }
    pass::install(app);
    app.add_systems(First, choose).add_systems(
        PostUpdate,
        resize
            .before(NativeImageTarget::redirect)
            .before(CameraUpdateSystems),
    );
}

fn choose(
    wanted: Res<SceneResolution>,
    time: Option<Res<Time<Real>>>,
    ready: Res<pass::Ready>,
    rate: Option<Res<crate::host::DisplayRate>>,
    queue: Option<Res<bevy::render::renderer::RenderQueue>>,
    mut governor: Local<Governor>,
    mut busy: Local<Option<f64>>,
    mut scale: ResMut<SceneScale>,
) {
    let next = match *wanted {
        // Showing nothing while a shader compiles would flash.
        _ if !ready.get() => 1.,
        SceneResolution::Full => 1.,
        SceneResolution::Scale(s) if s.is_finite() => s.clamp(0.33, 1.),
        SceneResolution::Scale(_) => 1.,
        SceneResolution::Auto { fps } => {
            if wanted.is_changed() {
                *governor = Governor::default();
            }
            // A resting phone shows fewer. That is no reason for less detail.
            let fps = rate.map_or(fps, |rate| fps.min(rate.current() as f32));
            let total = queue.as_deref().and_then(gpu_busy);
            let before = std::mem::replace(&mut *busy, total);
            let work = total.zip(before).map(|(a, b)| (a - b) as f32);
            governor.frame(time.map_or(0., |t| t.delta_secs()), work, fps)
        }
    };
    scale.set_if_neq(SceneScale(next));
}

/// Seconds of graphics work so far, where the system tells.
fn gpu_busy(queue: &bevy::render::renderer::RenderQueue) -> Option<f64> {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    return rnkit_game_apple::gpu_busy(queue);
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _ = queue;
        None
    }
}

fn image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
    image
}

type Eye<'a> = (
    Entity,
    &'a mut Camera,
    &'a mut RenderTarget,
    &'a mut Projection,
    Option<&'a mut MipBias>,
    Has<Gathered>,
);
fn resize(
    scale: Res<SceneScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut eyes: Query<Eye, With<SceneEye>>,
    mut screens: Query<(Entity, &mut Screen, &mut Camera), Without<SceneEye>>,
    mut size_now: Local<UVec2>,
) {
    let Ok((eye, mut camera, mut target, mut projection, bias, steady)) = eyes.single_mut() else {
        return;
    };
    let full = windows
        .single()
        .map_or(UVec2::ZERO, |window| window.physical_size());
    let size = (full.as_vec2() * scale.0)
        .round()
        .as_uvec2()
        .max(UVec2::splat(16));
    let small = scale.0 < 1. && camera.is_active && full.min_element() >= 32;
    let mut screen = screens.single_mut().ok();
    if !small {
        if let Some((screen, ..)) = screen {
            commands.entity(screen).despawn();
            *target = RenderTarget::Window(WindowRef::Primary);
            projection.set_changed();
            camera.order = 0;
            *size_now = UVec2::ZERO;
        }
        return;
    }
    let factor = size.y as f32 / full.y as f32;
    if let Some(mut bias) = bias
        && steady
        && bias.0 != factor.log2()
    {
        bias.0 = factor.log2();
    }
    if let Some((_, screen, _)) = &mut screen
        && screen.steady != steady
    {
        screen.steady = steady;
    }
    if *size_now == size && screen.is_some() {
        return;
    }
    *size_now = size;
    let points = windows
        .single()
        .map_or(1., |window| window.height())
        .max(1.);
    let handle = match &screen {
        Some((_, screen, _)) => {
            // Same handle, so that both cameras go on without a gap.
            let handle = screen.image.clone();
            let _ = images.insert(handle.id(), image(size));
            handle
        }
        None => images.add(image(size)),
    };
    *target = RenderTarget::Image(ImageRenderTarget {
        handle: handle.clone(),
        scale_factor: size.y as f32 / points,
    });
    projection.set_changed();
    if screen.is_none() {
        camera.order = -1;
        commands.spawn((
            Camera2d,
            Camera::default(),
            Msaa::Off,
            // It has nothing to draw by itself.
            RenderLayers::none(),
            Screen {
                eye,
                image: handle,
                steady,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays `seconds` on a device that needs `cpu` and `gpu` milliseconds at
    /// full resolution, shown at 60 Hz. Returns the scale and slow frames.
    fn play(g: &mut Governor, seconds: f32, cpu: f32, gpu: f32) -> (f32, u32) {
        let (mut time, mut late) = (0., 0);
        let mut scale = STEPS[g.step];
        while time < seconds {
            let work = cpu.max(gpu * (0.15 + 0.85 * scale * scale)) / 1000.;
            let dt = (work * 60.).ceil().max(1.) / 60.;
            late += u32::from(dt > 0.017);
            scale = g.frame(dt, None, 60.);
            time += dt;
        }
        (scale, late)
    }
    #[test]
    fn resolution_drops_only_as_far_as_the_frame_rate_needs_and_returns() {
        let mut g = Governor::default();
        assert_eq!(play(&mut g, 30., 5., 10.).0, 1.);
        // Too much for this device. 0.67 is the highest that fits.
        let (scale, _) = play(&mut g, 20., 5., 28.);
        assert!((0.58..=0.77).contains(&scale), "{scale}");
        // Trying more again and again must not be visible as stutter.
        let (_, late) = play(&mut g, 300., 5., 28.);
        assert!(late < 300 * 60 / 50, "{late} late frames");
        // The heavy place is over.
        assert_eq!(play(&mut g, 120., 5., 8.).0, 1.);
    }
    #[test]
    fn known_work_is_kept_away_from_the_limit_without_trying() {
        let mut g = Governor::default();
        // Milliseconds of the card at full resolution, and the frame rate.
        let mut play = |gpu: f32, fps: f32| {
            let (mut worst, mut scale) = (0_f32, STEPS[g.step]);
            for frame in 0..1800 {
                let work = gpu * (0.15 + 0.85 * scale * scale) / 1000.;
                // The first second may still be too much.
                if frame > 60 {
                    worst = worst.max(work * fps);
                }
                scale = g.frame(1. / fps, Some(work), fps);
            }
            (scale, worst)
        };
        let (scale, worst) = play(6., 60.);
        assert!(scale == 1. && worst < 0.37, "{scale} {worst}");
        let (scale, worst) = play(10.7, 120.);
        assert!((0.58..=0.77).contains(&scale), "{scale}");
        assert!(worst < BUSY, "{worst}");
        // Lighter again. It returns and still keeps its distance.
        let (scale, worst) = play(5., 120.);
        assert_eq!(scale, 1.);
        assert!(worst < BUSY, "{worst}");
    }
    #[test]
    fn a_slow_simulation_does_not_blur_the_picture() {
        let mut g = Governor::default();
        play(&mut g, 10., 25., 8.);
        let mut sum = 0.;
        for _ in 0..100 {
            sum += play(&mut g, 1., 25., 8.).0;
        }
        assert!(sum / 100. > 0.93, "{sum}");
    }
}
