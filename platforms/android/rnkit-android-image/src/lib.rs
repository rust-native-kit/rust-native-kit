//! Android networking and decoding live on OkHttp's workers. The native
//! ImageView and the pool only exchange Bitmap handles on the UI thread.
#![cfg(target_os = "android")]
use rnkit_android_sdk::{
    Any, Env, Global, Null, Reference,
    android::{
        content::{Context, res::ColorStateList},
        graphics::Bitmap,
        view::View,
        widget::{ImageView, ImageView_ScaleType},
    },
    attach,
};
use rnkit_image::{Frame, ImageFit, Lease, Pool, Source, freshness};
use rnkit_jni::{
    ClassSlot, Held, Method, string,
    sys::{JNIEnv, jobject, jstring, jvalue},
    value,
};
// The Android host registers its application class loader before opening
// a screen. A generated proxy alone can see only the boot class path.
fn helper() -> &'static ClassSlot {
    static CLASS: ClassSlot = ClassSlot::new(c"dev/rnkit/RnkitImages");
    &CLASS
}
static START: Method = Method::new(
    helper,
    c"start",
    c"(Landroid/content/Context;JLjava/lang/String;IIZ)V",
);
static CANCEL: Method = Method::new(helper, c"cancel", c"(J)V");
thread_local! {static POOL:Pool<Global<Bitmap>>=Pool::default();}

/// Manage the shared decoded thumbnail cache on the current UI thread.
pub fn image_cache() -> rnkit_image::ImageCache {
    POOL.with(Pool::cache)
}

pub struct Binding {
    frame: Frame,
    view: Global<ImageView>,
    lease: Option<Lease>,
}
impl Binding {
    pub fn new(env: Env<'_>, context: &Context, frame: &Frame) -> Self {
        let view = ImageView::new_context(env, context);
        // The views around it let their children draw outside.
        view.set_crop_to_padding(true);
        view.set_scale_type(if frame.fit == ImageFit::Cover {
            ImageView_ScaleType::center_crop(env)
        } else {
            ImageView_ScaleType::fit_center(env)
        });
        if !frame.alt.is_empty() {
            view.set_content_description(frame.alt.as_str())
        }
        Self {
            frame: frame.clone(),
            view: view.global(),
            lease: None,
        }
    }
    pub fn view<'a>(&'a self, env: Env<'a>) -> &'a View {
        self.view.get(env).upcast()
    }
    /// The color of an icon. A picture keeps its own.
    pub fn tint(&self, env: Env<'_>, color: i32) {
        if self.frame.tint {
            self.view
                .get(env)
                .set_image_tint_list(ColorStateList::value_of(env, color));
        }
    }
    pub fn set(&mut self, env: Env<'_>, scale: f32, source: &Source) {
        self.lease.take();
        self.view.get(env).set_image_bitmap(Null);
        let Some(key) = self.frame.request(source, scale.into()) else {
            return;
        };
        let view = self.view.clone();
        self.lease = Some(POOL.with(|pool| {
            pool.load(
                key,
                |job, r| {
                    let context = self.view.get(env).get_context().unwrap();
                    let url = string::temp(env, &r.url);
                    let args = [
                        jvalue {
                            l: context.as_any().as_raw(),
                        },
                        value(job as i64),
                        url.value(),
                        value(r.width as i32),
                        value(r.height as i32),
                        value(r.fit == ImageFit::Cover),
                    ];
                    // SAFETY: RnkitImages.start is static and takes this Context,
                    // a long, a String, two ints and a Boolean. Both references
                    // live through the call. The method returns void.
                    unsafe {
                        START.static_void(env, &args);
                    }
                },
                |job| {
                    attach(|env| {
                        // SAFETY: RnkitImages.cancel is static, takes the job
                        // token as its sole long argument and returns void.
                        unsafe {
                            CANCEL.static_void(env, &[value(job as i64)]);
                        }
                    })
                },
                move |bitmap| {
                    if let Some(bitmap) = bitmap {
                        attach(|env| view.get(env).set_image_bitmap(bitmap.get(env)))
                    }
                },
            )
        }));
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitImages_releaseDecoded(env: *mut JNIEnv, _: jobject) {
    // SAFETY: RnkitImages routes callbacks to the main looper. The JVM lends
    // this thread's environment until this synchronous cleanup returns.
    unsafe { rnkit_android_sdk::enter(env, |_| image_cache().clear()) }
}

#[unsafe(no_mangle)]
extern "system" fn Java_dev_rnkit_RnkitImages_finish(
    env: *mut JNIEnv,
    _: jobject,
    job: i64,
    image: jobject,
    bytes: i32,
    cc: jstring,
    age: i64,
) {
    // SAFETY: The Java method lends this thread, a policy String and a Bitmap until
    // return. Promote a checked non-null value before returning to the VM.
    unsafe {
        rnkit_android_sdk::enter(env, |env| {
            let policy = Any::from_raw(cc)
                .map(|s| string::read(env, s))
                .unwrap_or_default();
            let value = Any::from_raw(image)
                .and_then(|v| v.cast::<Bitmap>())
                .map(Reference::global);
            POOL.with(|pool| {
                pool.finish(
                    job as u64,
                    value,
                    bytes.max(0) as usize,
                    freshness(&policy, age.max(0) as u64),
                )
            });
        });
    }
}
