//! Every surface is a TextureView below the controls of the app. For each kind
//! of engine one thread has the context, the engine and the windows of them
//! all. It takes the latest scene of each and never holds up the screen.
use crate::{Engine, Frame};
use rnkit_android_sdk::{
    Env, Global, Reference,
    android::{
        graphics::SurfaceTexture,
        view::{
            Choreographer, Choreographer_FrameCallback as Tick, Surface, TextureView,
            TextureView_SurfaceTextureListener as Listener,
            TextureView_SurfaceTextureListener_Impl as Callbacks,
        },
    },
};
use rust_native::{
    Native, NativeEvent, NativeProp,
    android::{NativeExt, native_with_cleanup},
};
use std::{
    any::{Any, TypeId},
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, VecDeque},
    ffi::c_void,
    future::poll_fn,
    ptr::{self, null_mut},
    rc::Rc,
    sync::{
        Arc, Condvar, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
    task::{Poll, Waker},
    thread,
    time::Duration,
};

type Handle = *mut c_void;
#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: Handle, surface: Handle) -> Handle;
    fn ANativeWindow_release(window: Handle);
}
#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetDisplay(id: Handle) -> Handle;
    fn eglInitialize(display: Handle, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(d: Handle, spec: *const i32, out: *mut Handle, n: i32, got: *mut i32)
    -> u32;
    fn eglCreateContext(d: Handle, config: Handle, share: Handle, spec: *const i32) -> Handle;
    fn eglCreateWindowSurface(d: Handle, config: Handle, w: Handle, spec: *const i32) -> Handle;
    fn eglCreatePbufferSurface(d: Handle, config: Handle, spec: *const i32) -> Handle;
    fn eglMakeCurrent(d: Handle, draw: Handle, read: Handle, context: Handle) -> u32;
    fn eglSwapBuffers(d: Handle, surface: Handle) -> u32;
    fn eglDestroySurface(d: Handle, surface: Handle) -> u32;
    fn eglDestroyContext(d: Handle, context: Handle) -> u32;
    fn eglReleaseThread() -> u32;
    fn eglGetError() -> i32;
}
#[link(name = "GLESv3")]
unsafe extern "C" {
    fn glBindFramebuffer(target: u32, framebuffer: u32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
}
const EGL_NONE: i32 = 0x3038;
const EGL_CONTEXT_LOST: i32 = 0x300E;
const GL_FRAMEBUFFER: u32 = 0x8D40;

/// How often a scene may be drawn before something else happens.
const TRIES: u8 = 3;
/// How long the thread waits for a new surface before it gives its memory back.
const REST: Duration = Duration::from_secs(20);

struct Window(Handle);
// SAFETY: ANativeWindow counts its references and may be used by any thread.
unsafe impl Send for Window {}
impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: ANativeWindow_fromSurface gave this one a reference.
        unsafe { ANativeWindow_release(self.0) }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

// ----- the thread that draws

struct Change<S> {
    /// Some(None): its window goes.
    window: Option<Option<Window>>,
    size: Option<(i32, i32)>,
    scene: Option<S>,
    closed: bool,
}
impl<S> Default for Change<S> {
    fn default() -> Self {
        Self {
            window: None,
            size: None,
            scene: None,
            closed: false,
        }
    }
}

type Pixels = Option<Vec<u8>>;
/// Where the pixels go. Whoever asked may have left by then.
type Reply = Arc<Mutex<(Option<Pixels>, Option<Waker>)>>;
/// A scene that is wanted as pixels.
struct Shot<S> {
    scene: S,
    size: [u32; 2],
    reply: Reply,
}
impl<S> Drop for Shot<S> {
    fn drop(&mut self) {
        let waker = {
            let mut reply = lock(&self.reply);
            reply.0.get_or_insert(None);
            reply.1.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

struct News<S> {
    changes: BTreeMap<u32, Change<S>>,
    shots: VecDeque<Shot<S>>,
}
struct Studio<E: Engine> {
    news: Mutex<News<E::Scene>>,
    wake: Condvar,
    running: Mutex<bool>,
}
impl<E: Engine> Studio<E> {
    fn get() -> &'static Self {
        type All = Mutex<HashMap<TypeId, &'static (dyn Any + Send + Sync)>>;
        static ALL: OnceLock<All> = OnceLock::new();
        let mut all = lock(ALL.get_or_init(All::default));
        let studio = *all.entry(TypeId::of::<E>()).or_insert_with(|| {
            // One for each kind of engine, for as long as the app runs.
            Box::leak(Box::new(Self {
                news: Mutex::new(News {
                    changes: BTreeMap::new(),
                    shots: VecDeque::new(),
                }),
                wake: Condvar::new(),
                running: Mutex::new(false),
            }))
        });
        studio
            .downcast_ref()
            .expect("the studio of this kind of engine")
    }
    fn tell(&'static self, surface: u32, change: impl FnOnce(&mut Change<E::Scene>)) {
        self.leave(|news| change(news.changes.entry(surface).or_default()));
    }
    fn leave(&'static self, write: impl FnOnce(&mut News<E::Scene>)) {
        write(&mut lock(&self.news));
        self.wake.notify_one();
        let mut running = lock(&self.running);
        if !*running {
            *running = thread::Builder::new()
                .name("rnkit-gl".into())
                .spawn(|| self.work())
                .is_ok();
        }
    }
    fn work(&self) {
        let mut room = Room::<E>::new();
        let mut more = false;
        loop {
            let mut news = lock(&self.news);
            while news.changes.is_empty() && news.shots.is_empty() && !more {
                let waited = self.wake.wait_timeout(news, REST);
                let (next, time) = waited.unwrap_or_else(|e| e.into_inner());
                news = next;
                let idle = news.changes.is_empty() && news.shots.is_empty();
                if time.timed_out() && idle && room.places.is_empty() {
                    *lock(&self.running) = false;
                    return;
                }
            }
            let changes = std::mem::take(&mut news.changes);
            // One at a time, so that the screen goes on in between.
            let shot = news.shots.pop_front();
            drop(news);
            room.take(changes);
            more = room.draw();
            // Nobody waits when only the shot itself still has the reply.
            if let Some(shot) = shot.filter(|shot| Arc::strong_count(&shot.reply) > 1) {
                let pixels = room.shot(&shot.scene, shot.size);
                more |= room.places.values().any(|p| p.due > 0);
                lock(&shot.reply).0 = Some(pixels);
            }
        }
    }
}

struct Place<S> {
    window: Option<Window>,
    surface: Handle,
    size: (i32, i32),
    scene: Option<S>,
    due: u8,
    /// The rest of it comes with the next frame, after what else happened.
    later: bool,
}
struct Room<E: Engine> {
    // The engine goes before its context.
    engine: Option<E>,
    gl: Option<Gl>,
    places: HashMap<u32, Place<E::Scene>>,
}
impl<E: Engine> Room<E> {
    fn new() -> Self {
        Self {
            engine: None,
            gl: None,
            places: HashMap::new(),
        }
    }
    fn take(&mut self, changes: BTreeMap<u32, Change<E::Scene>>) {
        for (id, change) in changes {
            if change.closed {
                self.window(id, None);
                self.places.remove(&id);
                if let Some(engine) = &mut self.engine {
                    engine.close(id);
                }
                continue;
            }
            if let Some(window) = change.window {
                self.window(id, window);
            }
            let place = self.place(id);
            if let Some(size) = change.size {
                place.size = size;
            }
            if change.scene.is_some() {
                place.scene = change.scene;
            }
            place.due = TRIES;
        }
    }
    fn place(&mut self, id: u32) -> &mut Place<E::Scene> {
        self.places.entry(id).or_insert_with(|| Place {
            window: None,
            surface: null_mut(),
            size: (0, 0),
            scene: None,
            due: 0,
            later: false,
        })
    }
    fn window(&mut self, id: u32, window: Option<Window>) {
        let place = self.place(id);
        let surface = std::mem::replace(&mut place.surface, null_mut());
        let old = std::mem::replace(&mut place.window, window);
        if let Some(gl) = &self.gl {
            gl.leave(surface);
        }
        drop(old);
    }
    /// The context failed. What was in it is lost, but the scenes are here.
    fn reset(&mut self, lost: bool) {
        if let Some(mut engine) = self.engine.take()
            && lost
        {
            engine.lost();
        }
        if let Some(gl) = &self.gl {
            for place in self.places.values_mut() {
                gl.leave(std::mem::replace(&mut place.surface, null_mut()));
            }
        }
        self.gl = None;
    }
    /// True when there is more to draw at once.
    fn draw(&mut self) -> bool {
        self.places.values_mut().for_each(|p| p.later = false);
        let mut failures = 0;
        loop {
            let ready = |p: &Place<E::Scene>| {
                let seen = p.window.is_some() && p.scene.is_some();
                p.due > 0 && !p.later && seen && p.size.0 > 0 && p.size.1 > 0
            };
            let next = self.places.iter().find(|(_, p)| ready(p));
            let Some(id) = next.map(|(id, _)| *id) else {
                return self.places.values().any(|p| p.later);
            };
            if failures > 2 {
                // Try again when there is something new to show.
                self.places.values_mut().for_each(|p| p.due = 0);
                return false;
            }
            if self.engine.is_none() && !self.open() {
                self.reset(false);
                failures += 1;
                continue;
            }
            let (Some(gl), Some(engine)) = (&self.gl, &mut self.engine) else {
                return false;
            };
            let Some(place) = self.places.get_mut(&id) else {
                return false;
            };
            let window = place.window.as_ref().map_or(null_mut(), |w| w.0);
            if !gl.enter(&mut place.surface, window) {
                // The window went before the news of it came.
                place.due = 0;
                continue;
            }
            let Some(scene) = &place.scene else {
                return false;
            };
            let (width, height) = place.size;
            // SAFETY: The context is current.
            unsafe {
                glBindFramebuffer(GL_FRAMEBUFFER, 0);
                glViewport(0, 0, width, height);
            }
            match engine.draw(id, scene, width, height) {
                Frame::Lost => {
                    self.reset(false);
                    failures += 1;
                    continue;
                }
                Frame::Done => place.due = 0,
                Frame::Again => place.due -= 1,
                Frame::Partial => place.later = true,
            }
            // SAFETY: The surface was made for this display.
            unsafe {
                if eglSwapBuffers(gl.display, place.surface) == 0 {
                    if eglGetError() == EGL_CONTEXT_LOST {
                        self.reset(true);
                        self.places.values_mut().for_each(|p| p.due = TRIES);
                        failures += 1;
                    } else {
                        place.due = 0;
                    }
                }
            }
        }
    }
    fn shot(&mut self, scene: &E::Scene, [width, height]: [u32; 2]) -> Pixels {
        for _ in 0..2 {
            if (self.engine.is_some() || self.open())
                && let (Some(gl), Some(engine)) = (&self.gl, &mut self.engine)
                && gl.rest()
                && let Some(pixels) = engine.pixels(scene, width, height)
            {
                return Some(pixels);
            }
            // A new engine knows nothing and shows every surface again.
            self.reset(false);
            self.places.values_mut().for_each(|p| p.due = TRIES);
        }
        None
    }
    fn open(&mut self) -> bool {
        self.gl = Gl::open();
        // The new context is current.
        self.engine = self.gl.as_ref().and_then(|_| E::open());
        self.engine.is_some()
    }
}
impl<E: Engine> Drop for Room<E> {
    fn drop(&mut self) {
        if let Some(gl) = &self.gl {
            gl.rest();
        }
        self.reset(false);
    }
}

struct Gl {
    display: Handle,
    config: Handle,
    context: Handle,
    /// Keeps the context current while no window is.
    spare: Handle,
}
impl Gl {
    fn open() -> Option<Self> {
        // Window or pbuffer, OpenGL ES 3, eight bits for each part of a color.
        let spec = [
            0x3033, 0x0005, 0x3040, 0x0040, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, EGL_NONE,
        ];
        let (version, tiny) = ([0x3098, 3, EGL_NONE], [0x3057, 1, 0x3056, 1, EGL_NONE]);
        let (mut config, mut n) = (null_mut(), 0);
        // SAFETY: Every list ends with EGL_NONE, and Drop undoes what was made.
        unsafe {
            let display = eglGetDisplay(null_mut());
            if eglInitialize(display, null_mut(), null_mut()) == 0
                || eglChooseConfig(display, spec.as_ptr(), &mut config, 1, &mut n) == 0
                || n < 1
            {
                return None;
            }
            let gl = Self {
                display,
                config,
                context: eglCreateContext(display, config, null_mut(), version.as_ptr()),
                spare: eglCreatePbufferSurface(display, config, tiny.as_ptr()),
            };
            (!gl.context.is_null() && !gl.spare.is_null() && gl.rest()).then_some(gl)
        }
    }
    fn rest(&self) -> bool {
        // SAFETY: All three belong to this display.
        unsafe { eglMakeCurrent(self.display, self.spare, self.spare, self.context) != 0 }
    }
    fn enter(&self, surface: &mut Handle, window: Handle) -> bool {
        // SAFETY: The window is alive as long as its place is.
        unsafe {
            if surface.is_null() {
                *surface = eglCreateWindowSurface(self.display, self.config, window, ptr::null());
            }
            !surface.is_null()
                && eglMakeCurrent(self.display, *surface, *surface, self.context) != 0
        }
    }
    fn leave(&self, surface: Handle) {
        if !surface.is_null() {
            self.rest();
            // SAFETY: It is not current any more.
            unsafe { eglDestroySurface(self.display, surface) };
        }
    }
}
impl Drop for Gl {
    fn drop(&mut self) {
        // SAFETY: The engine is gone, and so are the windows.
        unsafe {
            eglMakeCurrent(self.display, null_mut(), null_mut(), null_mut());
            if !self.spare.is_null() {
                eglDestroySurface(self.display, self.spare);
            }
            if !self.context.is_null() {
                eglDestroyContext(self.display, self.context);
            }
            eglReleaseThread();
        }
    }
}

pub(crate) async fn pixels<E: Engine>(scene: E::Scene, width: u32, height: u32) -> Pixels {
    let reply = Reply::default();
    let shot = Shot {
        scene,
        size: [width, height],
        reply: reply.clone(),
    };
    Studio::<E>::get().leave(|news| news.shots.push_back(shot));
    poll_fn(move |context| {
        let mut reply = lock(&reply);
        match reply.0.take() {
            Some(pixels) => Poll::Ready(pixels),
            None => {
                reply.1 = Some(context.waker().clone());
                Poll::Pending
            }
        }
    })
    .await
}

// ----- the view

struct Ear<E: Engine> {
    id: u32,
    studio: &'static Studio<E>,
}
impl<E: Engine> Callbacks for Ear<E> {
    fn on_surface_texture_available(&self, this: &Listener, t: &SurfaceTexture, w: i32, h: i32) {
        let surface = Surface::new(this.env(), t);
        // SAFETY: Both are valid for this call, and the window keeps a
        // reference of its own.
        let window = unsafe {
            ANativeWindow_fromSurface(this.env().as_raw().cast(), surface.as_any().as_raw().cast())
        };
        surface.release();
        if !window.is_null() {
            self.studio.tell(self.id, |change| {
                change.window = Some(Some(Window(window)));
                change.size = Some((w, h));
            });
        }
    }
    fn on_surface_texture_size_changed(&self, _: &Listener, _: &SurfaceTexture, w: i32, h: i32) {
        self.studio
            .tell(self.id, |change| change.size = Some((w, h)));
    }
    fn on_surface_texture_destroyed(&self, _: &Listener, _: &SurfaceTexture) -> bool {
        self.studio
            .tell(self.id, |change| change.window = Some(None));
        true
    }
    fn on_surface_texture_updated(&self, _: &Listener, _: &SurfaceTexture) {}
}

/// Calls for every frame of the screen for as long as something moves.
#[derive(Default)]
struct Clock {
    id: Cell<u32>,
    moves: Cell<bool>,
    waits: Cell<bool>,
    frame: RefCell<Option<Global<Tick>>>,
}
impl Clock {
    fn start(self: &Rc<Self>, env: Env<'_>, tick: &NativeEvent<f64>) {
        if self.waits.replace(true) {
            return;
        }
        let mut frame = self.frame.borrow_mut();
        let frame = frame.get_or_insert_with(|| {
            let (clock, tick) = (Rc::downgrade(self), tick.clone());
            Global::new(Tick::from_fn_local(env, move |this, nanos| {
                let Some(clock) = clock.upgrade() else { return };
                clock.waits.set(false);
                if clock.moves.get() && tick.send(nanos as f64 / 1e6) && clock.moves.get() {
                    clock.start(this.env(), &tick);
                }
            }))
        });
        if let Some(choreographer) = Choreographer::get_instance(env) {
            choreographer.post_frame_callback(frame.get(env));
        }
    }
}

pub(crate) fn surface<E: Engine>(scene: NativeProp<E::Scene>, tick: NativeEvent<f64>) -> Native {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let studio = Studio::<E>::get();
    let clock = Rc::new(Clock::default());
    let shown = clock.clone();
    native_with_cleanup(move |env, context| {
        // A new Activity mounts the same view anew, maybe before the old one goes.
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let view = TextureView::new_context(env, context);
        view.set_opaque(false);
        view.set_surface_texture_listener(Listener::implement(env, Ear { id, studio }));
        let clock = clock.clone();
        clock.id.set(id);
        (view, move || {
            clock.moves.set(false);
            studio.tell(id, |change| change.closed = true);
        })
    })
    .bind_native(
        move || scene.get(),
        move |view: &TextureView, scene| {
            let moves = E::moves(scene);
            studio.tell(shown.id.get(), |change| change.scene = Some(scene.clone()));
            shown.moves.set(moves);
            if moves {
                shown.start(view.env(), &tick);
            }
        },
    )
}
