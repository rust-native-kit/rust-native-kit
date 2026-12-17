//! Java calls Rust: classes of the platform that Rust extends, on a Java VM of the build machine.
//! Without a JDK the tests report that and pass.
use rnkit_android_sdk::{
    Any, Env, Exception, Reference, Subclass, attach, catch, components, extend, extend_local,
    java::{
        io::{InputStream, StringWriter, Writer},
        lang::{
            Appendable, Comparable, Integer, Object, Runnable, String as JavaString, System,
            Thread, ThreadLocal,
        },
        util::{
            AbstractList, ArrayList, Collections, Iterator, LinkedHashMap, PrimitiveIterator_OfInt,
            Random, RandomAccess, ResourceBundle, TreeSet, function::Supplier,
        },
    },
};
use std::{
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicUsize, Ordering},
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

/// Has Java collect what it can until `done` says so.
fn collected(done: impl Fn() -> bool) -> bool {
    for _ in 0..200 {
        if done() {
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

struct Squares {
    count: i32,
}

/// A `java.util.AbstractList` whose elements Rust computes.
fn squares(env: Env<'_>) -> Subclass<AbstractList, Squares> {
    extend::<AbstractList, Squares>(env, |class| {
        class.size(|squares, _| squares.count);
        class.get(|_, this, index| {
            Integer::value_of_int(this.env(), index * index).map(|square| square.upcast())
        });
    })
}

#[test]
fn a_rust_value_answers_the_methods_of_an_abstract_class() {
    java(|env| {
        let class = squares(env);
        assert!(
            class
                .name()
                .starts_with("dev.rnkit.extend.AbstractList_Squares_"),
            "{}",
            class.name()
        );
        let list = class.new(env, Squares { count: 4 });
        assert_eq!(list.class_name(), class.name());
        assert_eq!(list.size(), 4);
        // Java walks the list with its own iterator, which asks Rust for every element.
        assert_eq!(list.to_string(), "[0, 1, 4, 9]");
        assert!(list.contains(Integer::value_of_int(env, 9)));
        assert_eq!(list.index_of(Integer::value_of_int(env, 4)), 2);

        assert_eq!(class.state(list).map(|squares| squares.count), Some(4));
        // An object of another class holds no such value.
        assert!(class.state(ArrayList::new(env)).is_none());
        // The class is written once.
        assert_eq!(squares(env).name(), class.name());

        // A method that Rust did not override is the one of the class above.
        let refused = catch(|| list.add(Integer::value_of_int(env, 1))).unwrap_err();
        assert_eq!(
            refused.class_name(),
            "java.lang.UnsupportedOperationException"
        );
    });
}

struct Counted {
    added: AtomicI32,
    changes: AtomicI32,
}

#[test]
fn the_class_above_and_its_protected_members_are_reached() {
    java(|env| {
        let class = extend::<ArrayList, Counted>(env, |class| {
            class.add(|counted, this, element| {
                counted.added.fetch_add(1, Ordering::Relaxed);
                // `super.add(element)`
                this.above().add(element)
            });
            class.clear(|counted, this| {
                // A protected method and a protected field of `java.util.AbstractList`.
                this.protected().remove_range(0, this.size());
                counted
                    .changes
                    .store(this.protected().mod_count(), Ordering::Relaxed);
            });
        });
        // A constructor with an argument takes the Rust value first.
        let list = class.new_int(
            env,
            Counted {
                added: AtomicI32::new(0),
                changes: AtomicI32::new(0),
            },
            8,
        );
        for value in 0..3 {
            assert!(list.add(Integer::value_of_int(env, value)));
        }
        let counted = class.state(list).expect("the value of the list");
        assert_eq!(counted.added.load(Ordering::Relaxed), 3);
        assert_eq!(list.to_string(), "[0, 1, 2]");

        list.clear();
        assert_eq!(list.size(), 0);
        // Three calls of `add` and one of `removeRange` changed the list.
        assert_eq!(counted.changes.load(Ordering::Relaxed), 4);
    });
}

struct Newest {
    keep: i32,
}

#[test]
fn a_protected_method_is_overridden() {
    java(|env| {
        let class = extend::<LinkedHashMap, Newest>(env, |class| {
            class.remove_eldest_entry(|newest, this, _eldest| this.size() > newest.keep);
        });
        let map = class.new(env, Newest { keep: 2 });
        for value in 0..5 {
            map.put(
                Integer::value_of_int(env, value),
                Integer::value_of_int(env, value * 10),
            );
        }
        assert_eq!(map.to_string(), "{3=30, 4=40}");
    });
}

struct Loud {
    calls: AtomicI32,
}

#[test]
fn a_method_answers_under_every_result_type_it_has() {
    java(|env| {
        // `StringWriter.append(char)` returns a `StringWriter`. `Writer` declares the
        // method with a `Writer` and `Appendable` with an `Appendable`.
        let class = extend::<StringWriter, Loud>(env, |class| {
            class.append_char(|loud, this, letter| {
                loud.calls.fetch_add(1, Ordering::Relaxed);
                let upper = (letter as u8).to_ascii_uppercase();
                this.above().append_char(u16::from(upper));
                Some(this.object())
            });
        });
        let writer = class.new(
            env,
            Loud {
                calls: AtomicI32::new(0),
            },
        );
        let same = writer.append_char(u16::from(b'a')).expect("the writer");
        assert!(same.is_same(writer));
        writer
            .upcast::<Writer>()
            .append_char(u16::from(b'b'))
            .unwrap();
        writer
            .upcast::<Appendable>()
            .append_char(u16::from(b'c'))
            .unwrap();
        assert_eq!(writer.to_string(), "ABC");
        let loud = class.state(writer).expect("the value of the writer");
        assert_eq!(loud.calls.load(Ordering::Relaxed), 3);

        // The class has the method once for each result type, and the native method behind them.
        let methods = writer
            .get_class()
            .expect("the class of the writer")
            .get_declared_methods()
            .unwrap()
            .expect("the methods of the class");
        assert_eq!(methods.len(), 4);
    });
}

struct Source {
    left: AtomicI32,
    closed: AtomicBool,
}

struct Broken;

#[test]
fn an_error_and_a_panic_are_thrown_in_java() {
    java(|env| {
        let class = extend::<InputStream, Source>(env, |class| {
            class.read(|source, this| {
                if source.closed.load(Ordering::Relaxed) {
                    return Err(Exception::new(
                        this.env(),
                        c"java/io/IOException",
                        "the source is closed",
                    ));
                }
                let left = source.left.load(Ordering::Relaxed);
                if left == 0 {
                    return Ok(-1);
                }
                source.left.store(left - 1, Ordering::Relaxed);
                Ok(left)
            });
        });
        // The class above is abstract. Only a class below it reaches the constructor.
        let stream = class.new(
            env,
            Source {
                left: AtomicI32::new(3),
                closed: AtomicBool::new(false),
            },
        );
        // `readAllBytes` is Java code of `InputStream`, which calls `read()` until the end.
        let bytes = stream.read_all_bytes().unwrap().expect("the bytes");
        assert_eq!(bytes.to_vec(), [3, 2, 1]);
        let source = class.state(stream).expect("the value of the stream");
        source.closed.store(true, Ordering::Relaxed);
        let error = stream.read().unwrap_err();
        assert_eq!(error.class_name(), "java.io.IOException");
        assert!(
            error.to_string().contains("the source is closed"),
            "{error}"
        );

        let class = extend::<InputStream, Broken>(env, |class| {
            class.read(|_, _| panic!("no bytes"));
        });
        let error = class.new(env, Broken).read().unwrap_err();
        assert_eq!(error.class_name(), "java.lang.RuntimeException");
        assert!(
            error.to_string().contains("Rust panic: no bytes"),
            "{error}"
        );
    });
}

struct Seeded {
    seen: AtomicI64,
}

#[test]
fn the_constructor_above_already_finds_the_rust_value() {
    java(|env| {
        let class = extend::<Random, Seeded>(env, |class| {
            class.set_seed(|seeded, this, seed| {
                seeded.seen.store(seed, Ordering::Relaxed);
                this.above().set_seed(seed);
            });
            // `next(int)` is protected. Every public method draws its bits from it.
            class.next(|_, _, bits| 0x1234_5678 >> (32 - bits));
        });
        // `Random(long)` calls `setSeed` for a class below, before the constructor returns.
        let random = class.new_long(
            env,
            Seeded {
                seen: AtomicI64::new(0),
            },
            42,
        );
        let seeded = class.state(random).expect("the value of the object");
        assert_eq!(seeded.seen.load(Ordering::Relaxed), 42);
        assert_eq!(random.next_int(), 0x1234_5678);
    });
}

struct Job(Arc<AtomicI32>);

#[test]
fn java_calls_a_method_on_its_own_thread() {
    java(|env| {
        let class = extend::<Thread, Job>(env, |class| {
            class.run(|job, this| {
                // The thread that runs is the object itself.
                let current = Thread::current_thread(this.env()).expect("a thread");
                let same = current.is_same(this.object());
                job.0.store(if same { 7 } else { -1 }, Ordering::SeqCst);
            });
        });
        let done = Arc::new(AtomicI32::new(0));
        let thread = class.new(env, Job(done.clone()));
        thread.start();
        thread.join().unwrap();
        assert_eq!(done.load(Ordering::SeqCst), 7);
    });
}

struct Local {
    value: Rc<Cell<i32>>,
}

#[test]
fn a_local_value_stays_on_its_thread() {
    if !java(|_| {}) {
        return;
    }
    // Run on a thread of its own, so that no outer scope keeps the local references.
    std::thread::spawn(|| {
        let value = Rc::new(Cell::new(3));
        let held = value.clone();
        let (class, shared) = attach(move |env| {
            // `Rc` is not for another thread, so the class is a local one.
            let class = extend_local::<AbstractList, Local>(env, |class| {
                class.size(|local, _| local.value.get());
                class.get(|_, _, _| None);
            });
            let list = class.new(env, Local { value: held });
            assert_eq!(list.size(), 3);
            assert!(class.state(list).is_some());
            (class, list.global())
        });
        value.set(5);
        attach(|env| assert_eq!(shared.get(env).size(), 5));

        let (refused, seen) = std::thread::spawn(move || {
            attach(|env| {
                let list = shared.get(env);
                let refused = catch(|| list.size()).unwrap_err();
                (refused.class_name(), class.state(list).is_some())
            })
            // The last handle goes here, on a thread that does not own the value.
        })
        .join()
        .unwrap();
        assert_eq!(refused, "java.lang.IllegalStateException");
        assert!(!seen, "the value is not seen from another thread");

        // Java collects the object on its finalizer thread. The value waits for its own thread.
        assert!(
            collected(|| Rc::strong_count(&value) == 1),
            "a local value is dropped by its own thread"
        );
    })
    .join()
    .unwrap();
}

struct Tracked(Arc<AtomicUsize>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn java_drops_the_rust_value_with_the_last_object() {
    if !java(|_| {}) {
        return;
    }
    // Run on a thread of its own, so that no outer scope keeps the local references.
    std::thread::spawn(|| {
        let drops = Arc::new(AtomicUsize::new(0));
        let counter = drops.clone();
        let copy = attach(move |env| {
            // A class below can leave every method as it is.
            let class = extend::<ArrayList, Tracked>(env, |_| {});
            let list = class.new(env, Tracked(counter));
            list.add(Integer::value_of_int(env, 1));
            // A copy that Java makes holds the same Rust value.
            let copy = list.clone().expect("the copy");
            assert!(!copy.is_same(list));
            let (first, second) = (class.state(list).unwrap(), class.state(copy).unwrap());
            assert!(std::ptr::eq(&*first, &*second));
            copy.global()
        });
        // The first object is gone. The copy still holds the value.
        for _ in 0..5 {
            attach(|env| {
                System::gc(env);
                System::run_finalization(env);
            });
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        attach(|env| assert_eq!(copy.get(env).to_string(), "[1]"));

        drop(copy);
        assert!(
            collected(|| drops.load(Ordering::SeqCst) == 1),
            "the value is dropped with the last object"
        );
        // Once, whatever Java collects after it.
        for _ in 0..5 {
            attach(|env| {
                System::gc(env);
                System::run_finalization(env);
            });
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    })
    .join()
    .unwrap();
}

struct Version {
    major: i32,
    runs: AtomicI32,
}

/// A class below `java.lang.Object` with three interfaces that `Object` does not have.
fn versions(env: Env<'_>) -> Subclass<Object, Version> {
    extend::<Object, Version>(env, |class| {
        class
            .implement::<Comparable>()
            .compare_to(|version, this, other| {
                // The class is written by now, so this gives it without writing it again.
                let other = other
                    .and_then(|other| versions(this.env()).state(other))
                    .expect("another version");
                version.major.cmp(&other.major) as i32
            });
        class.implement::<Runnable>().run(|version, _| {
            version.runs.fetch_add(1, Ordering::Relaxed);
        });
        // An interface without methods.
        class.implement::<RandomAccess>();
        class.to_java_string(|version, this| {
            Some(JavaString::from_rust(
                this.env(),
                &format!("v{}", version.major),
            ))
        });
    })
}

#[test]
fn a_class_in_rust_has_interfaces_of_its_own() {
    java(|env| {
        let class = versions(env);
        let version = |major| {
            class.new(
                env,
                Version {
                    major,
                    runs: AtomicI32::new(0),
                },
            )
        };
        let (one, two, three) = (version(1), version(2), version(3));
        assert!(two.is_instance_of::<Comparable>());
        assert!(two.is_instance_of::<RandomAccess>());
        assert!(!Object::new(env).is_instance_of::<Comparable>());

        // A sorted set of Java orders the objects with the method in Rust.
        let set = TreeSet::new(env);
        for each in [three, one, two] {
            assert!(set.add(each));
        }
        assert_eq!(set.to_string(), "[v1, v2, v3]");
        assert!(!set.add(version(2)), "the set has an equal version");
        assert!(set.first().expect("the first of the set").is_same(one));

        // Java calls the method of another interface, on its own thread too.
        let runnable = two.cast::<Runnable>().expect("a runnable");
        runnable.run();
        let thread = Thread::new_runnable(env, runnable);
        thread.start();
        thread.join().unwrap();
        let runs = |object| class.state(object).unwrap().runs.load(Ordering::Relaxed);
        assert_eq!((runs(one), runs(two)), (0, 2));
    });
}

struct Lazy;

struct Half;

struct Words;

/// A `java.util.ResourceBundle`, which has one public and one protected method without a body.
fn words(env: Env<'_>, complete: bool) -> Subclass<ResourceBundle, Words> {
    extend::<ResourceBundle, Words>(env, |class| {
        class.get_keys(|_, this| Collections::empty_enumeration(this.env()));
        if complete {
            class.handle_get_object(|_, this, key| {
                let key = key.expect("a key").to_rust();
                Some(JavaString::from_rust(this.env(), &key.to_uppercase()).upcast())
            });
        }
    })
}

#[test]
fn a_method_without_a_body_is_asked_for() {
    java(|env| {
        let refused = |define: &dyn Fn()| -> String {
            let payload = catch_unwind(AssertUnwindSafe(define)).expect_err("Java has no body");
            payload
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_default()
        };
        // A method of an interface that the class adds.
        let message = refused(&|| {
            extend::<Object, Lazy>(env, |class| {
                class.implement::<Runnable>();
            });
        });
        assert!(
            message.contains("needs a body for `public abstract void java.lang.Runnable.run()`"),
            "{message}"
        );
        // A method of an abstract class above.
        let message = refused(&|| {
            extend::<AbstractList, Half>(env, |class| {
                class.size(|_, _| 0);
            });
        });
        assert!(
            message.contains("java.util.AbstractList.get(int)`"),
            "{message}"
        );
        // A protected one.
        let message = refused(&|| {
            words(env, false);
        });
        assert!(
            message.contains(
                "`protected abstract java.lang.Object java.util.ResourceBundle.handleGetObject(java.lang.String)`"
            ),
            "{message}"
        );
        // The class was not kept, so a second definition with every body is taken.
        let bundle = words(env, true).new(env, Words);
        assert_eq!(
            bundle.get_string("ready").map(|text| text.to_rust()),
            Some("READY".to_owned())
        );
    });
}

struct Countdown {
    left: AtomicI32,
}

#[test]
fn a_class_above_answers_for_an_interface_it_does_not_have() {
    java(|env| {
        // `ThreadLocal` has `get()` and is no `Supplier`. The class in Rust is
        // one, and the body of `get` is the one of the class above.
        let class = extend::<ThreadLocal, Seed>(env, |class| {
            class.initial_value(|_, this| {
                Some(JavaString::from_rust(this.env(), "from Rust").upcast())
            });
            class.implement::<Supplier>();
        });
        let local = class.new(env, Seed);
        let supplier = local
            .cast::<Supplier>()
            .expect("the class has the interface");
        let text = supplier
            .get()
            .and_then(|value| value.cast::<JavaString>())
            .map(|text| text.to_rust());
        assert_eq!(text.as_deref(), Some("from Rust"));
    });
}

/// The start of a thread-local value.
struct Seed;

fn plain(env: Env<'_>) -> &ArrayList {
    ArrayList::new(env)
}

// What an application writes once: the names of its manifest that Rust answers.
components! {
    "kit.Squares" => |env| squares(env).new(env, Squares { count: 3 }),
    "kit.Plain" => plain,
    #[cfg(any())]
    "kit.Never" => plain,
}

#[test]
fn rust_makes_the_object_that_java_asks_for_by_name() {
    java(|env| {
        // As `dev.rnkit.Components.create(String)` calls it on Android.
        let ask = |name: &str| {
            let name = JavaString::from_rust(env, name);
            // SAFETY: The arguments are the ones that Java passes: the environment of
            // this thread, the class, which is not used, and a string. The function
            // returns null or a live reference of this scope.
            unsafe {
                let made =
                    Java_dev_rnkit_Components_create(env.as_raw(), ptr::null_mut(), name.as_raw());
                Any::from_raw(made)
            }
        };
        let squares = ask("kit.Squares")
            .and_then(|made| made.cast::<AbstractList>())
            .expect("a list of the class that Rust wrote");
        assert_eq!(squares.size(), 3);
        assert_eq!(squares.to_string(), "[0, 1, 4]");
        assert!(ask("kit.Plain").is_some_and(|made| made.cast::<ArrayList>().is_some()));
        // A name that Rust does not answer stays a class of the application.
        assert!(ask("kit.Other").is_none());
        assert!(ask("kit.Never").is_none());
    });
}

#[test]
fn a_method_of_an_interface_answers_under_every_result_type() {
    java(|env| {
        // `PrimitiveIterator.OfInt` has a default body for `next()`, with the result
        // `Integer`. `Iterator` declares the method with the result `Object`.
        let class = extend::<Object, Countdown>(env, |class| {
            let ints = class.implement::<PrimitiveIterator_OfInt>();
            ints.has_next(|countdown, _| countdown.left.load(Ordering::Relaxed) > 0);
            ints.next_int(|countdown, _| countdown.left.fetch_sub(1, Ordering::Relaxed));
        });
        let countdown = |left| {
            class.new(
                env,
                Countdown {
                    left: AtomicI32::new(left),
                },
            )
        };
        let ints = countdown(3)
            .cast::<PrimitiveIterator_OfInt>()
            .expect("an iterator of int");
        assert!(ints.has_next());
        assert_eq!(ints.next_int(), 3);
        // The default body of the interface calls the method in Rust.
        assert_eq!(ints.next().map(|next| next.int_value()), Some(2));
        let plain = ints.upcast::<Iterator>();
        assert_eq!(
            plain.next().map(|next| next.to_string()),
            Some("1".to_owned())
        );
        assert!(!plain.has_next());

        struct Doubled(AtomicI32);
        // A body for `next()` itself is one method in Rust and two in Java.
        let class = extend::<Object, Doubled>(env, |class| {
            let ints = class.implement::<PrimitiveIterator_OfInt>();
            ints.has_next(|doubled, _| doubled.0.load(Ordering::Relaxed) > 0);
            ints.next_int(|doubled, _| doubled.0.fetch_sub(1, Ordering::Relaxed));
            ints.next(|doubled, this| {
                let next = doubled.0.fetch_sub(1, Ordering::Relaxed) * 2;
                Integer::value_of_int(this.env(), next)
            });
        });
        let doubled = class.new(env, Doubled(AtomicI32::new(2)));
        let ints = doubled.cast::<PrimitiveIterator_OfInt>().unwrap();
        assert_eq!(ints.next().map(|next| next.int_value()), Some(4));
        let plain = ints.upcast::<Iterator>();
        assert_eq!(
            plain.next().map(|next| next.to_string()),
            Some("2".to_owned())
        );
        // `hasNext` and `nextInt` with a native method each, and `next` with
        // one for each result type and a native method.
        let methods = doubled
            .get_class()
            .expect("the class of the iterator")
            .get_declared_methods()
            .unwrap()
            .expect("the methods of the class");
        assert_eq!(methods.len(), 7);
    });
}
