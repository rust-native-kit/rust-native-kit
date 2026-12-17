//! Lends this window to the development tools.
use crate::host::{self, VIEWS, WINDOWS};
use rnkit_android_sdk::{
    Env, Global, PrimitiveArray, Reference,
    android::{
        app::Activity,
        graphics::{Bitmap, Bitmap_CompressFormat, Bitmap_Config},
        os::{Handler, Looper},
        view::{PixelCopy, PixelCopy_OnPixelCopyFinishedListener, View},
        widget::FrameLayout,
    },
    attach, catch,
    java::io::ByteArrayOutputStream,
};
use rnkit_platform::{
    Event, EventSink,
    screen::{self, Deliver, Picture, Shown, Window},
};
use std::cell::RefCell;

thread_local! {
    static SHOWN: RefCell<std::collections::HashMap<u64, Shown>> = RefCell::default();
}

struct Host {
    key: u64,
    root: Global<FrameLayout>,
}
/// Physical pixels in one logical unit.
fn density(view: &View) -> f32 {
    view.get_resources()
        .and_then(|resources| resources.get_display_metrics())
        .map_or(1., |metrics| metrics.density())
}
fn place(env: Env<'_>, view: &View) -> [f32; 4] {
    let at = PrimitiveArray::<i32>::new(env, 2);
    view.get_location_in_window(at);
    let mut corner = [0; 2];
    at.read(0, &mut corner);
    let scale = density(view);
    [
        corner[0] as f32 / scale,
        corner[1] as f32 / scale,
        view.get_width() as f32 / scale,
        view.get_height() as f32 / scale,
    ]
}
impl Window for Host {
    fn size(&self) -> [f32; 2] {
        attach(|env| {
            let root = self.root.get(env).get_root_view();
            root.map_or([0.; 2], |root| {
                let [.., width, height] = place(env, root);
                [width, height]
            })
        })
    }
    fn frame(&self, id: u64) -> Option<[f32; 4]> {
        attach(|env| {
            VIEWS.with(|all| {
                all.read(self.key, |views| {
                    let view = views.view(env, id).filter(|view| view.is_shown())?;
                    Some(place(env, view))
                })
            })
        })
        .flatten()
    }
    fn picture(&self, deliver: Deliver) {
        // The listener can run only once, but Java may call it again.
        let deliver = std::rc::Rc::new(RefCell::new(Some(deliver)));
        let answer = {
            let deliver = deliver.clone();
            move |picture| {
                let deliver = deliver.borrow_mut().take();
                if let Some(deliver) = deliver {
                    deliver(picture);
                }
            }
        };
        let started = attach(|env| {
            let root = self.root.get(env);
            let activity = root.get_context()?.cast::<Activity>()?;
            let window = activity.get_window()?;
            let whole = window.get_decor_view();
            let (width, height) = (whole.get_width(), whole.get_height());
            if width <= 0 || height <= 0 {
                return None;
            }
            // Sharp enough for text, and small enough for one message.
            let scale = (1500. / width.max(height) as f32).min(1.);
            let bitmap = Bitmap::create_bitmap_int_int_config(
                env,
                ((width as f32 * scale) as i32).max(1),
                ((height as f32 * scale) as i32).max(1),
                Bitmap_Config::argb_8888(env),
            );
            let image = bitmap.global();
            let done = answer.clone();
            let listener =
                PixelCopy_OnPixelCopyFinishedListener::from_fn_local(env, move |this, result| {
                    let env = this.env();
                    done((result == PixelCopy::SUCCESS).then(|| {
                        let out = ByteArrayOutputStream::new(env);
                        image
                            .get(env)
                            .compress(Bitmap_CompressFormat::jpeg(env), 85, out);
                        Picture {
                            format: "jpeg",
                            bytes: out.to_byte_array().map_or_else(Vec::new, |bytes| {
                                bytes.to_vec().into_iter().map(|b| b as u8).collect()
                            }),
                        }
                    }));
                });
            let handler = Handler::new_looper(env, Looper::get_main_looper(env)?);
            catch(|| {
                PixelCopy::request_window_bitmap_on_pixel_copy_finished_listener_handler(
                    env, window, bitmap, listener, handler,
                )
            })
            .ok()
        });
        if started.is_none() {
            answer(None);
        }
    }
    fn events(&self) -> EventSink {
        let key = self.key;
        EventSink::new(move |event| {
            let commands = WINDOWS.with(|windows| match event {
                Event::Press(id) => windows.press(key, id.generation()),
                Event::Adjust(id, value) => windows.adjust(key, id.generation(), value),
                Event::Edit(id, edit) => windows.edit(key, id.generation(), edit),
                _ => None,
            });
            if let Some(commands) = commands {
                attach(|env| host::deliver(env, key, commands));
            }
        })
    }
}

pub(super) fn opened(key: u64, root: &FrameLayout) {
    let window = WINDOWS.with(|windows| windows.window(key));
    if let Some(window) = window {
        let root = root.global();
        let shown = screen::show(window.number(), Host { key, root });
        SHOWN.with_borrow_mut(|all| all.insert(key, shown));
    }
}
pub(super) fn closed(key: u64) {
    let shown = SHOWN.with_borrow_mut(|all| all.remove(&key));
    drop(shown);
}
