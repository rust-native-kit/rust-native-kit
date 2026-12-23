# Android bindings

The Android SDK, AndroidX and Material, callable from Rust.

`platforms/android/rnkit-android-sdk` is generated from `android.jar` by `tools/rnkit-codegen`. The combined API 37.0 and API 36 baseline binds 99,485 of 99,559 declarations. The 74 others are protected members of final classes, which no class reaches. [`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) lists every declaration with its Rust name or the reason it has none, and fixes those names for later SDK versions. It marks the 2,319 declarations that only a class below reaches: protected members and the constructors of abstract classes.

Use the `since` column with `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())`. It checks `SDK_INT` before entering the closure and returns `UnsupportedApi { required, actual }` on older devices. Keep class lookup and construction inside the closure. Permission checks, optional features and SDK extensions remain separate. Direct SDK calls still assume the member exists.

With the `android-os` feature, `api_version(env)` reads the major and minor SDK versions once. Below 36 it returns the major version and zero. Use `with_api_range(env, (36, 1).., || ...)` for APIs added in 36.1. Where the SDK records a removal, the table's `removed` column gives an exclusive upper bound. For example, the older FingerprintManager bindings are retained for `(23, 0)..(37, 0)`. The table records declarations from both JARs. A device may only support a subset.

Local interface listeners installed in Android control factories or configuration closures belong to that view. Removing the control or disconnecting the Activity revokes them. A detached listener returns the Java default for its return type. Shared proxies, work outside those closures and the logical screen have their own lifetimes. `Subclass::state` now returns a guard that dereferences to the value. For identity checks borrow `&*guard`. JNI argument implementations must uphold the unsafe `Arg` contract. Temporary locals cannot escape their JNI frame.


- Each Java package with functions is a Cargo feature, 297 of them, which keeps the crate under the 300 features that crates.io takes. Types always compile. Members compile with their feature. The three packages that have only constants, `android.telephony.ims.stub`, `dalvik.annotation.optimization` and `javax.xml`, have no feature, and their constants always compile.
- A reference is the JNI handle: `&TextView` has no wrapper and no reference count. Use `global()` to keep one beyond the current native call.
- `@NonNull` returns are `&T` and the others `Option<&T>`. Declared exceptions are a `Result`. Others unwind to the boundary and are thrown again in Java. `catch` stops one earlier.
- Each of the 1,099 interfaces has an `_Impl` trait with `implement` and `implement_local`. The 477 with one abstract method also take a closure through `from_fn` and `from_fn_local`. A small embedded class and `java.lang.reflect.Proxy` carry the calls, so an app writes no Java.
- With the feature `extend`, Rust extends each of the 2,114 classes that are not final and have a constructor. The binding writes the class when the app asks for it, as a dex file on Android and as a class file on a desktop VM, and Java loads it from memory. An app writes no Java for this either.

```rust
struct Gauge {
    level: Cell<f32>,
}

// A class below `android.view.View`. Each object of it holds a `Gauge`.
let class = extend_local::<View, Gauge>(env, |class| {
    class.on_measure(|_, this, _, _| this.protected().set_measured_dimension(120, 80));
    class.on_draw(|gauge, this, canvas| {
        this.above().on_draw(canvas); // super.onDraw(canvas)
        canvas.draw_color_int(if gauge.level.get() > 0.5 { RED } else { COBALT });
    });
});
let view = class.new_context(env, Gauge { level: Cell::new(0.2) }, activity);
```

- `class` has one function for every method that a class below can override, 20,521 in all, each written for the class that declares the method first. The body gets the Rust value, the object and the arguments. `this.above()` is `super` in Java, and `this.protected()` has the protected members. The constructors of the class above keep their names and take the Rust value as one more argument.
- A body captures nothing, because Java calls a plain function. What it needs is in the Rust value. A body that captures does not build.
- Java drops the Rust value after it has collected the object. `extend` takes a value that every thread may use. `extend_local` keeps the value on the thread that made the object.
- A method that a class below has made final cannot get a body: that is a type error, not an error on the device.
- The class can have interfaces that the class above does not have. `class.implement::<Checkable>()` gives the functions for the methods of `android.widget.Checkable`. A list then checks a row that Rust wrote, and an adapter that Rust wrote is `Filterable`.
- A method without a body is refused when the class is defined, with the name of the method: an abstract method of a class above, or a method of an added interface that has no default body. The generator lists those methods from the public API, and the device says whether a class above already answers one.

```rust
// A row that a `ListView` checks. `TextView` is not `Checkable`.
let class = extend_local::<TextView, Row>(env, |class| {
    let checkable = class.implement::<Checkable>();
    checkable.is_checked(|row, _| row.checked.get());
    checkable.set_checked(|row, this, checked| {
        row.checked.set(checked);
        this.refresh_drawable_state();
    });
    checkable.toggle(|row, this| {
        row.checked.set(!row.checked.get());
        this.refresh_drawable_state();
    });
});
```

Android makes the components of the manifest itself, from a name: an Activity, a service, a receiver, a provider. A class that Rust writes while the app runs has no name that Android could load, so Android is told to ask. The manifest names the one Java class of this repository as the factory of the components, and that class loads the Rust library and asks it first.

```xml
<application android:appComponentFactory="dev.rnkit.Components">
    <meta-data android:name="dev.rnkit.library" android:value="app" />
    <activity android:name="app.Main" android:exported="true"> ... </activity>
