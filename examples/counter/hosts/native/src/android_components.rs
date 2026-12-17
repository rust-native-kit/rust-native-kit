//! The components of the counter that Rust makes. The manifest names them and
//! no Kotlin class stands for a name: Android asks `dev.rnkit.Components`,
//! which loads this library and asks here.
use rust_native::android::{activity, sdk::components};

components! {
    // The counter, and the screen with a Switch of Android itself.
    "dev.rnkit.counter.Home" => |env| probe::seen(env, activity(env, counter::home)),
    "dev.rnkit.counter.Switches" => |env| activity(env, counter::switches),
    #[cfg(feature = "jni-probe")]
    "dev.rnkit.probe.Worker" => probe::worker,
    #[cfg(feature = "jni-probe")]
    "dev.rnkit.probe.Heard" => probe::heard,
    #[cfg(feature = "jni-probe")]
    "dev.rnkit.probe.Names" => probe::names,
}

#[cfg(not(feature = "jni-probe"))]
mod probe {
    pub fn seen<T>(_env: rust_native::android::sdk::Env<'_>, made: T) -> T {
        made
    }
}

/// Debug APK only. The three other kinds of component, each a class that
/// Rust writes. They say in the log what Android told them.
#[cfg(feature = "jni-probe")]
mod probe {
    use rnkit_android_sdk::{
        Env, Reference, Subclass,
        android::{
            app::Service,
            content::{BroadcastReceiver, ContentProvider},
            database::MatrixCursor,
            util::Log,
        },
        extend,
        java::lang::{Integer, String as JavaString},
    };
    use rnkit_jni::ObjectArray;
    use std::sync::atomic::{AtomicI32, Ordering};

    fn say(env: Env<'_>, line: &str) {
        Log::i_string_string(env, "RnkitComponent", line);
    }

    /// Says which class Android got for a name of the manifest.
    pub fn seen<'env, T: Reference>(env: Env<'env>, made: &'env T) -> &'env T {
        let class = made.as_any().class_name();
        say(env, &format!("activity class={class}"));
        made
    }

    /// A started service. It stops itself after every start.
    struct Worker {
        starts: AtomicI32,
    }

    fn workers(env: Env<'_>) -> Subclass<Service, Worker> {
        extend::<Service, Worker>(env, |class| {
            // `Service` has no body for this one. Nobody binds to the worker.
            class.on_bind(|_, _, _| None);
            class.on_create(|_, this| {
                this.above().on_create();
                let class = this.as_any().class_name();
                say(this.env(), &format!("service created class={class}"));
            });
            class.on_start_command(|worker, this, intent, _, id| {
                let word = intent
                    .and_then(|intent| intent.get_string_extra("word"))
                    .map_or_else(String::new, |word| word.to_string());
                let count = worker.starts.fetch_add(1, Ordering::Relaxed) + 1;
                say(this.env(), &format!("service start={count} word={word}"));
                this.stop_self_int(id);
                Service::START_NOT_STICKY
            });
            class.on_destroy(|_, this| {
                say(this.env(), "service destroyed");
                this.above().on_destroy();
            });
        })
    }

    pub fn worker(env: Env<'_>) -> &Service {
        let worker = Worker {
            starts: AtomicI32::new(0),
        };
        workers(env).new(env, worker)
    }

    /// A receiver of the manifest. `am broadcast` prints the result it sets.
    struct Heard;

    pub fn heard(env: Env<'_>) -> &BroadcastReceiver {
        extend::<BroadcastReceiver, Heard>(env, |class| {
            class.on_receive(|_, this, _, intent| {
                let word = intent
                    .and_then(|intent| intent.get_string_extra("word"))
                    .map_or_else(String::new, |word| word.to_string());
                let class = this.as_any().class_name();
                say(this.env(), &format!("received word={word} class={class}"));
                this.set_result_data(format!("heard {word}").as_str());
            });
        })
        .new(env, Heard)
    }

    /// A provider that answers a query from Rust. Android makes it before any
    /// Activity, and asks it on a thread of its own.
    struct Names;

    const NAMES: [&str; 4] = ["Hana", "Duri", "Sena", "Nana"];

    pub fn names(env: Env<'_>) -> &ContentProvider {
        extend::<ContentProvider, Names>(env, |class| {
            // The six methods that `ContentProvider` has no body for.
            class.on_create(|_, this| {
                let class = this.as_any().class_name();
                say(this.env(), &format!("provider created class={class}"));
                true
            });
            class.get_type(|_, _, _| None);
            class.insert(|_, _, _, _| None);
            class.delete(|_, _, _, _, _| 0);
            class.update(|_, _, _, _, _, _| 0);
            class.query(|_, this, uri, _, _, _, _| {
                let env = this.env();
                // content://<authority>/<part>: the names that have the part.
                let part = uri
                    .get_last_path_segment()
                    .map_or_else(String::new, |part| part.to_string());
                let columns = ObjectArray::<JavaString>::new(env, 2);
                columns.set(0, "name");
                columns.set(1, "length");
                let cursor = MatrixCursor::new_string_array(env, columns);
                for name in NAMES.iter().filter(|name| name.contains(&part)) {
                    let row = cursor.new_row().expect("a row");
                    row.add(*name);
                    row.add(Integer::value_of_int(env, name.len() as i32));
                }
                Some(cursor.upcast())
            });
        })
        .new(env, Names)
    }
}
