//! The functions that an app marks with `#[api]`.
//!
//! In a finished app they are ordinary functions. While the screens of the
//! app run in the interpreter, for hot reload or after an update over the
//! air, these functions stay machine code in the app as it was built. A
//! screen then calls one through the interpreter's door: the arguments leave
//! as bytes, the function runs in the host, and its value comes back.
use serde::{Serialize, de::DeserializeOwned};

/// A value that can cross between a screen and an `#[api]` function.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot cross between a screen and an #[api] function",
    label = "an #[api] function takes and gives values that serde can write and read",
    note = "derive `serde::Serialize` and `serde::Deserialize` for `{Self}`, or pass a value that has them"
)]
pub trait Wire: Serialize + DeserializeOwned {}
impl<T: Serialize + DeserializeOwned> Wire for T {}

/// The owned form of an argument, which may be borrowed where it is used.
pub type Owned<T> = <T as ToOwned>::Owned;

pub fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, String> {
    rmp_serde::to_vec_named(value).map_err(|e| e.to_string())
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    rmp_serde::from_slice(bytes).map_err(|e| e.to_string())
}

/// An answer starts with one byte: zero before the value, one before the
/// words of a failure.
#[cfg(not(rnkit_vm_guest))]
fn seal(result: Result<Vec<u8>, String>) -> Vec<u8> {
    let (mark, body) = match result {
        Ok(bytes) => (0, bytes),
        Err(words) => (1, words.into_bytes()),
    };
    let mut answer = Vec::with_capacity(body.len() + 1);
    answer.push(mark);
    answer.extend(body);
    answer
}

#[cfg(any(rnkit_vm_guest, test))]
fn open(answer: &[u8]) -> Result<&[u8], String> {
    match answer.split_first() {
        Some((0, value)) => Ok(value),
        Some((1, words)) => Err(String::from_utf8_lossy(words).into_owned()),
        _ => Err("the app gave no answer".into()),
    }
}

#[cfg(not(rnkit_vm_guest))]
pub use host::{Function, Later, Run, add, make_view, serve};

/// The side of the app as it was built.
#[cfg(not(rnkit_vm_guest))]
mod host {
    use super::seal;
    use crate::callback::host::calling;
    use rnkit_dispatch::Subscription;
    use rnkit_platform::{
        api::Entry,
        device::{Response, host::promise},
    };
    use std::{
        cell::RefCell,
        collections::HashMap,
        future::Future,
        panic::{AssertUnwindSafe, catch_unwind},
        pin::Pin,
        rc::{Rc, Weak},
        sync::{Mutex, OnceLock},
        task::{Context, Poll},
    };

    pub type Later = Pin<Box<dyn Future<Output = Result<Vec<u8>, String>>>>;

    /// How a function is started from the bytes of its arguments.
    #[derive(Clone, Copy)]
    pub enum Run {
        /// It answers before it returns.
        Now(fn(&[u8]) -> Result<Vec<u8>, String>),
        /// An `async fn`. It answers on a later turn of the UI thread.
        Later(fn(&[u8]) -> Result<Later, String>),
        /// Builds platform hooks on the UI thread. Never callable as an API.
        View(rnkit_platform::api::Factory),
    }

    /// One `#[api]` function of the app. The attribute writes this.
    pub struct Function {
        /// The package, file and name, and a mark of what the function says.
        /// A screen asks for exactly this, so a function that has changed
        /// since the app was built is not found.
        key: &'static str,
        run: Run,
        next: OnceLock<Option<&'static Function>>,
    }
    impl Function {
        pub const fn new(key: &'static str, run: Run) -> Self {
            Self {
                key,
                run,
                next: OnceLock::new(),
            }
        }
    }

    /// The functions form a chain through themselves, so that adding one
    /// needs no memory: each is added while the program loads, before `main`.
    static LAST: Mutex<Option<&'static Function>> = Mutex::new(None);

    /// Add one function of the app. `#[api]` calls this as the program
    /// loads. A second call for the same function changes nothing.
    pub fn add(function: &'static Function) {
        let mut last = LAST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if function.next.set(*last).is_ok() {
            *last = Some(function);
        }
    }

