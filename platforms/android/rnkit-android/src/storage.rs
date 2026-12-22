//! Android app-private storage. Bind the application context at mount, before
//! any API runs. Never hold an Activity or the first window in a static.
use rnkit_android_sdk::{
    Global, ObjectArray, Reference,
    android::content::Context,
    attach, catch,
    java::{
        lang::{Class, Object, String as JavaString},
        util::function::BiFunction,
    },
};
use rnkit_platform::device::{Reply, Request, Response};
use rnkit_runtime::dispatch::Subscription;
use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    rc::Rc,
    sync::{OnceLock, mpsc},
};

static ROOT: OnceLock<PathBuf> = OnceLock::new();
static STORE: OnceLock<(Global<Context>, Global<BiFunction>)> = OnceLock::new();

pub(crate) fn install(context: &Context) {
    if let Some(file) = context.get_no_backup_files_dir()
        && let Some(path) = file.get_absolute_path()
    {
        let _ = ROOT.set(path.to_string().into());
    }
    if STORE.get().is_some() {
        return;
    }
    let _ = catch(|| {
        let application = context.get_application_context()?;
        let env = application.env();
        let class = application
            .get_class_loader()?
            .load_class("dev.rnkit.RnkitSecrets")
            .ok()??;
        let store = class
            .get_constructor(ObjectArray::<Class>::new(env, 0))
            .ok()??
            .new_instance(ObjectArray::<Object>::new(env, 0))
            .ok()??
            .as_any()
            .cast::<BiFunction>()?;
        let _ = STORE.set((application.global(), store.global()));
        Some(())
    });
}

#[doc(hidden)]
pub fn data_root() -> Option<PathBuf> {
    ROOT.get().cloned()
}

#[derive(Clone, Copy, Debug)]
pub struct StoreUnavailable;

fn invoke(args: &[&str]) -> Result<Option<String>, StoreUnavailable> {
    let (context, store) = STORE.get().ok_or(StoreUnavailable)?;
    attach(|env| {
        catch(|| {
            let values = ObjectArray::<JavaString>::new(env, args.len());
            for (i, value) in args.iter().enumerate() {
                values.set(i, JavaString::from_rust(env, value));
            }
            let array = values.as_any().cast::<Object>().ok_or(StoreUnavailable)?;
            let result = store
                .get(env)
                .apply(context.get(env).upcast::<Object>(), array);
            result
                .map(|value| {
                    value
                        .as_any()
                        .cast::<JavaString>()
                        .map(|s| s.to_string())
                        .ok_or(StoreUnavailable)
                })
                .transpose()
        })
        .map_err(|_| StoreUnavailable)?
    })
}

#[doc(hidden)]
pub fn get(service: &str, key: &str) -> Result<Option<String>, StoreUnavailable> {
    invoke(&["get", &format!("host/{service}"), key])
}
#[doc(hidden)]
pub fn set(service: &str, key: &str, value: &str) -> Result<(), StoreUnavailable> {
    invoke(&["set", &format!("host/{service}"), key, value])?.ok_or(StoreUnavailable)?;
    Ok(())
}
#[doc(hidden)]
pub fn remove(service: &str, key: &str) -> Result<(), StoreUnavailable> {
    invoke(&["remove", &format!("host/{service}"), key])?.ok_or(StoreUnavailable)?;
    Ok(())
}

/// Read an older AES-GCM wrapped SharedPreferences entry. Only native
/// migration code can select a preference file or a Keystore alias.
pub fn wrapped_preference(
    preferences: &str,
    value: &str,
    iv: &str,
    alias: &str,
) -> Result<Option<String>, StoreUnavailable> {
    invoke(&["legacy", preferences, value, iv, alias])
}

fn execute(request: Request) -> Response {
    let result = match request {
        Request::Load { key, .. } => invoke(&["get", "screen", &key])
            .map(|text| text.map_or(Response::Nothing, Response::Text)),
        Request::Save { key, value, .. } => {
            invoke(&["set", "screen", &key, &value]).map(|_| Response::Done)
        }
        Request::Remove { key, .. } => invoke(&["remove", "screen", &key]).map(|_| Response::Done),
        _ => return Response::Unsupported,
    };
    result.unwrap_or(Response::Denied)
}

