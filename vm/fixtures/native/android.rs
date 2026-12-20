//! An Android TextureView. Only the document survives a replacement.
use rust_native::{
    ReloadGuard,
    android::{
        native_with_cleanup,
        sdk::{
            Env, Global, Null, Reference,
            android::{
                app::Activity,
                graphics::{Paint, SurfaceTexture},
                view::{
                    MotionEvent, Surface, TextureView,
                    TextureView_SurfaceTextureListener as Listener,
                    TextureView_SurfaceTextureListener_Impl as Callbacks,
                },
            },
            attach,
        },
        watch_pointer,
    },
    prelude::*,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

#[derive(Default)]
struct Document {
    ink: Cell<u32>,
    mounts: Cell<u32>,
}

struct Mount {
    view: Global<TextureView>,
    surface: RefCell<Option<Global<Surface>>>,
    doc: Rc<Document>,
    tool: Cell<u32>,
    contact: RefCell<Option<(u64, ReloadGuard)>>,
}

thread_local! {
    static ACTIVE: RefCell<Weak<Mount>> = const { RefCell::new(Weak::new()) };
    // Start counting after the startup screen hands off to the VM.
    static CLEANUPS: Cell<Option<u32>> = const { Cell::new(None) };
}

impl Mount {
    fn release(&self, env: Env<'_>) {
        self.contact.take();
        if let Some(surface) = self.surface.take() {
            surface.get(env).release();
        }
    }

    fn paint(&self, env: Env<'_>) {
        let surface = self.surface.borrow();
        let Some(surface) = &*surface else { return };
        let surface = surface.get(env);
        let canvas = surface.lock_hardware_canvas().unwrap();
        assert!(canvas.is_hardware_accelerated());
        canvas.draw_color_int(-1);
        let color = if self.contact.borrow().is_some() {
            0xff00ff00_u32
        } else {
            match self.doc.ink.get() {
                1 => 0xffff0000,
                2 => 0xff0000ff,
                _ => 0xffffffff,
            }
        };
        let paint = Paint::new(env);
        paint.set_color(color as i32);
        let w = canvas.get_width() as f32;
        let h = canvas.get_height() as f32;
        canvas.draw_rect_float_float_float_float_paint(
            w * 0.25,
            h * 0.25,
            w * 0.75,
            h * 0.75,
            paint,
        );
        surface.unlock_canvas_and_post(canvas);
    }
}

struct Frames(Rc<Mount>);

impl Callbacks for Frames {
    fn on_surface_texture_available(
        &self,
        this: &Listener,
        texture: &SurfaceTexture,
        _: i32,
        _: i32,
    ) {
        let env = this.env();
        self.0
            .surface
            .replace(Some(Surface::new(env, texture).global()));
        self.0.paint(env);
    }
    fn on_surface_texture_destroyed(&self, this: &Listener, _: &SurfaceTexture) -> bool {
        self.0.release(this.env());
        true
    }
    fn on_surface_texture_size_changed(&self, this: &Listener, _: &SurfaceTexture, _: i32, _: i32) {
        self.0.paint(this.env());
    }
    fn on_surface_texture_updated(&self, _: &Listener, _: &SurfaceTexture) {}
}

pub fn panel(input: NativeProp<u32>, owner: String) -> Native {
    let value = input.clone();
    native_with_cleanup(move |env, context| {
        let view = TextureView::new_context(env, context);
        let doc = input.session(&owner, Document::default);
        doc.mounts.set(doc.mounts.get() + 1);
        let mount = Rc::new(Mount {
            doc,
            view: view.global(),
            tool: Cell::default(),
            surface: RefCell::default(),
            contact: RefCell::default(),
        });
        let old = ACTIVE.replace(Rc::downgrade(&mount));
        assert!(old.upgrade().is_none(), "previous mount still alive");
        view.set_surface_texture_listener(Listener::implement_local(env, Frames(mount.clone())));
        let current = mount.clone();
        let input = input.clone();
        let pointer = watch_pointer(view, true, move |batch| {
            for point in batch.as_ref() {
                let mut contact = current.contact.borrow_mut();
                match point.phase {
                    PointerPhase::Down if contact.is_none() => {
                        *contact = Some((point.id, input.hold_reload()));
                    }
                    PointerPhase::Up | PointerPhase::Cancel
                        if contact.as_ref().is_some_and(|(id, _)| *id == point.id) =>
                    {
                        if point.phase == PointerPhase::Up {
                            current.doc.ink.set(current.tool.get());
                        }
                        contact.take();
                    }
                    _ => continue,
                }
                drop(contact);
                attach(|env| current.paint(env));
            }
        });
        (view, move || {
            drop(pointer);
            attach(|env| {
                mount.view.get(env).set_surface_texture_listener(Null);
                mount.release(env);
            });
            CLEANUPS.set(CLEANUPS.get().map(|n| n + 1));
        })
    })
    .bind_native(
        move || value.get(),
        |_: &TextureView, tool| {
            ACTIVE.with_borrow(Weak::upgrade).unwrap().tool.set(*tool);
        },
    )
}

pub fn inspect(command: u8) -> String {
    let cleanups = CLEANUPS.get().unwrap_or_default();
    CLEANUPS.set(Some(cleanups));
    let mount = ACTIVE.with_borrow(Weak::upgrade).unwrap();
    attach(|env| {
        let view = mount.view.get(env);
        if command == 4 {
            let context = view.get_context().unwrap();
            context.as_any().cast::<Activity>().unwrap().recreate();
            return "recreating".into();
        }
        if command != 0 {
            let action = match command {
                1 => MotionEvent::ACTION_DOWN,
                2 => MotionEvent::ACTION_UP,
                _ => MotionEvent::ACTION_CANCEL,
            };
            let event = MotionEvent::obtain_long_long_int_float_float_int(
                env,
                100,
                100 + command as i64,
                action,
                40.,
                40.,
                0,
            )
            .unwrap();
            assert!(view.dispatch_touch_event(event));
            event.recycle();
        }
        let Some(bitmap) = view.get_bitmap_int_int(8, 8) else {
            return "pending".into();
        };
        let edge = bitmap.get_pixel(0, 0);
        let center = bitmap.get_pixel(4, 4);
        bitmap.recycle();
        format!(
            "pixels={edge:08x}/{center:08x} tool={} mounts={} cleanups={}",
            mount.tool.get(),
            mount.doc.mounts.get(),
            cleanups
        )
    })
}