    fn find(key: &str) -> Option<&'static Function> {
        let mut next = *LAST.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        while let Some(function) = next {
            if function.key == key {
                return Some(function);
            }
            next = function.next.get().copied().flatten();
        }
        None
    }

    /// Let the interpreter of this thread find the `#[api]` functions.
    pub fn serve() {
        rnkit_platform::api::install(resolve);
        rnkit_platform::api::install_views(|key| match find(key)?.run {
            Run::View(make) => Some(make),
            _ => None,
        });
        rnkit_platform::api::on_hush(|guest, token| {
            // The guest allocates callback and request tokens from one counter.
            crate::callback::host::hush(guest, token);
            let pending = CALLS.with_borrow_mut(|all| all.remove(&(guest, token)));
            drop(pending);
        });
        rnkit_platform::api::on_retire(retire);
    }

    fn retire(guest: u64) {
        crate::callback::host::retire(guest);
        // Dropping an app future can run user destructors. Do it after the
        // registry borrow has ended.
        let pending = CALLS.try_with(|calls| {
            calls
                .borrow_mut()
                .extract_if(|_, call| call.guest == guest)
                .collect::<Vec<_>>()
        });
        drop(pending);
    }

    fn resolve(key: &str) -> Option<Entry> {
        let run = find(key)?.run;
        Some(match run {
            Run::View(_) => return None,
            Run::Now(run) => {
                Box::new(move |input, _| Some(seal(guarded(|| calling(|| run(input))))))
            }
            Run::Later(start) => Box::new(move |input, token| {
                let answer = Box::new(promise(token));
                match guarded(|| calling(|| start(input))) {
                    Ok(future) => spawn(token, future, answer),
                    Err(words) => answer(Response::Bytes(seal(Err(words)))),
                }
                None
            }),
        })
    }

    /// A panic in a function of the app must not take the interpreter with
    /// it. The screen that called hears what was said.
    pub fn make_view(
        make: impl FnOnce() -> Result<rnkit_platform::api::NativeView, String>,
    ) -> Result<rnkit_platform::api::NativeView, String> {
        guarded(|| {
            calling(|| {
                let view = make()?;
                if crate::callback::host::plain_arguments() {
                    view.session.allow_reuse();
                }
                Ok(view)
            })
        })
    }

    fn guarded<T>(run: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|panic| Err(crate::panic_message(panic)))
    }

    type Answer = Box<dyn FnOnce(Response)>;
    struct Call {
        id: u64,
        guest: u64,
        poller: Subscription,
        future: RefCell<Option<Later>>,
        answer: RefCell<Option<Answer>>,
    }
    thread_local! {
        static CALLS: RefCell<HashMap<(u64,u64), Rc<Call>>> = RefCell::default();
    }

    /// The future belongs to no screen of the host: the screen that waits for
    /// it lives in the interpreter. It is polled on the UI thread, as the
    /// task of a finished app would poll it.
    fn spawn(id: u64, future: Later, answer: Answer) {
        let call = Rc::new_cyclic(|this: &Weak<Call>| {
            let this = this.clone();
            Call {
                id,
                guest: rnkit_platform::device::host::asking(),
                poller: Subscription::new(move || {
                    if let Some(call) = this.upgrade() {
                        call.poll()
                    }
                }),
                future: RefCell::new(Some(future)),
                answer: RefCell::new(Some(answer)),
            }
        });
        let waker = call.poller.waker();
        CALLS.with_borrow_mut(|all| all.insert((call.guest, id), call));
        waker.wake();
    }

    impl Call {
        fn poll(&self) {
            let Some(mut future) = self.future.take() else {
                return;
            };
            let waker = self.poller.waker();
            let mut ctx = Context::from_waker(&waker);
            let result = catch_unwind(AssertUnwindSafe(|| {
                #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
                let _entered = match crate::native::enter() {
                    Ok(entered) => entered,
                    Err(e) => return Poll::Ready(Err(e.to_string())),
                };
                future.as_mut().poll(&mut ctx)
            }))
            .unwrap_or_else(|panic| Poll::Ready(Err(crate::panic_message(panic))));
            match result {
                Poll::Pending => {
                    self.future.replace(Some(future));
                }
                Poll::Ready(result) => {
                    let call = CALLS.with_borrow_mut(|all| all.remove(&(self.guest, self.id)));
                    if let Some(answer) = self.answer.take() {
                        answer(Response::Bytes(seal(result)))
                    }
                    drop(call);
                }
            }
        }
    }

    #[test]
    fn cancelling_a_call_keeps_the_same_token_of_another_guest() {
        use rnkit_platform::device::{Request, host, request};
        serve();
        host::replaced();
        let call = || {
            let hold = Rc::new(());
            let check = Rc::downgrade(&hold);
            spawn(
                42,
                Box::pin(async move {
                    let _guard = hold;
                    std::future::pending().await
                }),
                Box::new(|_| panic!("cancelled call answered")),
            );
            check
        };
        let original = call();
        let (guest, candidate) = host::starting(call);
        request(Request::Hush(42), |_| {});
        assert!(original.upgrade().is_none());
        assert!(candidate.upgrade().is_some());
        host::discard(guest);
        assert!(candidate.upgrade().is_none());
    }

    #[test]
    fn retiring_a_guest_drops_only_its_unfinished_api_calls() {
        use rnkit_platform::device::host;
        serve();
        host::replaced();
        let pending = || {
            let keep = Rc::new(());
            let alive = Rc::downgrade(&keep);
            spawn(
                1,
                Box::pin(async move {
                    let _keep = keep;
                    std::future::pending().await
                }),
                Box::new(|_| panic!("cancelled call answered")),
            );
            alive
        };
        let current = pending();
        let (id, candidate) = host::starting(pending);
        rnkit_dispatch::drain();
        host::discard(id);
        assert!(candidate.upgrade().is_none());
        assert!(current.upgrade().is_some());
        host::replaced();
        assert!(current.upgrade().is_none());
    }
}

