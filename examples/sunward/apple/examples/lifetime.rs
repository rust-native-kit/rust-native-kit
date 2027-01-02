//! Alternate two games in the same AppKit window. Run the lifetime example
//! with a new TSV path and an optional number of cycles. Use a clean output directory.
#![deny(unsafe_op_in_unsafe_fn)]
#[cfg(target_os = "macos")]
mod mac {
    use objc2::{MainThreadMarker, rc::Weak, runtime::AnyObject};
    use objc2_app_kit::{NSApplication, NSEvent, NSEventType, NSView};
    use objc2_quartz_core::CAMetalLayer;
    use rnkit_gallery::model::{Board, Mode};
    use rnkit_game::apple::game_view;
    use rnkit_game::{Session, native::frame_clock};
    use rust_native::{macos::NativeExt, prelude::*};
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize as Count, Ordering::Relaxed};
    use std::{
        cell::{Cell, RefCell},
        fs::File,
        io::Write,
        path::PathBuf,
        rc::Rc,
        time::Instant,
    };
    struct Measured;
    static RUST_BYTES: Count = Count::new(0);
    static RUST_OBJECTS: Count = Count::new(0);
    #[global_allocator]
    static HEAP: Measured = Measured;
    // SAFETY: Every pointer and layout is passed to System unchanged. Bookkeeping
    // uses atomics only. Failed allocations leave the original counters intact.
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
    static OPENED: Count = Count::new(0);
    static OBSERVERS: Count = Count::new(0);

    #[derive(Clone, Copy, Default)]
    struct Playback {
        frames: u32,
        ticks: u64,
        first: Option<(Instant, u64, u128)>,
        elapsed_us: u128,
        game_us: u128,
    }

    impl Playback {
        fn observe(mut self, ticks: u64, game_us: u128) -> Self {
            let now = Instant::now();
            self.frames += 1;
            self.ticks = ticks;
            if ticks > 0 {
                // The two long mounts include a 60-frame renderer warmup.
                if self.frames == 60 {
                    self.first = None;
                }
                let (start, _, initial_us) = self.first.get_or_insert((now, ticks, game_us));
                self.elapsed_us = now.duration_since(*start).as_micros();
                self.game_us = game_us - *initial_us;
            }
            self
        }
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
     static TRACK:std::cell::RefCell<Option<RenderInstance>>=const{std::cell::RefCell::new(None)};
    }
    fn register(app: &mut rnkit_game::bevy::prelude::App) {
        OPENED.fetch_add(1, Relaxed);
        app.insert_resource(Mark::new(&MAIN));
        let renderer = app.sub_app_mut(RenderApp);
        renderer.insert_resource(Mark::new(&RENDER));
        renderer.add_systems(
            rnkit_game::bevy::render::RenderStartup,
            |world: &mut rnkit_game::bevy::prelude::World| {
                let instance = world.resource::<RenderInstance>().clone();
                TRACK.with(|t| t.replace(Some(instance)));
            },
        );
    }
    fn inspect(closed: bool) -> usize {
        let instance = TRACK
            .with(|t| if closed { t.take() } else { t.borrow().clone() })
            .expect("a frame must have rendered");
        let r = instance.generate_report().expect("wgpu report");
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

    thread_local! {
        static VIEWS: RefCell<Vec<Weak<NSView>>> = const { RefCell::new(Vec::new()) };
        static LAYERS: RefCell<Vec<Weak<AnyObject>>> = const { RefCell::new(Vec::new()) };
    }

    fn observe_layer(index: usize) {
        VIEWS.with_borrow(|views| {
            let view = views[index].load().expect("mounted NSView");
            let layer = view.layer().expect("layer-backed game view");
            assert!(
                layer.downcast_ref::<CAMetalLayer>().is_some(),
                "game must use its own Metal backing layer"
            );
            LAYERS.with_borrow_mut(|layers| layers[index] = Weak::new(&layer));
        });
    }

    #[screen]
    pub fn home() -> impl View {
        let path = PathBuf::from(std::env::args_os().nth(1).expect("provide a new TSV path"));
        let total = std::env::args()
            .nth(2)
            .map(|s| s.parse::<usize>().expect("cycle count"))
            .unwrap_or(100);
        assert!((2..=2000).contains(&total));
        let mut file = File::create_new(&path).expect("cannot create a new report");
        writeln!(file, "cycle\tmode\tframes\tticks\tbefore_gpu\tafter_gpu\tmain_worlds\trender_worlds\tviews\tlast_view\tin_window\tlayers\trust_allocations\trust_bytes\telapsed_ms\tobservers\tactive_us\tactive_ticks\tgame_us").unwrap();
        // objc2's Weak stores a pointer in a Box. Allocate every probe up front.
        VIEWS.with_borrow_mut(|v| v.resize_with(total, Weak::default));
        LAYERS.with_borrow_mut(|v| v.resize_with(total, Weak::default));
        let visible = state(|| true);
        let observed = Rc::new(Cell::new(Playback::default()));
        let observation = observed.clone();
        let mut closed = 0usize;
        let mut last = Playback::default();
        let mut before = 0;
        let mut idle = 0u32;
        let start = Instant::now();
        // Only the mounted game drives its frames. This separate screen
        // timer observes progress and waits for teardown between mounts.
        frame_clock(move |_| {
            if visible.get() {
                last = observation.get();
                let limit = if closed < 2 { 660 } else { 8 };
                if last.frames >= limit && last.ticks >= 4 {
                    assert_eq!(OPENED.load(Relaxed), closed + 1);
                    assert_eq!((MAIN.load(Relaxed), RENDER.load(Relaxed)), (1, 1));
                    assert_eq!(OBSERVERS.load(Relaxed), 1);
                    observe_layer(closed);
                    before = inspect(false);
                    assert!(before > 0);
                    visible.set(false);
                }
                return true;
            }
            idle += 1;
            // Give the native hierarchy time to detach and drain autoreleased objects.
            if idle < if closed + 1 == total { 120 } else { 10 } {
                return true;
            }
            closed += 1;
            let gpu = inspect(true);
            let mode = if !closed.is_multiple_of(2) {
                "2D"
            } else {
                "3D"
            };
            let mut views = 0;
            let mut last_view = 0;
            let mut in_window = 0;
            VIEWS.with_borrow(|list| {
                for (i, weak) in list.iter().enumerate().take(closed) {
                    if let Some(view) = weak.load() {
                        views += 1;
                        last_view = i + 1;
                        in_window += usize::from(view.window().is_some());
                    }
                }
            });
            let layers = LAYERS.with_borrow(|list| {
                list.iter()
                    .take(closed)
                    .filter(|v| v.load().is_some())
                    .count()
            });
            let main = MAIN.load(Relaxed);
            let render = RENDER.load(Relaxed);
            let observers = OBSERVERS.load(Relaxed);
            let Playback {
                frames,
                ticks,
                first,
                elapsed_us,
                game_us,
            } = last;
            let active_ticks = ticks - first.expect("the session advanced").1;
            let objects = RUST_OBJECTS.load(Relaxed);
            let bytes = RUST_BYTES.load(Relaxed);
            let elapsed = start.elapsed().as_millis();
            writeln!(file, "{closed}\t{mode}\t{frames}\t{ticks}\t{before}\t{gpu}\t{main}\t{render}\t{views}\t{last_view}\t{in_window}\t{layers}\t{objects}\t{bytes}\t{elapsed}\t{observers}\t{elapsed_us}\t{active_ticks}\t{game_us}").unwrap();
            assert_eq!(
                observers, 0,
                "display observer retained after close {closed}"
            );
            if closed == total {
                file.flush().unwrap();
                let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
                app.stop(None);
                // A timer fires between AppKit events. Wake the event loop
                // once so it can return and the host can close normally.
                let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
                    NSEventType::ApplicationDefined, Default::default(), objc2_app_kit::NSEventModifierFlags::empty(),
                    0.0, 0, None, 0, 0, 0,
                ).expect("application wake event");
                app.postEvent_atStart(&event, true);
                return false;
            }
            observation.set(Playback::default());
            idle = 0;
            visible.set(true);
            true
        });
        col! {
            text("RNKit  /  View lifetime"),
            when(move || visible.get(), move || {
                let levels = path.with_extension("levels");
                let playback = observed.clone();
                let observer = Mark::new(&OBSERVERS);
                game_view(move |app| {
                        let mode = if OPENED.load(Relaxed).is_multiple_of(2) {
                            Mode::Harbor
                        } else {
                            Mode::Grove
                        };
                        rnkit_gallery::install_with_levels(app, mode, levels.clone());
                        register(app);
                    }, move |world| {
                        let _held_for_mount = &observer;
                        let ticks = world.resource::<Session<Board>>().ticks;
                        use rnkit_game::bevy::time::{Real, Time};
                        let elapsed = world.resource::<Time<Real>>().elapsed().as_micros();
                        playback.set(playback.get().observe(ticks, elapsed));
                    })
                    .with_native(|view: &NSView| {
                        VIEWS.with_borrow_mut(|v| v[OPENED.load(Relaxed) - 1] = Weak::new(view))
                    })
                    .dimensions(640, 360)
            }),
            text("Alternating 2D and 3D game panels")
        }
        .dimensions(640, 412)
    }
}

#[cfg(target_os = "macos")]
fn main() {
    rust_native::macos::run("RNKit — Lifetime test", mac::home)
}

#[cfg(not(target_os = "macos"))]
fn main() {}
