//! Java calls Rust: interfaces implemented by Rust values, on a Java VM of the build machine.
//! Without a JDK the tests report that and pass.
use rnkit_android_sdk::{
    Any, Env, Exception, Reference, attach, catch,
    java::{
        lang::{
            Integer, Object, Runnable, Runnable_Impl, String as JavaString, System, Thread,
            Throwable,
        },
        util::{
            ArrayList, Comparator, Iterator, Iterator_Impl,
            concurrent::{Callable, Executors},
            function::{Consumer, Function, Supplier},
        },
    },
};
use rnkit_jni::proxy::{self, Call};
use std::{
    cell::Cell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering},
    },
    time::Duration,
};

/// `false` when this machine has no Java VM to load.
fn java(body: impl for<'env> FnOnce(Env<'env>)) -> bool {
    match rnkit_jni::jvm::start(&["-Xcheck:jni"]) {
        Ok(()) => {
            attach(body);
            true
        }
        Err(reason) => {
            eprintln!("skipped: {reason}");
            false
        }
    }
}

fn int(object: Option<&Object>) -> i32 {
    let integer = object.and_then(|object| object.cast::<Integer>());
    integer.expect("an Integer").int_value()
}

fn boxed<'env>(env: Env<'env>, value: i32) -> Option<&'env Object> {
    Integer::value_of_int(env, value).map(|integer| integer.upcast())
}

#[test]
fn a_closure_answers_java_and_a_default_method_runs_in_java() {
    java(|env| {
        let list = ArrayList::new(env);
        for value in [5, 1, 4, 2, 3] {
            list.add(Integer::value_of_int(env, value));
        }
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = calls.clone();
        let descending = Comparator::from_fn(env, move |_, left, right| {
            seen.fetch_add(1, Ordering::Relaxed);
            int(right).cmp(&int(left)) as i32
        });
        list.sort(descending);
        assert_eq!(list.to_string(), "[5, 4, 3, 2, 1]");
        assert!(calls.load(Ordering::Relaxed) >= 4);

        // `reversed()` has a body in Java. Rust did not write one, so Java runs its own
        // and comes back to the closure with the arguments swapped.
        let ascending = descending.reversed().unwrap();
        assert!(!ascending.is_same(descending));
        list.sort(ascending);
        assert_eq!(list.to_string(), "[1, 2, 3, 4, 5]");
    });
}

struct Count(Arc<AtomicI32>);