// A single FIFO for the UI thread keeps save followed by load ordered.
// Replies stay on that thread. Only request values cross to the worker.
struct Worker {
    requests: mpsc::Sender<Request>,
    pending: Rc<RefCell<VecDeque<Reply>>>,
    _ready: Subscription,
}
impl Worker {
    fn start() -> Option<Self> {
        let (requests, jobs) = mpsc::channel();
        let (results, answers) = mpsc::channel();
        let pending = Rc::new(RefCell::new(VecDeque::<Reply>::new()));
        let replies = pending.clone();
        let ready = Subscription::new(move || {
            while let Ok(result) = answers.try_recv() {
                let next = replies.borrow_mut().pop_front();
                if let Some(reply) = next {
                    reply(result);
                }
            }
        });
        let wake = ready.waker();
        std::thread::Builder::new()
            .name("rnkit-storage".into())
            .spawn(move || {
                for request in jobs {
                    if results.send(execute(request)).is_err() {
                        break;
                    }
                    wake.wake_by_ref();
                }
            })
            .ok()?;
        Some(Self {
            requests,
            pending,
            _ready: ready,
        })
    }
}
pub(crate) fn perform(request: Request, reply: Reply) {
    thread_local! {
        static WORKER: Option<Worker> = Worker::start();
    }
    WORKER.with(|worker| {
        if let Some(worker) = worker
            && worker.requests.send(request).is_ok()
        {
            worker.pending.borrow_mut().push_back(reply);
        } else {
            reply(Response::Denied);
        }
    });
}

/// An end of the app that the system remembers.
#[cfg(feature = "crash")]
#[derive(Clone, Debug)]
pub struct Exit {
    pub hang: bool,
    pub message: String,
    pub trace: String,
    /// Milliseconds since 1970.
    pub time: u64,
}

/// Crashes and hangs of earlier runs, from Android 11 on. A panic of Rust is
/// among them too when it ended the app.
#[cfg(feature = "crash")]
pub fn exits() -> Vec<Exit> {
    use rnkit_android_sdk::{
        PrimitiveArray,
        android::{
            app::{ActivityManager, ApplicationExitInfo},
            os::Build_VERSION,
        },
    };
    const CRASH: i32 = 4;
    const CRASH_NATIVE: i32 = 5;
    const NOT_RESPONDING: i32 = 6;
    let Some((context, _)) = STORE.get() else {
        return Vec::new();
    };
    attach(|env| {
        catch(|| {
            if Build_VERSION::sdk_int(env) < 30 {
                return Vec::new();
            }
            let service = context
                .get(env)
                .get_system_service(Context::ACTIVITY_SERVICE);
            let Some(manager) = service.and_then(|s| s.as_any().cast::<ActivityManager>()) else {
                return Vec::new();
            };
            let list = manager.get_historical_process_exit_reasons(
                context.get(env).get_package_name(),
                0,
                16,
            );
            let mut found = Vec::new();
            for at in 0..list.size() {
                let Some(exit) = list
                    .get(at)
                    .and_then(|e| e.as_any().cast::<ApplicationExitInfo>())
                else {
                    continue;
                };
                let reason = exit.get_reason();
                if !matches!(reason, CRASH | CRASH_NATIVE | NOT_RESPONDING) {
                    continue;
                }
                // Only a hang comes with a text. A native crash has a binary
                // record, whose summary is in the description.
                let trace = (reason == NOT_RESPONDING)
                    .then(|| exit.get_trace_input_stream().ok().flatten())
                    .flatten()
                    .map(|stream| {
                        let part = PrimitiveArray::<i8>::new(env, 8192);
                        let mut bytes = Vec::new();
                        while bytes.len() < 64 * 1024 {
                            match stream.read_byte_array(part) {
                                Ok(read @ 1..) => bytes.extend(
                                    part.to_vec()[..read as usize].iter().map(|b| *b as u8),
                                ),
                                _ => break,
                            }
                        }
                        let _ = stream.close();
                        String::from_utf8_lossy(&bytes).into_owned()
                    })
                    .unwrap_or_default();
                found.push(Exit {
                    hang: reason == NOT_RESPONDING,
                    message: exit
                        .get_description()
                        .map(|text| text.to_string())
                        .unwrap_or_default(),
                    trace,
                    time: exit.get_timestamp().max(0) as u64,
                });
            }
            found
        })
        .unwrap_or_default()
    })
}
