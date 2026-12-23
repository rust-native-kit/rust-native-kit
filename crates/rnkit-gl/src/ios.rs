//! Every surface is a view with a layer of its own. One context for each kind
//! of engine draws them all on the main thread.
#![allow(
    deprecated,
    reason = "Apple deprecates OpenGL ES, which this package is about"
)]
use crate::{Engine, Frame};
use objc2::{
    AnyThread, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyClass, NSObject, ProtocolObject},
    sel,
};
use objc2_foundation::{
    NSNotificationCenter, NSObjectNSThreadPerformAdditions, NSRunLoop, NSRunLoopCommonModes,
};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};
use objc2_ui_kit::{
    UIApplication, UIApplicationState, UIApplicationWillEnterForegroundNotification, UIResponder,
    UIView,
};
use rnkit_apple_sdk::{
    OpenGLES::{EAGLContext, EAGLRenderingAPI},
    QuartzCore::CAEAGLLayer,
};
use rust_native::{
    Native, NativeEvent, NativeProp,
    ios::{NativeExt, native_with_cleanup},
    sleep,
};
use std::{
    any::{Any, TypeId},
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

#[link(name = "OpenGLES", kind = "framework")]
unsafe extern "C" {
    fn glGenFramebuffers(n: i32, out: *mut u32);
    fn glGenRenderbuffers(n: i32, out: *mut u32);
    fn glDeleteFramebuffers(n: i32, some: *const u32);
    fn glDeleteRenderbuffers(n: i32, some: *const u32);
    fn glBindFramebuffer(target: u32, framebuffer: u32);
    fn glBindRenderbuffer(target: u32, renderbuffer: u32);
    fn glFramebufferRenderbuffer(target: u32, attachment: u32, kind: u32, renderbuffer: u32);
    fn glGetRenderbufferParameteriv(target: u32, name: u32, out: *mut i32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
}
const GL_FRAMEBUFFER: u32 = 0x8D40;
const GL_RENDERBUFFER: u32 = 0x8D41;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_RENDERBUFFER_WIDTH: u32 = 0x8D42;
const GL_RENDERBUFFER_HEIGHT: u32 = 0x8D43;

/// How often a scene may be drawn again before something else happens.
const AGAIN: u8 = 2;

/// One kind of engine and what its surfaces show.
struct Studio<E: Engine> {
    // The engine goes before its context.
    engine: RefCell<Option<E>>,
    context: RefCell<Option<Retained<EAGLContext>>>,
    scenes: RefCell<HashMap<u32, E::Scene>>,
}
thread_local! {
    static STUDIOS: RefCell<HashMap<TypeId, Rc<dyn Any>>> = RefCell::default();
    static NEXT: Cell<u32> = const { Cell::new(1) };
}

impl<E: Engine> Studio<E> {
    fn get() -> Rc<Self> {
        let studio = STUDIOS.with_borrow_mut(|all| {
            let new = || -> Rc<dyn Any> {
                Rc::new(Self {
                    engine: RefCell::default(),
                    context: RefCell::default(),
                    scenes: RefCell::default(),
                })
            };
            all.entry(TypeId::of::<E>()).or_insert_with(new).clone()
        });
        studio
            .downcast()
            .expect("the studio of this kind of engine")
    }
    /// Run with the context current, and put back the one that was.
    fn within<T>(&self, run: impl FnOnce(&EAGLContext) -> T) -> Option<T> {
        // SAFETY: The context is only used here, on the main thread.
        unsafe {
            let context = self.context.borrow_mut().clone().or_else(|| {
                let api = EAGLRenderingAPI::kEAGLRenderingAPIOpenGLES3;
                EAGLContext::initWithAPI(EAGLContext::alloc(), api)
            })?;
            self.context.replace(Some(context.clone()));
            let before = EAGLContext::currentContext();
            let done = EAGLContext::setCurrentContext(Some(&context)).then(|| run(&context));
            EAGLContext::setCurrentContext(before.as_deref());
            done
        }
    }
    /// The engine, open. The context is current.
    fn engine<T>(&self, run: impl FnOnce(&mut E) -> T) -> Option<T> {
        let mut engine = self.engine.borrow_mut();
        if engine.is_none() {
            *engine = E::open();
        }
        engine.as_mut().map(run)
    }
    fn close(&self, surface: u32) {
        self.scenes.borrow_mut().remove(&surface);
        let last = self.scenes.borrow().is_empty();
        self.within(|_| {
            let mut engine = self.engine.borrow_mut();
            if let Some(engine) = engine.as_mut() {
                engine.close(surface);
            }
            if last {
                *engine = None;
            }
        });
    }
}

/// What a view needs of its studio, whatever engine that has.
trait Draws {
    fn within(&self, run: &mut dyn FnMut(&EAGLContext));
    /// Into the framebuffer that is bound. None without an engine.
    fn draw(&self, surface: u32, width: i32, height: i32) -> Option<Frame>;
    fn close(&self, surface: u32);
}
impl<E: Engine> Draws for Studio<E> {
    fn within(&self, run: &mut dyn FnMut(&EAGLContext)) {
        self.within(run);
    }
    fn draw(&self, surface: u32, width: i32, height: i32) -> Option<Frame> {
        // The engine may ask the app for more, so nothing stays borrowed.
        let scene = self.scenes.borrow().get(&surface).cloned()?;
        let frame = self.engine(|engine| engine.draw(surface, &scene, width, height))?;
        if frame == Frame::Lost {
            self.engine.replace(None);
            return None;
        }
        Some(frame)
    }
    fn close(&self, surface: u32) {
        self.close(surface);
    }
}

/// The system ends an app that draws while nobody sees it.
fn behind(mtm: MainThreadMarker) -> bool {
    let app = UIApplication::sharedApplication(mtm);
    app.applicationState() == UIApplicationState::Background
}

pub(crate) async fn pixels<E: Engine>(scene: E::Scene, width: u32, height: u32) -> Option<Vec<u8>> {
    let studio = Studio::<E>::get();
    // An engine that lost its context goes, and a new one starts over.
    for _ in 0..2 {
        while behind(MainThreadMarker::new()?) {
            sleep(Duration::from_millis(300)).await;
        }
        let pixels = studio.within(|_| {
            let pixels = studio.engine(|engine| engine.pixels(&scene, width, height));
            let pixels = pixels.flatten();
            if pixels.is_none() || studio.scenes.borrow().is_empty() {
                studio.engine.replace(None);
            }
            pixels
        });
        if let Some(pixels) = pixels.flatten() {
            return Some(pixels);
        }
    }
    None
}

/// What a view draws into.
#[derive(Clone, Copy, Default)]
struct Target {
    framebuffer: u32,
    color: u32,
    /// Its pixels, and the size of the view that they were made for.
    pixels: [i32; 2],
    size: [f64; 2],
}

struct Clock {
    tick: NativeEvent<f64>,
}
define_class!(
    // SAFETY: NSObject asks nothing of its subclasses. A display link keeps its
    // target alive, so it gets this instead of the view.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitGLClock"]
    #[ivars = Clock]
    struct FrameClock;

    impl FrameClock {
        #[unsafe(method(tick:))]
        fn tick(&self, link: &CADisplayLink) {
            self.ivars().tick.send(link.targetTimestamp() * 1000.);
        }
    }
);

struct State {
    id: u32,
    studio: Rc<dyn Draws>,
    tick: NativeEvent<f64>,
    target: Cell<Target>,
    again: Cell<u8>,
    moves: Cell<bool>,
    link: RefCell<Option<Retained<CADisplayLink>>>,
}
define_class!(
    // SAFETY: UIView may be subclassed, and what is overridden here calls it too.
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "RNKitGLView"]
    #[ivars = State]
    struct SurfaceView;

    impl SurfaceView {
        #[unsafe(method(layerClass))]
        fn layer_class() -> &'static AnyClass {
            CAEAGLLayer::class()
        }
        #[unsafe(method(rnkitRedraw))]
        fn redraw(&self) {
            self.renew();
        }
        #[unsafe(method(didMoveToWindow))]
        fn did_move_to_window(&self) {
            // SAFETY: As declared by UIView.
            let () = unsafe { msg_send![super(self), didMoveToWindow] };
            self.run();
            match self.window() {
                None => self.leave(),
                Some(window) => {
                    self.setContentScaleFactor(window.screen().scale());
                    self.renew();
                }
            }
        }
        #[unsafe(method(layoutSubviews))]
        fn layout_subviews(&self) {
            // SAFETY: As declared by UIView.
            let () = unsafe { msg_send![super(self), layoutSubviews] };
            self.draw();
        }
    }
);