impl Runnable_Impl for Count {
    fn run(&self, _this: &Runnable) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_shared_value_runs_on_a_java_thread() {
    java(|env| {
        let count = Arc::new(AtomicI32::new(0));
        let runnable = Runnable::implement(env, Count(count.clone()));
        runnable.run();
        let thread = Thread::new_runnable(env, runnable);
        thread.start();
        thread.join().unwrap();
        assert_eq!(count.load(Ordering::SeqCst), 2);
    });
}

#[test]
fn a_local_value_refuses_another_thread() {
    java(|env| {
        let hits = Rc::new(Cell::new(0));
        let seen = hits.clone();
        let runnable = Runnable::from_fn_local(env, move |_| seen.set(seen.get() + 1));
        runnable.run();
        assert_eq!(hits.get(), 1);

        let executor = Executors::new_single_thread_executor(env).unwrap();
        let future = executor.submit_runnable(runnable).unwrap();
        let error = future.get().unwrap_err();
        assert_eq!(
            error.class_name(),
            "java.util.concurrent.ExecutionException"
        );
        let thrown = error.throwable().get(env).cast::<Throwable>().unwrap();
        let cause = thrown.get_cause().unwrap();
        assert_eq!(cause.class_name(), "java.lang.IllegalStateException");
        executor.shutdown();
        assert_eq!(hits.get(), 1);
    });
}

#[test]
fn results_and_exceptions_cross_back() {
    java(|env| {
        let supplier = Supplier::from_fn(env, |this| {
            Some(JavaString::from_rust(this.env(), "from rust").upcast())
        });
        assert_eq!(supplier.get().unwrap().to_string(), "from rust");

        // Primitive arguments and results are boxed by Java and unboxed here.
        let double = Function::from_fn(env, |this, value| boxed(this.env(), int(value) * 2));
        assert_eq!(int(double.apply(boxed(env, 21))), 42);
        // `andThen` is a default method. Java composes two calls into Rust.
        let twice = double.and_then(double).unwrap();
        assert_eq!(int(twice.apply(boxed(env, 5))), 20);

        // An exception that the method declares is a result.
        let failing = Callable::from_fn(env, |this| {
            Err(Exception::new(this.env(), c"java/io/IOException", "disk"))
        });
        let error = failing.call().unwrap_err();
        assert_eq!(error.class_name(), "java.io.IOException");
        assert!(error.to_string().ends_with("disk"));

        // One that it does not declare unwinds out of the closure and reaches the Java caller.
        let throwing = Runnable::from_fn(env, |this| {
            Exception::new(this.env(), c"java/lang/IllegalArgumentException", "no").throw()
        });
        let error = catch(|| throwing.run()).unwrap_err();
        assert_eq!(error.class_name(), "java.lang.IllegalArgumentException");

        // A panic becomes a RuntimeException in Java.
        let panicking = Runnable::from_fn(env, |_| panic!("boom"));
        let error = catch(|| panicking.run()).unwrap_err();
        assert_eq!(error.class_name(), "java.lang.RuntimeException");
        assert!(error.to_string().contains("boom"));

        // The VM is still usable.
        assert_eq!(int(double.apply(boxed(env, 1))), 2);
    });
}

#[test]
fn object_methods_are_answered_without_rust() {
    java(|env| {
        let first = Runnable::from_fn(env, |_| {});
        let second = Runnable::from_fn(env, |_| {});
        assert!(first.equals(first));
        assert!(!first.equals(second));
        assert_eq!(first.hash_code(), first.hash_code());
        assert!(first.to_string().starts_with("java.lang.Runnable@rust"));
        assert!(first.is_instance_of::<Runnable>());
    });
}

struct Countdown(Cell<i32>);

impl Iterator_Impl for Countdown {
    fn has_next(&self, _this: &Iterator) -> bool {
        self.0.get() > 0
    }

    fn next<'env>(&self, this: &'env Iterator) -> Option<&'env Object> {
        let value = self.0.get();
        self.0.set(value - 1);
        boxed(this.env(), value)
    }
}

#[test]
fn a_trait_with_default_methods() {
    java(|env| {
        let iterator = Iterator::implement_local(env, Countdown(Cell::new(3)));
        let sum = Rc::new(Cell::new(0));
        let total = sum.clone();
        // Java's `forEachRemaining` drives `hasNext` and `next` in Rust.
        iterator.for_each_remaining(Consumer::from_fn_local(env, move |_, value| {
            total.set(total.get() + int(value));
        }));
        assert_eq!(sum.get(), 6);
        assert!(!iterator.has_next());
        // Java's `remove` throws.
        let error = catch(|| iterator.remove()).unwrap_err();
        assert_eq!(
            error.class_name(),
            "java.lang.UnsupportedOperationException"
        );
    });
}

struct Flag(Arc<AtomicBool>);

