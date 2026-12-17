//! Runs generated `java.*` bindings against a Java VM on the build machine.
//! Android classes need a device. Without a JDK the tests report that and pass.
use rnkit_android_sdk::{
    Any, Env, Global, Null, ObjectArray, PrimitiveArray, Reference, attach, catch,
    java::{
        lang::{Class, Integer, Math, Object, String as JavaString, StringBuilder, System},
        util::{ArrayList, Arrays, Collection, HashMap, List},
    },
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

#[test]
fn application_loader_survives_a_missing_class_and_repeated_registration() {
    java(|env| {
        let loader =
            rnkit_android_sdk::java::lang::ClassLoader::get_system_class_loader(env).unwrap();
        rnkit_jni::set_class_loader(loader.as_any());
        rnkit_jni::set_class_loader(loader.as_any());
        static MISSING: rnkit_jni::ClassSlot =
            rnkit_jni::ClassSlot::new(c"dev/rnkit/NotARealClass");
        assert!(MISSING.find(env).is_none());
        assert_eq!(JavaString::from_rust(env, "ready").length(), 5);
    });
}

#[test]
fn text_survives_both_directions() {
    java(|env| {
        for text in ["", "counter", "애랑 다이어리", "🎉 한글 mixed 𝄞"] {
            let string = JavaString::from_rust(env, text);
            assert_eq!(string.length() as usize, text.encode_utf16().count());
            assert_eq!(string.to_rust(), text);
            assert_eq!(string.is_empty(), text.is_empty());
        }
        let upper = JavaString::from_rust(env, "rust").to_upper_case().unwrap();
        assert_eq!(upper.to_rust(), "RUST");
        assert_eq!(JavaString::value_of_int(env, -42).unwrap().to_rust(), "-42");
        // A long text takes the heap path of the conversion.
        let long = "가".repeat(1000);
        assert_eq!(JavaString::from_rust(env, &long).to_rust(), long);
    });
}

#[test]
fn objects_methods_and_overloads() {
    java(|env| {
        let list = ArrayList::new(env);
        assert!(list.is_empty());
        assert!(list.add("first"));
        assert!(list.add(JavaString::from_rust(env, "second")));
        list.add_int_object(0, "zeroth");
        assert_eq!(list.size(), 3);
        let texts: Vec<String> = (0..3)
            .map(|index| {
                list.get(index)
                    .unwrap()
                    .cast::<JavaString>()
                    .unwrap()
                    .to_rust()
            })
            .collect();
        assert_eq!(texts, ["zeroth", "first", "second"]);
        // `remove(int)` and `remove(Object)` are separate Rust functions.
        assert_eq!(list.remove_int(0).unwrap().to_string(), "zeroth");
        assert!(list.remove("second"));
        assert!(!list.remove("missing"));
        assert_eq!(list.size(), 1);

        let builder = StringBuilder::new(env);
        builder
            .append_string("n=")
            .unwrap()
            .append_int(7)
            .unwrap()
            .append_boolean(true)
            .unwrap();
        assert_eq!(builder.to_string(), "n=7true");
        assert_eq!(builder.to_java_string().unwrap().length(), 7);
        assert_eq!(format!("{builder} {builder:?}"), "n=7true n=7true");
        assert_eq!(Math::max_int_int(env, 3, 9), 9);
        assert_eq!(Math::max_double_double(env, 3.5, -1.0), 3.5);
    });
}

#[test]
fn constants_statics_and_fields() {
    java(|env| {
        assert_eq!(Integer::MAX_VALUE, i32::MAX);
        assert_eq!(Integer::MIN_VALUE, i32::MIN);
        assert_eq!(Integer::parse_int_string(env, "1234").unwrap(), 1234);
        assert_eq!(Integer::value_of_int(env, 77).unwrap().int_value(), 77);
        // A static field that is not a compile-time constant is read through JNI.
        let out = System::out(env).expect("System.out");
        assert_eq!(out.class_name(), "java.io.PrintStream");
    });
}

#[test]
fn null_and_supertypes() {
    java(|env| {
        let map = HashMap::new(env);
        assert!(map.get("absent").is_none());
        assert!(map.put("key", "value").is_none());
        assert_eq!(map.put("key", Null).unwrap().to_string(), "value");
        assert!(map.get("key").is_none());
        assert!(map.contains_key("key"));

        // A class is accepted where Java takes one of its interfaces.
        let source = ArrayList::new(env);
        source.add("a");
        source.add("b");
        let copy = ArrayList::new_collection(env, source);
        assert_eq!(copy.size(), 2);
        let as_list: &List = copy.upcast();
        assert_eq!(as_list.get(1).unwrap().to_string(), "b");
        let as_collection: &Collection = copy.upcast();
        assert_eq!(as_collection.size(), 2);
        let object: &Object = copy.upcast();
        assert!(object.equals(source));
        assert!(object.cast::<HashMap>().is_none());
        assert!(object.cast::<ArrayList>().is_some());
    });
}

#[test]
fn exceptions_are_values_or_unwind() {
    java(|env| {
        // Declared in `throws`: a result.
        let missing = Class::for_name_string(env, "dev.rnkit.DoesNotExist").unwrap_err();
        assert_eq!(missing.class_name(), "java.lang.ClassNotFoundException");
        // The VM chooses the spelling of the class name in the message.
        assert!(
            missing
                .to_string()
                .starts_with("java.lang.ClassNotFoundException: ")
        );
        assert!(missing.to_string().ends_with("DoesNotExist"));
        let class = Class::for_name_string(env, "java.util.ArrayList")
            .unwrap()
            .unwrap();
        assert_eq!(class.get_name().unwrap().to_rust(), "java.util.ArrayList");
        let bad = Integer::parse_int_string(env, "12x").unwrap_err();
        assert!(bad.is::<rnkit_android_sdk::java::lang::NumberFormatException>());

        // Not declared: it unwinds and `catch` returns it. The VM stays usable.
        let list = ArrayList::new(env);
        let thrown = catch(|| list.get(3)).unwrap_err();
        assert_eq!(thrown.class_name(), "java.lang.IndexOutOfBoundsException");
        assert!(list.add("still works"));
        assert_eq!(
            catch(|| list.get(0).unwrap().to_string()).unwrap(),
            "still works"
        );
    });
}

#[test]
fn arrays_copy_in_and_back() {
    java(|env| {
        // Java sorts a copy of the slice, and the result is written back.
        let mut numbers = [5, -3, 9, 0];
        Arrays::sort_int_array(env, &mut numbers[..]);
        assert_eq!(numbers, [-3, 0, 5, 9]);
        // A shared slice is copied in only.
        assert_eq!(Arrays::binary_search_int_array_int(env, &numbers[..], 5), 2);

        let array = PrimitiveArray::<i64>::from_slice(env, &[1, 2, 3]);
        assert_eq!(array.len(), 3);
        array.write(1, &[20]);
        assert_eq!(array.to_vec(), [1, 20, 3]);
        assert_eq!(
            Arrays::to_string_long_array(env, array).unwrap().to_rust(),
            "[1, 20, 3]"
        );
        let flags = PrimitiveArray::<bool>::from_slice(env, &[true, false, true]);
        assert_eq!(flags.to_vec(), [true, false, true]);

        let words = ObjectArray::<JavaString>::new(env, 2);
        words.set(0, "x");
        words.set(1, JavaString::from_rust(env, "y"));
        assert_eq!(words.get(1).unwrap().to_rust(), "y");
        let list = Arrays::as_list(env, words).unwrap();
        assert_eq!(list.size(), 2);
        assert!(catch(|| words.get(2)).is_err());
        assert!(words.cast::<ObjectArray<JavaString>>().is_some());
        assert!(words.cast::<PrimitiveArray<i32>>().is_none());
    });
}

#[test]
fn a_global_reference_crosses_threads_and_frames() {
    let mut kept: Option<Global<ArrayList>> = None;
    let ran = java(|env| {
        let list = ArrayList::new(env);
        list.add("from the first thread");
        kept = Some(list.global());
    });
    let Some(global) = kept.filter(|_| ran) else {
        return;
    };
    let clone = global.clone();
    let size = std::thread::spawn(move || {
        attach(|env| {
            let list = clone.get(env);
            list.add("from the second thread");
            list.size()
        })
    })
    .join()
    .unwrap();
    assert_eq!(size, 2);
    attach(|env| {
        assert_eq!(
            global.get(env).get(1).unwrap().to_string(),
            "from the second thread"
        );
        // A nested frame releases what it creates and returns plain data.
        let total = env.frame_with(global.get(env), |_, list| {
            (0..2000)
                .map(|_| list.get(0).unwrap().to_string().len())
                .sum::<usize>()
        });
        assert_eq!(total, 2000 * "from the first thread".len());
        let _: &Any = global.get(env).as_any();
    });
}