impl SurfaceView {
    fn new(
        mtm: MainThreadMarker,
        id: u32,
        studio: Rc<dyn Draws>,
        tick: NativeEvent<f64>,
    ) -> Retained<Self> {
        let view = Self::alloc(mtm).set_ivars(State {
            id,
            studio,
            tick,
            target: Cell::default(),
            again: Cell::new(0),
            moves: Cell::new(false),
            link: RefCell::new(None),
        });
        // SAFETY: `init` is the initializer of UIView without a frame. The
        // center forgets the view in `close`, or by itself when it is freed.
        unsafe {
            let view: Retained<Self> = msg_send![super(view), init];
            view.setOpaque(false);
            view.layer().setOpaque(false);
            view.setUserInteractionEnabled(false);
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &view,
                sel!(rnkitRedraw),
                Some(UIApplicationWillEnterForegroundNotification),
                None,
            );
            view
        }
    }
    fn renew(&self) {
        self.ivars().again.set(AGAIN);
        self.setNeedsLayout();
    }
    /// Hear of every frame of the screen for as long as something moves.
    fn run(&self) {
        let State {
            moves, link, tick, ..
        } = self.ivars();
        let runs = moves.get() && self.window().is_some();
        let mut link = link.borrow_mut();
        if runs == link.is_some() {
            return;
        }
        if let Some(old) = link.take() {
            old.invalidate();
        }
        if runs {
            let clock = Clock { tick: tick.clone() };
            let clock = FrameClock::alloc(self.mtm()).set_ivars(clock);
            // SAFETY: The clock answers this selector with the link as its argument.
            unsafe {
                let clock: Retained<FrameClock> = msg_send![super(clock), init];
                let new = CADisplayLink::displayLinkWithTarget_selector(&clock, sel!(tick:));
                new.setPreferredFrameRateRange(CAFrameRateRange::new(60., 120., 120.));
                new.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes);
                *link = Some(new);
            }
        }
    }
    fn draw(&self) {
        let State { studio, again, .. } = self.ivars();
        let size = self.bounds().size;
        let seen = self.window().is_some() && size.width > 0. && size.height > 0.;
        if !seen || behind(self.mtm()) {
            return;
        }
        let scale = self.contentScaleFactor();
        let size = [size.width * scale, size.height * scale];
        let mut shown = None;
        studio.within(&mut |context| shown = self.enter(context, size));
        // The layer has no room for it.
        let Some(frame) = shown else { return };
        let next = match frame {
            Some(Frame::Done) => false,
            Some(Frame::Partial) => true,
            _ => {
                let left = again.get();
                again.set(left.saturating_sub(1));
                left > 0
            }
        };
        if next {
            // SAFETY: UIView has this method, without an argument.
            unsafe {
                self.performSelectorOnMainThread_withObject_waitUntilDone(
                    sel!(setNeedsLayout),
                    None,
                    false,
                )
            };
        }
    }
    /// Draw and show. None when the layer has no room for it.
    fn enter(&self, context: &EAGLContext, size: [f64; 2]) -> Option<Option<Frame>> {
        let mut to = self.ivars().target.get();
        let buffer = GL_RENDERBUFFER as usize;
        // SAFETY: The context is current, and all names were made in it.
        unsafe {
            if to.framebuffer == 0 {
                glGenFramebuffers(1, &mut to.framebuffer);
                glGenRenderbuffers(1, &mut to.color);
                self.ivars().target.set(to);
            }
            glBindFramebuffer(GL_FRAMEBUFFER, to.framebuffer);
            glBindRenderbuffer(GL_RENDERBUFFER, to.color);
            if to.size != size {
                let layer = self.layer().downcast::<CAEAGLLayer>().ok()?;
                let layer = ProtocolObject::from_ref(&*layer);
                if !context.renderbufferStorage_fromDrawable(buffer, Some(layer)) {
                    return None;
                }
                let [w, h] = &mut to.pixels;
                glGetRenderbufferParameteriv(GL_RENDERBUFFER, GL_RENDERBUFFER_WIDTH, w);
                glGetRenderbufferParameteriv(GL_RENDERBUFFER, GL_RENDERBUFFER_HEIGHT, h);
                let at = GL_COLOR_ATTACHMENT0;
                glFramebufferRenderbuffer(GL_FRAMEBUFFER, at, GL_RENDERBUFFER, to.color);
                to.size = size;
                self.ivars().target.set(to);
            }
            let [w, h] = to.pixels;
            glViewport(0, 0, w, h);
            let frame = self.ivars().studio.draw(self.ivars().id, w, h);
            if frame.is_some() {
                glBindRenderbuffer(GL_RENDERBUFFER, to.color);
                context.presentRenderbuffer(buffer);
            }
            Some(frame)
        }
    }
    fn leave(&self) {
        let to = self.ivars().target.take();
        if to.framebuffer != 0 {
            // SAFETY: Both were made in this context.
            self.ivars().studio.within(&mut |_| unsafe {
                glDeleteFramebuffers(1, &to.framebuffer);
                glDeleteRenderbuffers(1, &to.color);
            });
        }
    }
    /// The view goes, though the system may still keep it for a while.
    fn close(&self) {
        // SAFETY: It was added in `new`.
        unsafe { NSNotificationCenter::defaultCenter().removeObserver(self) };
        self.ivars().moves.set(false);
        self.run();
        self.leave();
        self.ivars().studio.close(self.ivars().id);
    }
}

pub(crate) fn surface<E: Engine>(scene: NativeProp<E::Scene>, tick: NativeEvent<f64>) -> Native {
    // The kit calls all three closures on the main thread.
    native_with_cleanup(move |mtm| {
        let id = NEXT.replace(NEXT.get() + 1);
        let view = SurfaceView::new(mtm, id, Studio::<E>::get(), tick.clone());
        let mounted = view.clone();
        (view, move || mounted.close())
    })
    .bind_native(
        move || scene.get(),
        |view: &SurfaceView, scene| {
            let State { id, moves, .. } = view.ivars();
            moves.set(E::moves(scene));
            let studio = Studio::<E>::get();
            studio.scenes.borrow_mut().insert(*id, scene.clone());
            view.run();
            view.renew();
        },
    )
}
