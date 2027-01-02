// Included by the instrumented iOS host in diagnostics/ios.patch.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize as Count, Ordering::Relaxed};
struct Measured;
static RUST_BYTES: Count = Count::new(0);
static RUST_OBJECTS: Count = Count::new(0);
#[global_allocator]
static HEAP: Measured = Measured;
// SAFETY: allocations and deallocations use System with the caller's exact
// pointers and layouts. Updating counters cannot allocate or unwind.
unsafe impl GlobalAlloc for Measured {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            RUST_BYTES.fetch_add(layout.size(), Relaxed);
            RUST_OBJECTS.fetch_add(1, Relaxed);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            RUST_BYTES.fetch_add(layout.size(), Relaxed);
            RUST_OBJECTS.fetch_add(1, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        RUST_BYTES.fetch_sub(layout.size(), Relaxed);
        RUST_OBJECTS.fetch_sub(1, Relaxed);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, size) };
        if !q.is_null() {
            RUST_BYTES.fetch_add(size.wrapping_sub(layout.size()), Relaxed);
        }
        q
    }
}
use rnkit_game::bevy::{
    ecs as bevy_ecs,
    prelude::Resource,
    render::{RenderApp, renderer::RenderInstance},
};
static MAIN: Count = Count::new(0);
static RENDER: Count = Count::new(0);
static LIVE: Count = Count::new(0);
static OPENED: Count = Count::new(0);
static DIMENSION: Count = Count::new(0);
static BEFORE: Count = Count::new(0);
static AT_CLOSE: Count = Count::new(0);
static RELEASE_FRAME: Count = Count::new(0);
static CREATING: Count = Count::new(0);
static GPU_TOTAL: Count = Count::new(0);
static AUTO_CLOCK: Count = Count::new(0);
static CLOCK_TICKS: Count = Count::new(0);
static CLOCK_OBSERVERS: Count = Count::new(0);
static HELD_IN_CLOSE: Count = Count::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn qa_enable_auto_clock() {
    AUTO_CLOCK.store(1, Relaxed);
}

#[unsafe(no_mangle)]
pub extern "C" fn qa_clock(index: usize) -> usize {
    [&HELD_IN_CLOSE, &CLOCK_OBSERVERS, &CLOCK_TICKS][index].load(Relaxed)
}

// The marker is captured by the actual game_view callback. Counting the
// Swift sampling display link instead would miss a retained Rust closure.
#[screen]
fn clock_screen(mode: Mode) -> impl View {
    let marker = Mark::new(&CLOCK_OBSERVERS);
    rnkit_game::apple::game_view(
        move |app| {
            rnkit_gallery::install(app, mode);
            register(app, mode);
        },
        move |world| {
            let _held = &marker;
            CLOCK_TICKS.store(world.resource::<Session<Board>>().ticks as usize, Relaxed);
        },
    )
    .fill()
}

#[derive(Resource)]
struct Mark(&'static Count);
impl Mark {
    fn new(v: &'static Count) -> Self {
        v.fetch_add(1, Relaxed);
        Self(v)
    }
}
impl Drop for Mark {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Relaxed);
    }
}
thread_local! {
    static TRACK: std::cell::RefCell<Option<RenderInstance>> =
        const { std::cell::RefCell::new(None) };
}
fn register(app: &mut rnkit_game::bevy::prelude::App, mode: Mode) {
    use rnkit_game::bevy::{
        prelude::*,
        render::{
            Render, RenderSystems,
            render_resource::{CachedPipelineState, PipelineCache},
        },
    };
    DIMENSION.store(if matches!(mode, Mode::Harbor) { 2 } else { 3 }, Relaxed);
    CREATING.store(0, Relaxed);
    OPENED.fetch_add(1, Relaxed);
    app.insert_resource(Mark::new(&MAIN));
    let renderer = app.sub_app_mut(RenderApp);
    renderer.insert_resource(Mark::new(&RENDER));
    renderer.add_systems(
        Render,
        (|cache: Res<PipelineCache>| {
            let busy = cache
                .pipelines()
                .filter(|p| matches!(p.state, CachedPipelineState::Creating(_)))
                .count();
            CREATING.store(busy, Relaxed);
        })
        .after(RenderSystems::Render),
    );
    renderer.add_systems(
        rnkit_game::bevy::render::RenderStartup,
        |world: &mut rnkit_game::bevy::prelude::World| {
            let instance = world.resource::<RenderInstance>().clone();
            TRACK.with(|t| t.replace(Some(instance)));
        },
    );
}
fn owned() -> usize {
    let r = TRACK.with_borrow(|slot| {
        slot.as_ref()
            .expect("renderer registered")
            .generate_report()
            .expect("wgpu report")
    });
    let h = r.hub;
    let mut live = r.surfaces.num_kept_from_user;
    macro_rules! sum {($($x:ident),*)=>{{$(live+=h.$x.num_kept_from_user;)*}}}
    sum!(
        devices,
        queues,
        adapters,
        textures,
        buffers,
        texture_views,
        samplers,
        bind_groups,
        shader_modules,
        compute_pipelines,
        render_pipelines,
        bind_group_layouts,
        pipeline_layouts,
        command_encoders,
        command_buffers,
        query_sets,
        external_textures,
        pipeline_caches,
        render_bundles,
        compute_passes,
        render_passes,
        render_bundle_encoders
    );
    live
}

// Dropping a view cancels its pipeline tasks. A task in a driver call can
// finish after Drop returns. Keep only the reporting instance until zero or
// callback 120. Record the count at callback ten even on a slow close.
// The checker still flags a late drain. Never block the UI on a driver call.
#[unsafe(no_mangle)]
pub extern "C" fn qa_poll(frame: usize) {
    if LIVE.load(Relaxed) != 0 {
        let left = owned();
        LIVE.store(left, Relaxed);
        if left == 0 {
            RELEASE_FRAME.store(frame, Relaxed);
        }
        if left == 0 || frame == 120 {
            TRACK.with(|t| t.take());
        }
    }
    if frame == 10 {
        GPU_TOTAL.fetch_add(LIVE.load(Relaxed), Relaxed);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn qa_measure(i: usize) -> usize {
    [
        &RUST_BYTES,
        &RUST_OBJECTS,
        &MAIN,
        &RENDER,
        &OPENED,
        &LIVE,
        &GPU_TOTAL,
        &DIMENSION,
        &BEFORE,
        &AT_CLOSE,
        &RELEASE_FRAME,
        &CREATING,
    ][i]
        .load(Relaxed)
}