/// The side of a screen in the interpreter.
#[cfg(rnkit_vm_guest)]
pub mod guest {
    use super::{decode, encode, open};
    use rnkit_platform::device::{Response, guest};
    use serde::{Serialize, de::DeserializeOwned};
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        task::{Context, Poll, Waker},
    };

    /// The import of one `#[api]` function: where its arguments are, how long
    /// they are, and the number of a later answer or zero for one at once.
    /// It gives the length of the answer that waits.
    pub type Call = extern "C" fn(*const u8, u32, u64) -> u32;
    /// The import that copies the answer that waits.
    pub type Take = extern "C" fn(*mut u8);

    fn sent<A: Serialize>(name: &str, args: &A) -> Vec<u8> {
        encode(args).unwrap_or_else(|e| {
            panic!("#[api] function `{name}`: an argument cannot be sent ({e})")
        })
    }
    fn received<R: DeserializeOwned>(name: &str, answer: &[u8]) -> R {
        open(answer)
            .and_then(decode)
            .unwrap_or_else(|e| panic!("#[api] function `{name}`: {e}"))
    }

    /// Call a function that answers before it returns.
    pub fn now<A: Serialize, R: DeserializeOwned>(
        call: Call,
        take: Take,
        name: &str,
        args: &A,
    ) -> R {
        let input = sent(name, args);
        let len = call(input.as_ptr(), input.len() as u32, 0) as usize;
        let mut answer = vec![0; len];
        take(answer.as_mut_ptr());
        received(name, &answer)
    }

    #[derive(Default)]
    struct Slot {
        answer: Option<Response>,
        waker: Option<Waker>,
    }
    struct Wait {
        token: u64,
        slot: Rc<RefCell<Slot>>,
    }
    impl Future for Wait {
        type Output = Response;
        fn poll(self: Pin<&mut Self>, ctx: &mut Context<'_>) -> Poll<Response> {
            let mut slot = self.slot.borrow_mut();
            match slot.answer.take() {
                Some(answer) => Poll::Ready(answer),
                None => {
                    slot.waker = Some(ctx.waker().clone());
                    Poll::Pending
                }
            }
        }
    }
    impl Drop for Wait {
        fn drop(&mut self) {
            // Nobody waits any more, such as when the screen was closed.
            guest::forget(self.token);
            if self.slot.borrow().waker.is_some() {
                // The caller left before the reply. Stop polling the host
                // future too, as happens for a direct native call.
                use rnkit_platform::device::{Request, request};
                request(Request::Hush(self.token), |_| {});
            }
        }
    }

    /// Call an `async fn`. Like the function itself, nothing starts before
    /// the first poll.
    pub async fn later<A: Serialize, R: DeserializeOwned>(call: Call, name: &str, args: &A) -> R {
        let input = sent(name, args);
        let slot = Rc::<RefCell<Slot>>::default();
        let arrived = slot.clone();
        let token = guest::expect(Box::new(move |response| {
            let waker = {
                let mut slot = arrived.borrow_mut();
                slot.answer = Some(response);
                slot.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake()
            }
        }));
        call(input.as_ptr(), input.len() as u32, token);
        match (Wait { token, slot }).await {
            Response::Bytes(answer) => received(name, &answer),
            other => panic!("#[api] function `{name}`: the app answered {other:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
    struct Person {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none", default)]
        age: Option<u8>,
        #[serde(flatten)]
        more: std::collections::BTreeMap<String, f64>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
    #[serde(untagged)]
    enum Either {
        Number(u64),
        Words(String),
    }

    #[test]
    fn values_keep_the_meaning_of_their_serde_attributes() {
        let person = Person {
            name: "애".into(),
            age: None,
            more: [("height".to_owned(), f64::NAN)].into(),
        };
        let back: Person = decode(&encode(&person).unwrap()).unwrap();
        assert_eq!((back.name.as_str(), back.age), ("애", None));
        assert!(back.more["height"].is_nan());
        let both = (
            Either::Number(7),
            Either::Words("seven".into()),
            u64::MAX,
            vec![1u8, 2],
        );
        let back: (Either, Either, u64, Vec<u8>) = decode(&encode(&both).unwrap()).unwrap();
        assert_eq!(back, both);
        // A borrowed argument is read as the value that owns it.
        let words: Owned<str> = decode(&encode("by reference").unwrap()).unwrap();
        assert_eq!(words, "by reference");
    }

    #[test]
    fn an_answer_says_whether_it_is_a_value_or_a_failure() {
        assert_eq!(open(&seal(Ok(vec![7, 8]))), Ok(&[7, 8][..]));
        assert_eq!(
            open(&seal(Err("no such row".into()))),
            Err("no such row".into())
        );
        assert!(open(&[]).is_err());
    }

    fn double(input: &[u8]) -> Result<Vec<u8>, String> {
        let (n,): (u32,) = decode(input)?;
        encode(&(n * 2))
    }
    fn slow(input: &[u8]) -> Result<Later, String> {
        let (n,): (u32,) = decode(input)?;
        Ok(Box::pin(async move {
            crate::sleep(std::time::Duration::from_millis(20)).await;
            if n == 0 {
                panic!("zero is not allowed");
            }
            encode(&(n + 1))
        }))
    }
    static DOUBLE: Function = Function::new("test/src/calls.rs:double#1", Run::Now(double));
    static SLOW: Function = Function::new("test/src/calls.rs:slow#1", Run::Later(slow));

    #[test]
    fn the_host_finds_runs_and_answers_the_functions_of_the_app() {
        use rnkit_platform::device::{Response, host};
        for function in [&DOUBLE, &SLOW, &DOUBLE] {
            add(function);
        }
        serve();
        assert!(rnkit_platform::api::resolve("test/src/calls.rs:double#2").is_none());
        let mut double = rnkit_platform::api::resolve("test/src/calls.rs:double#1").unwrap();
        let answer = double(&encode(&(21u32,)).unwrap(), 0).unwrap();
        assert_eq!(decode::<u32>(open(&answer).unwrap()), Ok(42));
        // Arguments of another shape fail in words, without a panic.
        let answer = double(&encode(&("twenty",)).unwrap(), 0).unwrap();
        assert!(open(&answer).is_err());

        let mut slow = rnkit_platform::api::resolve("test/src/calls.rs:slow#1").unwrap();
        assert!(slow(&encode(&(4u32,)).unwrap(), 11).is_none());
        assert!(slow(&encode(&(0u32,)).unwrap(), 12).is_none());
        let started = std::time::Instant::now();
        let mut answers = Vec::new();
        while answers.len() < 2 {
            assert!(
                started.elapsed().as_secs() < 5,
                "the functions never answered"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
            rnkit_dispatch::drain();
            answers.extend(host::answers());
        }
        answers.sort_by_key(|(token, _)| *token);
        let Response::Bytes(first) = &answers[0].1 else {
            panic!()
        };
        assert_eq!(
            (answers[0].0, decode::<u32>(open(first).unwrap())),
            (11, Ok(5))
        );
        let Response::Bytes(second) = &answers[1].1 else {
            panic!()
        };
        assert_eq!(open(second), Err("zero is not allowed".into()));
    }
}
