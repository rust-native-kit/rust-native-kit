// Included by the instrumented Android host in diagnostics/android.patch.
use bevy::{ecs as bevy_ecs, prelude::*, render::renderer::RenderInstance};
use std::{
    fs::File,
    io::Write,
    path::Path,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicUsize, Ordering::SeqCst},
    },
    time::Instant,
};
static OUTPUT: OnceLock<Mutex<(Instant, File)>> = OnceLock::new();
pub static SCREENS: AtomicUsize = AtomicUsize::new(0);
pub static MAIN: AtomicUsize = AtomicUsize::new(0);
pub static RENDER: AtomicUsize = AtomicUsize::new(0);
pub static WINDOWS: AtomicUsize = AtomicUsize::new(0);
pub static TEXTURES: AtomicUsize = AtomicUsize::new(0);
pub static JOBS: AtomicUsize = AtomicUsize::new(0);
pub static THREADS: AtomicUsize = AtomicUsize::new(0);
pub static APPS: AtomicUsize = AtomicUsize::new(0);
pub static ENDED: AtomicUsize = AtomicUsize::new(0);
pub fn init(root: &Path) {
    OUTPUT.get_or_init(|| {
        Mutex::new((
            Instant::now(),
            File::create(root.join("view-qa.tsv")).unwrap(),
        ))
    });
}
#[derive(Resource)]
pub struct Mark(&'static AtomicUsize);
impl Mark {
    pub fn new(v: &'static AtomicUsize) -> Self {
        v.fetch_add(1, SeqCst);
        Self(v)
    }
}
impl Drop for Mark {
    fn drop(&mut self) {
        self.0.fetch_sub(1, SeqCst);
    }
}
pub fn event(stage: &str, inst: Option<&RenderInstance>) {
    let Some(m) = OUTPUT.get() else { return };
    let mut locked = m.lock().unwrap();
    let (at, f) = &mut *locked;
    let mut a = String::new();
    if let Some(r) = inst.and_then(|i| i.generate_report()) {
        use std::fmt::Write as _;
        let h = r.hub;
        write!(a, " surfaces={}", r.surfaces.num_kept_from_user).unwrap();
        macro_rules! cat { ($($x:ident),*)=>{{ $(write!(a," {}={}",stringify!($x),h.$x.num_kept_from_user).unwrap(); )* }}; }
        cat!(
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
    }
    let get = |v: &AtomicUsize| v.load(SeqCst);
    use std::fmt::Write as _;
    write!(
        &mut a,
        " rust_bytes={} rust_allocations={}",
        RUST_BYTES.load(Relaxed),
        RUST_OBJECTS.load(Relaxed)
    )
    .unwrap();
    if matches!(stage, "expired" | "gc_requested" | "gc_settled") {
        for (i, v) in SIZES.iter().enumerate() {
            let x = v.load(Relaxed);
            if x > 0 {
                write!(&mut a, " s{}={}", i, x).unwrap();
            }
        }
    }
    writeln!(f,"{} elapsed_ms={} thread={:?} screens={} windows={} native_textures={} main_worlds={} render_worlds={} workers={} jobs={} created={} closed={}{}",stage,at.elapsed().as_millis(),std::thread::current().id(),get(&SCREENS),get(&WINDOWS),get(&TEXTURES),get(&MAIN),get(&RENDER),get(&THREADS),get(&JOBS),get(&APPS),get(&ENDED),a).unwrap();
}

use rnkit_android_sdk::{
    Global, Reference, android::graphics::SurfaceTexture, java::lang::r#ref::WeakReference,
};
// Reserve before the warm baseline. Growing these vectors as we record
// closes would move the live byte counter even after every view was freed.
type Tracked = Mutex<Vec<Global<WeakReference>>>;
const MAX_CYCLES: usize = 2_000;
fn tracking_list() -> Tracked {
    Mutex::new(Vec::with_capacity(MAX_CYCLES))
}
static JTEXTURES: std::sync::LazyLock<Tracked> = std::sync::LazyLock::new(tracking_list);
static JVIEWS: std::sync::LazyLock<Tracked> = std::sync::LazyLock::new(tracking_list);
pub fn see_texture(obj: &SurfaceTexture) {
    JTEXTURES
        .lock()
        .unwrap()
        .push(WeakReference::new_object(obj.env(), obj).global());
}
pub fn see_view(obj: &rnkit_android_sdk::android::view::TextureView) {
    JVIEWS
        .lock()
        .unwrap()
        .push(WeakReference::new_object(obj.env(), obj).global());
}
pub fn inspect_java() {
    rnkit_android_sdk::attach(|env| {
        let Some(out) = OUTPUT.get() else { return };
        let mut textures = JTEXTURES.lock().unwrap();
        textures.retain(|v| v.get(env).get().is_some());
        let mut views = JVIEWS.lock().unwrap();
        views.retain(|v| v.get(env).get().is_some());
        let active_views = views.iter().filter(|v| v.get(env).get().is_some()).count();
        let mut alive = 0;
        let mut released = 0;
        for weak in textures.iter() {
            if let Some(t) = weak
                .get(env)
                .get()
                .and_then(|v| v.as_any().cast::<SurfaceTexture>())
            {
                alive += 1;
                if t.is_released() {
                    released += 1;
                }
            }
        }
        let mut o = out.lock().unwrap();
        let (at, file) = &mut *o;
        writeln!(file,
            "java elapsed_ms={} created={} java_views={} java_textures={} released={} live_unreleased={} view_slots={} texture_slots={} slot_bytes={}",
            at.elapsed().as_millis(), APPS.load(SeqCst), active_views, alive, released,
            alive - released, views.capacity(), textures.capacity(),
            std::mem::size_of::<Global<WeakReference>>()).unwrap();
    });
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize as Count, Ordering::Relaxed};
struct Measured;
static SIZES: [Count; 32768] = [const { Count::new(0) }; 32768];
fn track(n: usize, add: bool) {
    if let Some(s) = SIZES.get(n) {
        if add {
            s.fetch_add(1, Relaxed);
        } else {
            s.fetch_sub(1, Relaxed);
        }
    }
}
static RUST_BYTES: Count = Count::new(0);
static RUST_OBJECTS: Count = Count::new(0);
#[global_allocator]
static HEAP: Measured = Measured;
// SAFETY: forward the original pointers and layouts to System. Accounting
// uses only atomic operations and never allocates or unwinds.
unsafe impl GlobalAlloc for Measured {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            RUST_BYTES.fetch_add(layout.size(), Relaxed);
            RUST_OBJECTS.fetch_add(1, Relaxed);
            track(layout.size(), true);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            RUST_BYTES.fetch_add(layout.size(), Relaxed);
            RUST_OBJECTS.fetch_add(1, Relaxed);
            track(layout.size(), true);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        RUST_BYTES.fetch_sub(layout.size(), Relaxed);
        RUST_OBJECTS.fetch_sub(1, Relaxed);
        track(layout.size(), false);
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, size) };
        if !q.is_null() {
            RUST_BYTES.fetch_add(size.wrapping_sub(layout.size()), Relaxed);
            track(layout.size(), false);
            track(size, true);
        }
        q
    }
}