impl Drop for Flag {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Runnable_Impl for Flag {
    fn run(&self, _this: &Runnable) {}
}

fn collected(dropped: &AtomicBool) -> bool {
    for _ in 0..100 {
        if dropped.load(Ordering::SeqCst) {
            return true;
        }
        // A new scope each time, which is where a thread picks up its own released values.
        attach(|env| {
            System::gc(env);
            System::run_finalization(env);
        });
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn java_drops_the_rust_value() {
    if !java(|_| {}) {
        return;
    }
    // Run on a thread of its own, so that no outer scope keeps the local references.
    std::thread::spawn(|| {
        let shared = Arc::new(AtomicBool::new(false));
        let flag = shared.clone();
        attach(move |env| Runnable::implement(env, Flag(flag)).run());
        assert!(
            collected(&shared),
            "a shared value is dropped by the finalizer"
        );

        // A local value is dropped by its own thread, never by the finalizer thread.
        let local = Arc::new(AtomicBool::new(false));
        let flag = local.clone();
        let thread = std::thread::current().id();
        attach(move |env| {
            let guard = (Flag(flag), Rc::new(thread));
            let runnable = Runnable::from_fn_local(env, move |_| {
                assert_eq!(*guard.1, std::thread::current().id());
            });
            runnable.run();
        });
        assert!(collected(&local), "a local value is dropped by its owner");
    })
    .join()
    .unwrap();
}

/// A dispatcher written by hand that finds the method by its name only.
fn by_name<'env>(
    value: &Arc<AtomicI32>,
    call: &Call<'env>,
) -> Result<Option<&'env Any>, Exception> {
    match call.find(&["run()"]) {
        Some(0) => {
            value.fetch_add(1, Ordering::SeqCst);
            Ok(None)
        }
        _ => Err(call.unknown()),
    }
}

#[test]
fn the_slow_path_finds_a_method_by_name() {
    java(|env| {
        let count = Arc::new(AtomicI32::new(0));
        // SAFETY: `Runnable` is an interface and the dispatcher reads no argument.
        let runnable: &Runnable = unsafe { proxy::shared(env, count.clone(), by_name) };
        runnable.run();
        runnable.run();
        assert_eq!(count.load(Ordering::SeqCst), 2);

        // A method without an answer is an exception in Java, not a crash.
        // SAFETY: As above.
        let comparator: &Comparator = unsafe { proxy::shared(env, count.clone(), by_name) };
        let error = catch(|| comparator.compare(boxed(env, 1), boxed(env, 2))).unwrap_err();
        assert_eq!(
            error.class_name(),
            "java.lang.UnsupportedOperationException"
        );
        assert!(
            error.to_string().contains(
                "compare(Ljava/lang/Object;Ljava/lang/Object;) is not implemented in Rust"
            )
        );
    });
}

#[test]
fn detached_views_revoke_local_listeners_but_leave_other_views_live() {
    java(|env| {
        let first = proxy::ListenerScope::default();
        let next = proxy::ListenerScope::default();
        let calls = Rc::new(Cell::new(0));
        let listener = || {
            let marked = calls.clone();
            Runnable::from_fn_local(env, move |_| marked.set(marked.get() + 1))
        };
        let (old, current, compare, after_nested) = first.install(|| {
            let old = listener();
            let current = next.install(listener);
            let compare = Comparator::from_fn_local(env, |_, _, _| 7);
            (old, current, compare, listener())
        });
        let independent = listener();
        old.run();
        assert_eq!(compare.compare(boxed(env, 1), boxed(env, 2)), 7);
        drop(first);
        old.run();
        after_nested.run();
        assert_eq!(compare.compare(boxed(env, 1), boxed(env, 2)), 0);
        assert_eq!(calls.get(), 1);
        assert_eq!(Rc::strong_count(&calls), 3);
        current.run();
        drop(next);
        current.run();
        independent.run();
        assert_eq!(calls.get(), 3);
    });
}

#[test]
fn owner_exit_drops_a_local_value_even_if_java_still_holds_the_proxy() {
    if !java(|_| {}) {
        return;
    }
    let dropped = Arc::new(AtomicBool::new(false));
    let flag = dropped.clone();
    let proxy = std::thread::spawn(move || {
        attach(move |env| {
            let proxy = Runnable::implement_local(env, Flag(flag));
            proxy.run();
            proxy.global()
        })
    })
    .join()
    .unwrap();
    assert!(dropped.load(Ordering::SeqCst));
    attach(|env| {
        let error = catch(|| proxy.get(env).run()).unwrap_err();
        assert_eq!(error.class_name(), "java.lang.IllegalStateException");
    });
}
