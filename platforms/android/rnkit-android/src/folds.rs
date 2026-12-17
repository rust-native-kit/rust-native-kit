//! The optional WindowManager dependency lives in this feature's Android
//! extension. The Kotlin collector owns its activity and never holds a Rust
//! pointer. The scoped Consumer is valid only while this host is attached.
use rnkit_android_sdk::{
    Global, ListenerScope, ObjectArray, PrimitiveArray, Reference,
    android::widget::FrameLayout,
    attach,
    java::{
        lang::{Class, Object, Runnable},
        util::function::{BiFunction, Consumer},
    },
};
use rnkit_layout::{Axis, FoldPosture, FoldReport, WindowFold, WindowSource};

struct Watch {
    stop: Global<Runnable>,
    _scope: ListenerScope,
}

impl Drop for Watch {
    fn drop(&mut self) {
        attach(|env| self.stop.get(env).run());
    }
}

fn install(root: Global<FrameLayout>, report: FoldReport) -> Watch {
    attach(|env| {
        let scope = ListenerScope::default();
        let view = root.get(env);
        let resources = view.get_resources().map(Reference::global);
        let loader = view
            .get_context()
            .and_then(|ctx| ctx.get_class_loader())
            .expect("application class loader");
        // Resolve only when an environment user attaches. All subsequent
        // communication uses standard platform interfaces.
        let class = loader
            .load_class("dev.rnkit.RnkitFolds")
            .expect("package the RNKit folds extension")
            .expect("RnkitFolds class");
        let observer = class
            .get_constructor(ObjectArray::<Class>::new(env, 0))
            .expect("public RnkitFolds constructor")
            .expect("RnkitFolds constructor")
            .new_instance(ObjectArray::<Object>::new(env, 0))
            .expect("create RnkitFolds")
            .expect("RnkitFolds instance")
            .as_any()
            .cast::<BiFunction>()
            .expect("RnkitFolds implements BiFunction");
        let callback = scope.install(|| {
            Consumer::from_fn_local(env, move |this, data| {
                let Some(values) = data.and_then(|v| v.as_any().cast::<PrimitiveArray<i32>>())
                else {
                    return;
                };
                let scale = resources
                    .as_ref()
                    .and_then(|r| r.get(this.env()).get_display_metrics())
                    .map_or(1., |m| m.density())
                    .max(0.1);
                let mut list = Vec::with_capacity(values.len() / 5);
                let mut rect = [0; 5];
                for i in 0..values.len() / 5 {
                    values.read(5 * i, &mut rect);
                    let [x, y, width, height, flags] = rect;
                    list.push(WindowFold {
                        x: x as f32 / scale,
                        y: y as f32 / scale,
                        width: width as f32 / scale,
                        height: height as f32 / scale,
                        axis: if flags & 1 != 0 {
                            Axis::Vertical
                        } else {
                            Axis::Horizontal
                        },
                        posture: if flags & 2 != 0 {
                            FoldPosture::HalfOpen
                        } else {
                            FoldPosture::Flat
                        },
                        separating: flags & 4 != 0,
                        occluding: flags & 8 != 0,
                    });
                }
                report(list);
            })
        });
        let stop = observer
            .apply(view.upcast::<Object>(), callback.upcast::<Object>())
            .and_then(|v| v.as_any().cast::<Runnable>())
            .expect("RnkitFolds returns a Runnable")
            .global();
        Watch {
            stop,
            _scope: scope,
        }
    })
}

pub(super) fn observe(source: WindowSource, root: &FrameLayout) -> WindowSource {
    let root = root.global();
    source.with_folds(move |report| install(root, report))
}