</application>
```

```rust
use rust_native::android::{activity, sdk::components};

components! {
    // No class `app.Main` exists. The Activity is a class that Rust writes.
    "app.Main" => |env| activity(env, app::home),
    // Any class of the platform: `extend::<Service, Sync>(..)` and its constructor.
    "app.Sync" => sync_service,
}
```

- `rust_native::android::activity` is the Activity of a kit screen. It keeps the state of the screen when Android replaces the Activity, as after a rotation.
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) is the same for every app. Add its folder to the Java sources of the host. A name that Rust does not list stays a class of the app, so Kotlin and Rust components can sit in one manifest.
- Android has the factory from API level 28. On API levels 26 and 27 the names that only Rust answers do not start.
- A view that a layout file names, and the `Application` object, are still made from classes of the app.

```sh
cargo run -p rnkit-codegen --release -- android summary "$ANDROID_HOME/platforms/android-37.0"
cargo run -p rnkit-codegen --release -- android generate "$ANDROID_HOME/platforms/android-37.0" platforms/android/rnkit-android-sdk --baseline "$ANDROID_HOME/platforms/android-36"
cargo test -p rnkit-android-sdk --features extend,java-io,java-lang,java-util,java-util-concurrent,java-util-function
gradle -p examples/counter/hosts/android assembleDebug
cargo test -p rnkit-codegen --release --test android_sdk -- --ignored
```

The third command runs the `java.*` bindings on a Java VM of the build machine with `-Xcheck:jni`, the classes that Rust extends and the `components!` macro among them. Without a JDK the tests report that and pass. The last command generates the crate again and compares it with the one in the repository. Generating twice gives the same bytes, and the names are the same without the table of an earlier run.

## AndroidX and Material

The optional [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) crate uses the same JNI handles as the platform. Enable the Cargo feature for the package you call, such as `androidx-core-graphics` or `com-google-android-material-color`. The matching AAR must be present in the Android host. The debug counter uses `androidx.core:core:1.18.0` and `com.google.android.material:material:1.13.0` to compare generated Rust and Kotlin calls. Its debug manifest selects the RNKit component factory. Both APKs include AndroidX RecyclerView 1.3.2 for the history example. The optional Material binding checks run only in the debug APK.

The generator reads each nested `classes.jar`, checks the embedded artifact version, drops synthetic and restricted owners, visits enclosing classes, and records `@RequiresApi` levels. The pinned visibility rules also exclude hidden Java declarations and internal Kotlin entry points found in these two releases. Review those rules against the new source archives before upgrading either dependency. [LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) lists Java declarations marked `@hide` without running the library.

The [library table](../../platforms/android/rnkit-android-libraries/api.tsv) contains 615 types (341 Core and 274 Material), 7,129 callable or subclass-only members, 107 interface implementations and 198 classes with Rust subclasses. The 83 package features can be enabled independently. Use `androidx-core` or `material` for a whole group, and `extend` with the owning package to override a method. A standalone JNI host needs to call `activity.register_class_loader()` before the first callback. The Kit activity installs its loader for you.

- A concrete class with a partially known base exposes overrides declared by that class only. The 55 rows marked `declared` use this rule. Abstract bases with incomplete contracts and signatures involving hidden classes stay unavailable. See the reason on each unresolved row. A final class or a class with no callable constructor cannot be subclassed through this API.
- The [resolved dependency hierarchy](../../tools/rnkit-codegen/src/android/libraries/references.tsv) supplies 62 reference types. It preserves conversions such as MaterialButton to Button to View. It adds no third-party method bindings.
- The debug Android host compares the [ABI inventory](../../platforms/android/rnkit-android-libraries/abi.tsv) with the classes installed in the APK. On the API 36 phone and 36.1 tablet emulators the test resolved all 7,129 member descriptors and checked 829 assignability relationships. Separate execution tests cover text direction, colors, a Material button with a Rust override, an erased slider callback with a checked downcast, and an AndroidX pool with a call to its superclass. The inventory is absent from the release APK.
- Regenerate the reference snapshot from the actual Gradle runtime classpath when updating host dependencies. Review the diff before replacing the checked-in file. The classpath file contains local paths and lives under `target`.

```sh
mkdir -p target
gradle -q --console=plain -p examples/counter/hosts/android -I "$PWD/tools/rnkit-codegen/scripts/references.gradle" printAarFiles >target/rnkit-classes.txt
grep '^LIB' target/rnkit-classes.txt | cut -f2- >target/rnkit-deps.tsv
cargo run --locked -p rnkit-codegen --release -- android references target/rnkit-deps.tsv target/rnkit-refs.tsv
diff -u tools/rnkit-codegen/src/android/libraries/references.tsv target/rnkit-refs.tsv
```

```sh
cache="${GRADLE_USER_HOME:-$HOME/.gradle}/caches/modules-2/files-2.1"
cargo run -p rnkit-codegen --release -- android libraries "$ANDROID_HOME/platforms/android-37.0" "$cache"/androidx.core/core/1.18.0/*/*.aar "$cache"/com.google.android.material/material/1.13.0/*/*.aar platforms/android/rnkit-android-libraries
cargo check --locked -p rnkit-android-libraries --features all --target aarch64-linux-android
```

## A screen in another app

`rust_native::android::open(root, 0, view)` puts a kit screen into a `FrameLayout` of an app that is not made with the kit, such as one of Expo or Kotlin. It returns a key. Pass the back button to `system_back(env, key)`, which tells whether the screen had something to go back from, and call `close(env, key)` when the view goes.

Copy the Kotlin files that the kit adds to its own apps too. Picking a file and asking for a permission need an answer from the Activity, which belongs to the other app here. The kit then adds `dev.rnkit.RnkitResults`, a fragment without a view, and hears the answer there. The Activity needs no code for it.

A package reads something of the system with `rust_native::android::with_context(|context| ...)`. It answers `None` before the first screen opens and on any thread but the one of the UI.

## Native dependencies and storage

`rnkit check` and `rnkit build` configure the selected NDK's target-specific
C compiler, C++ compiler, archiver and ranlib for each Android ABI.
The same settings apply to a native build during `rnkit dev`. Explicit
tool overrides are preserved. A plain `cargo check` run outside the CLI
uses the environment you supply. See the [Android NDK guide for other build systems](https://developer.android.com/ndk/guides/other_build_systems).

The Android host supplies the application context and packages the
`RnkitSecrets.kt` extension automatically. Use [device storage](../guide/device.md#native-storage)
from the shared Rust source.

For existing installations with an older database key, opt in only if
the old app used Android Keystore AES-GCM with a 128-bit tag and Base64
ciphertext and IV stored separately in SharedPreferences.

```rust
use rust_native::device::{AndroidWrappedKey, SecretStore};
let store = SecretStore::new("org.example.notes")
    .with_legacy_android_key(AndroidWrappedKey {
        preferences: "old_prefs",
        ciphertext: "encrypted_key",
        iv: "initialization_vector",
        alias: "org.example.notes.old",
    });
```

`store.database_key(slot, true)` imports the value only when the existing
database lacks a key in the new store. A missing or unreadable old key
returns an error. The original preference stays intact. New databases,
ordinary `get` and `set` calls and other operating systems ignore this option.
