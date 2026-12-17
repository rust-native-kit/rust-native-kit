//! What the generator writes for a few small standards and crates.
use super::super::{Used, idl, reach};
use super::*;

/// A crate whose only file is `lib.rs`.
fn crate_of(name: &str, source: &str) -> Bindings {
    let load = |file: &str| (file == "lib.rs").then(|| source.to_owned());
    Bindings::scan(name, "0.3.107", &load).unwrap()
}

/// What is made from one standard next to `web-sys` and `js-sys`.
fn made(standard: &str, web: &str, language: &str) -> Sdk {
    let files = [("spec".to_owned(), standard.to_owned())];
    let standard = idl::read(&files).unwrap();
    let crates = [crate_of("web-sys", web), crate_of("js-sys", language)];
    let mut used: Vec<Used> = crates.iter().map(|_| Used::default()).collect();
    let reach = reach(&standard, &crates, &mut used);
    plan(&standard, &crates, &reach.reached).unwrap()
}

/// A file of what was made.
fn file<'a>(sdk: &'a Sdk, path: &str) -> &'a str {
    sdk.files
        .get(path)
        .unwrap_or_else(|| panic!("no {path}"))
        .as_str()
}

/// One text is the other, line for line.
#[track_caller]
fn same(written: &str, expected: &str) {
    for (at, (written, expected)) in written.lines().zip(expected.lines()).enumerate() {
        assert_eq!(written, expected, "line {}", at + 1);
    }
    assert_eq!(written.lines().count(), expected.lines().count());
}

/// The features of the manifest, from the line that starts them.
fn features(sdk: &Sdk) -> &str {
    let manifest = file(sdk, "Cargo.toml");
    &manifest[manifest.find("[features]").expect("features")..]
}

/// The functions that a module asks of JavaScript, as it declares them.
fn functions(module: &str) -> Vec<&str> {
    module
        .lines()
        .map(str::trim)
        .filter(|line| line.ends_with(';'))
        .filter(|line| line.starts_with("fn ") || line.starts_with("pub fn "))
        .collect()
}

/// What the generated crate has for a declaration, as a table says it.
fn said(sdk: &Sdk, ty: &str, kind: Kind, name: &str) -> String {
    let key = (ty.to_owned(), kind, name.to_owned());
    match (sdk.made.get(&key), sdk.left.get(&key)) {
        (Some(made), _) => {
            let mut said = made.rust.clone();
            for feature in &made.features {
                said.push_str(&format!(" +{feature}"));
            }
            if let Some(cfg) = &made.cfg {
                said.push_str(&format!(" +{cfg}"));
            }
            said
        }
        (None, Some(reason)) => format!("- {reason}"),
        (None, None) => String::new(),
    }
}

const OBJECT: &str = r#"
    #[wasm_bindgen]
    extern "C" {
        pub type Object;
        #[wasm_bindgen(method, js_name = toString)]
        pub fn to_string(this: &Object) -> JsString;
        #[wasm_bindgen(static_method_of = Object)]
        pub fn keys(object: &Object) -> Array;
        pub type Function;
        pub type Promise;
        pub type Array;
    }
"#;

const METER: &str = r#"
    interface Meter : EventTarget {
      constructor(DOMString name, optional MeterOptions options = {});
      const unsigned short IDLE = 0;
      const unsigned long long BIG = 0xFFFF;
      const long long FAR = -9007199254740991;
      const double GAIN = -1.5e3;
      const double WHOLE = 2;
      const unrestricted double TOP = Infinity;
      const unrestricted float NONE = NaN;
      const boolean ON = true;
      readonly attribute double level;
      attribute DOMString? label;
      attribute EventHandler onchange;
      static readonly attribute boolean supported;
      Promise<undefined> start(optional long delay, optional boolean loud);
      undefined mark((DOMString or Meter) what, sequence<double> values, any... rest);
      static Meter? find(DOMString name);
      getter Reading? item(unsigned long index);
      getter Reading (DOMString name);
      stringifier;
      iterable<Reading>;
    };
    [LegacyNoInterfaceObject] interface Reading {};
    dictionary MeterOptions { boolean deep = false; };
    callback EventHandlerNonNull = any (Event event);
    typedef EventHandlerNonNull? EventHandler;
    interface Event {};
    interface EventTarget {};
"#;

const METER_WEB: &str = r#"
    #[wasm_bindgen]
    extern "C" {
        #[cfg(feature = "EventTarget")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "EventTarget")]
        pub type EventTarget;
        #[cfg(feature = "Event")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Event")]
        pub type Event;
    }
"#;

const DICTIONARIES: &str = r#"
    dictionary EventInit { boolean bubbles = false; required DOMString kind; };
    dictionary ReadingInit : EventInit {
      required double value;
      required Reading by;
      sequence<double> more;
    };
    dictionary DeepInit : ReadingInit { required long made; };
    dictionary Plain { long detail; Mode mode; };
    interface Reading {};
    enum Mode { "", "read-only", "2d", "self", "a-b", "a_b" };
"#;

const DICTIONARIES_WEB: &str = r#"
    #[cfg(feature = "EventInit")]
    mod gen_event_init {
        #[wasm_bindgen]
        extern "C" {
            pub type EventInit;
            #[wasm_bindgen(method, getter = "bubbles")]
            pub fn get_bubbles(this: &EventInit) -> Option<bool>;
            #[wasm_bindgen(method, setter = "bubbles")]
            pub fn set_bubbles(this: &EventInit, val: bool);
            #[wasm_bindgen(method, getter = "kind")]
            pub fn get_kind(this: &EventInit) -> String;
            #[wasm_bindgen(method, setter = "kind")]
            pub fn set_kind(this: &EventInit, val: &str);
        }
    }
"#;

const ELEMENT: &str = r#"
    interface Node {};
    interface Element : Node {
      constructor(optional DOMString name);
      const unsigned short ELEMENT_NODE = 1;
      attribute DOMString? ariaLabel;
      readonly attribute DOMString id;
      readonly attribute DOMString margin-top;
      readonly attribute DOMString marginTop;
      undefined scroll(optional long x, optional long y);
      undefined focus(optional boolean now);
      undefined remove();
      undefined clone();
      undefined observe(Sensor sensor, Mode mode);
      static Element from(any value);
      static Element id();
      static Element keys();
    };
    interface Sensor {};
    enum Mode { "on", "off" };
    dictionary EventInit { boolean bubbles = false; DOMString label; };
    dictionary DragInit : EventInit { long detail = 0; };
    dictionary MadeInit : DragInit {};
"#;

const ELEMENT_WEB: &str = r#"
    #[wasm_bindgen]
    extern "C" {
        #[cfg(feature = "Node")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Node")]
        pub type Node;
        #[cfg(feature = "Node")]
        #[wasm_bindgen(method, js_class = "Node", js_name = "removeChild")]
        pub fn remove(this: &Node);
        #[cfg(feature = "Element")]
        #[wasm_bindgen(extends = "Node", extends = "::js_sys::Object", js_name = "Element")]
        pub type Element;
        #[cfg(feature = "Element")]
        #[wasm_bindgen(catch, constructor, js_class = "Element")]
        pub fn new(name: &str) -> Result<Element, JsValue>;
        #[cfg(feature = "Element")]
        #[wasm_bindgen(method, getter, js_class = "Element")]
        pub fn id(this: &Element) -> ::alloc::string::String;
        #[cfg(feature = "Element")]
        #[wasm_bindgen(method, js_class = "Element", js_name = "scroll")]
        pub fn scroll_with_x_and_y(this: &Element, x: i32, y: i32);
        #[cfg(feature = "Element")]
        #[wasm_bindgen(method, js_class = "Element")]
        pub fn focus(this: &Element);
        #[cfg(web_sys_unstable_apis)]
        #[cfg(feature = "Sensor")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Sensor")]
        pub type Sensor;
    }
    #[cfg(feature = "Mode")]
    #[wasm_bindgen]
    pub enum Mode { On = "on", Off = "off" }
    #[cfg(feature = "EventInit")]
    mod gen_event_init {
        #[wasm_bindgen]
        extern "C" {
            pub type EventInit;
            #[wasm_bindgen(method, getter = "bubbles")]
            pub fn get_bubbles(this: &EventInit) -> Option<bool>;
            #[wasm_bindgen(method, setter = "bubbles")]
            pub fn set_bubbles(this: &EventInit, val: bool);
        }
    }
    #[cfg(feature = "DragInit")]
    mod gen_drag_init {
        #[wasm_bindgen]
        extern "C" {
            pub type DragInit;
            #[wasm_bindgen(method, getter = "bubbles")]
            pub fn get_bubbles(this: &DragInit) -> Option<bool>;
            #[wasm_bindgen(method, setter = "bubbles")]
            pub fn set_bubbles(this: &DragInit, val: bool);
            #[wasm_bindgen(method, getter = "detail")]
            pub fn get_detail(this: &DragInit) -> Option<i32>;
            #[wasm_bindgen(method, setter = "detail")]
            pub fn set_detail(this: &DragInit, val: i32);
        }
    }
"#;

const NAMESPACES: &str = r#"
    namespace CSS {
      DOMString escape(DOMString ident);
      readonly attribute Registry highlights;
      undefined paint(any... what);
      double px(double value);
    };
    namespace Gauge {
      const unsigned long MAX = 4;
      undefined reset();
      readonly attribute boolean on;
    };
    namespace Limits { const unsigned long MOST = 0x10; };
    interface Registry {};
"#;

const NAMESPACES_WEB: &str = r#"
    #[cfg(feature = "css")]
    mod gen_css {
        pub mod css {
            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_namespace = "CSS")]
                pub fn escape(ident: &str) -> ::alloc::string::String;
            }
        }
    }
"#;

const GIVEN_BY_A_PAGE: &str = r#"
    callback interface Watcher { const unsigned short ALL = 1; undefined changed(); };
    interface Thing {
      undefined watch(Watcher? watcher);
      readonly attribute Watcher watcher;
      maplike<DOMString, Thing>;
    };
    interface Bag { setlike<long>; };
    interface Stream { async iterable<any>(optional DOMString from); };
"#;

const SCOPED: &str = r#"
    [LegacyNamespace=WebAssembly] interface Global {
      constructor(GlobalDescriptor descriptor, optional any v);
      attribute any value;
    };
    dictionary GlobalDescriptor { required DOMString value; boolean mutable = false; };
    namespace WebAssembly { boolean validate(any bytes); Promise<any> compile(any bytes); };
"#;

const SCOPED_LANGUAGE: &str = r#"
    #[wasm_bindgen]
    extern "C" {
        pub type Object;
        pub type Promise;
    }
    pub mod WebAssembly {
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_namespace = WebAssembly)]
            pub fn validate(buffer: &JsValue) -> Result<bool, JsValue>;
            #[wasm_bindgen(extends = Object, js_namespace = WebAssembly, typescript_type = "WebAssembly.Global")]
            pub type Global;
            #[wasm_bindgen(constructor, js_namespace = WebAssembly, catch)]
            pub fn new(global_descriptor: &Object, value: &JsValue) -> Result<Global, JsValue>;
            #[wasm_bindgen(method, getter, js_namespace = WebAssembly)]
            pub fn value(this: &Global) -> JsValue;
        }
    }
"#;

const CALLS: &str = r#"
    interface Socket {
      undefined send();
      undefined send(DOMString data);
      undefined send(Blob data);
      undefined send(DOMString data, optional long flags);
      undefined open(DOMString url);
      undefined open(DOMString url, DOMString name, optional boolean now = false);
      undefined log(any... data);
      undefined put(sequence<Blob> blobs, record<DOMString, long> sizes, (Blob or Socket)? one);
      undefined take(long long far, [EnforceRange] octet small, float f, Mode mode, Blob? blob);
      undefined type(DOMString self, object this, symbol async);
      WindowProxy? window();
      FrozenArray<Blob> blobs();
      (Blob or DOMString) either();
      any anything();
      object thing();
      Mode? mode();
    };
    interface Blob {};
    enum Mode { "on" };
    interface Window {};
"#;

const CALLS_WEB: &str = r#"
    #[wasm_bindgen]
    extern "C" {
        #[cfg(feature = "Blob")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Blob")]
        pub type Blob;
        #[cfg(feature = "Window")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Window")]
        pub type Window;
        #[cfg(feature = "Socket")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Socket")]
        pub type Socket;
        #[cfg(feature = "Socket")]
        #[wasm_bindgen(method, js_class = "Socket", js_name = "log", variadic)]
        pub fn log(this: &Socket, data: &::js_sys::Array);
        #[cfg(feature = "Socket")]
        #[wasm_bindgen(method, js_class = "Socket", js_name = "log")]
        pub fn log_1(this: &Socket, data_1: &JsValue);
    }
"#;

#[test]
fn a_type_that_no_crate_has_is_made_with_what_it_declares() {
    let sdk = made(METER, METER_WEB, OBJECT);
    same(
        file(&sdk, "src/types/meter.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `Meter` of `spec`.
    #[wasm_bindgen(extends = "::web_sys::EventTarget", extends = "::js_sys::Object", js_name = "Meter", typescript_type = "Meter")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub type Meter;

    /// `new Meter()`
    #[wasm_bindgen(catch, constructor, js_class = "Meter")]
    pub fn new(name: &str) -> Result<Meter, JsValue>;

    /// `new Meter()`
    #[cfg(feature = "MeterOptions")]
    #[wasm_bindgen(catch, constructor, js_class = "Meter")]
    pub fn new_with_options(name: &str, options: &MeterOptions) -> Result<Meter, JsValue>;

    /// `Meter.label`
    #[wasm_bindgen(method, getter, js_class = "Meter", js_name = "label")]
    pub fn label(this: &Meter) -> Option<String>;

    /// `Meter.level`
    #[wasm_bindgen(method, getter, js_class = "Meter", js_name = "level")]
    pub fn level(this: &Meter) -> f64;

    /// `Meter.onchange`
    #[wasm_bindgen(method, getter, js_class = "Meter", js_name = "onchange")]
    pub fn onchange(this: &Meter) -> Option<::js_sys::Function>;

    /// `Meter.label = value`
    #[wasm_bindgen(method, setter, js_class = "Meter", js_name = "label")]
    pub fn set_label(this: &Meter, value: Option<&str>);

    /// `Meter.onchange = value`
    #[wasm_bindgen(method, setter, js_class = "Meter", js_name = "onchange")]
    pub fn set_onchange(this: &Meter, value: Option<&::js_sys::Function>);

    /// `Meter.supported`
    #[wasm_bindgen(static_method_of = "Meter", getter, js_class = "Meter", js_name = "supported")]
    pub fn supported() -> bool;

    /// `Meter.entries()`
    #[wasm_bindgen(method, js_class = "Meter", js_name = "entries")]
    pub fn entries(this: &Meter) -> ::js_sys::Iterator;

    /// `Meter.forEach()`
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "forEach")]
    pub fn for_each(this: &Meter, callback: &::js_sys::Function) -> Result<(), JsValue>;

    /// `Meter.forEach()`
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "forEach")]
    pub fn for_each_with_this_arg(this: &Meter, callback: &::js_sys::Function, this_arg: &JsValue) -> Result<(), JsValue>;

    /// `Meter.item()`
    #[cfg(feature = "Reading")]
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "item")]
    pub fn item(this: &Meter, index: u32) -> Result<Option<Reading>, JsValue>;

    /// `Meter.keys()`
    #[wasm_bindgen(method, js_class = "Meter", js_name = "keys")]
    pub fn keys(this: &Meter) -> ::js_sys::Iterator;

    /// `Meter.mark()`
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "mark")]
    pub fn mark(this: &Meter, what: &JsValue, values: &JsValue) -> Result<(), JsValue>;

    /// `Meter.mark()`
    #[wasm_bindgen(catch, method, variadic, js_class = "Meter", js_name = "mark")]
    pub fn mark_with_rest(this: &Meter, what: &JsValue, values: &JsValue, rest: &::js_sys::Array) -> Result<(), JsValue>;

    /// `Meter.start()`
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "start")]
    pub fn start(this: &Meter) -> Result<::js_sys::Promise, JsValue>;

    /// `Meter.start()`
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "start")]
    pub fn start_with_delay(this: &Meter, delay: i32) -> Result<::js_sys::Promise, JsValue>;

    /// `Meter.start()`
    #[wasm_bindgen(catch, method, js_class = "Meter", js_name = "start")]
    pub fn start_with_delay_and_loud(this: &Meter, delay: i32, loud: bool) -> Result<::js_sys::Promise, JsValue>;

    /// `Meter.toString()`
    #[wasm_bindgen(method, js_class = "Meter", js_name = "toString")]
    pub fn to_string(this: &Meter) -> String;

    /// `Meter.values()`
    #[wasm_bindgen(method, js_class = "Meter", js_name = "values")]
    pub fn values(this: &Meter) -> ::js_sys::Iterator;

    /// `Meter.find()`
    #[wasm_bindgen(catch, static_method_of = "Meter", js_class = "Meter", js_name = "find")]
    pub fn find(name: &str) -> Result<Option<Meter>, JsValue>;

    /// `this[index]` of `Meter`
    #[cfg(feature = "Reading")]
    #[wasm_bindgen(method, js_class = "Meter", indexing_getter)]
    pub fn get_with_index(this: &Meter, index: u32) -> Option<Reading>;

    /// `this[name]` of `Meter`
    #[cfg(feature = "Reading")]
    #[wasm_bindgen(method, js_class = "Meter", indexing_getter)]
    pub fn get_with_name(this: &Meter, name: &str) -> Option<Reading>;
}

impl Meter {
    /// `Meter.BIG`
    pub const BIG: u64 = 0xFFFF;
    /// `Meter.FAR`
    pub const FAR: i64 = -9007199254740991;
    /// `Meter.GAIN`
    pub const GAIN: f64 = -1.5e3;
    /// `Meter.IDLE`
    pub const IDLE: u16 = 0;
    /// `Meter.NONE`
    pub const NONE: f32 = f32::NAN;
    /// `Meter.ON`
    pub const ON: bool = true;
    /// `Meter.TOP`
    pub const TOP: f64 = f64::INFINITY;
    /// `Meter.WHOLE`
    pub const WHOLE: f64 = 2.0;
}
"##,
    );
    // No object of JavaScript stands for `Reading`.
    let reading = file(&sdk, "src/types/reading.rs");
    assert!(reading.contains(
        r#"#[wasm_bindgen(is_type_of = |_| false, extends = "::js_sys::Object", js_name = "Reading", typescript_type = "Reading")]"#
    ));
    // `Meter` is there with the type of the crate that it inherits from.
    same(
        features(&sdk),
        r##"[features]
default = []
# Every type.
all = [
    "EventTarget",
    "Meter",
    "MeterOptions",
    "Reading",
]
EventTarget = ["web-sys/EventTarget"]
Meter = ["EventTarget"]
MeterOptions = []
Reading = []
"##,
    );
    assert_eq!(
        (sdk.types, sdk.traits, sdk.functions, sdk.features),
        (3, 0, 25, 4)
    );
    assert_eq!(
        said(&sdk, "Meter", Kind::Interface, ""),
        "rnkit_web_sdk::Meter +Meter"
    );
    assert_eq!(
        said(&sdk, "Meter", Kind::Method, "item"),
        "item +Meter +Reading"
    );
    assert_eq!(
        said(&sdk, "Meter", Kind::NamedGetter, ""),
        "get_with_name +Meter +Reading"
    );
    let start = &sdk.made[&("Meter".to_owned(), Kind::Method, "start".to_owned())];
    assert_eq!(
        (start.counts.iter().copied().collect::<Vec<_>>(), start.rest),
        (vec![0, 1, 2], false)
    );
    let mark = &sdk.made[&("Meter".to_owned(), Kind::Method, "mark".to_owned())];
    assert_eq!(
        (mark.counts.iter().copied().collect::<Vec<_>>(), mark.rest),
        (vec![2], true)
    );
}

#[test]
fn a_dictionary_is_made_from_what_it_cannot_be_without() {
    let sdk = made(DICTIONARIES, DICTIONARIES_WEB, OBJECT);
    same(
        file(&sdk, "src/types/reading_init.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `ReadingInit` of `spec`.
    #[wasm_bindgen(extends = "::web_sys::EventInit", extends = "::js_sys::Object", js_name = "ReadingInit", typescript_type = "ReadingInit")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub type ReadingInit;

    /// `ReadingInit.by`
    #[cfg(feature = "Reading")]
    #[wasm_bindgen(method, getter = "by")]
    pub fn get_by(this: &ReadingInit) -> Reading;

    /// `ReadingInit.more`
    #[wasm_bindgen(method, getter = "more")]
    pub fn get_more(this: &ReadingInit) -> Option<::js_sys::Array>;

    /// `ReadingInit.value`
    #[wasm_bindgen(method, getter = "value")]
    pub fn get_value(this: &ReadingInit) -> f64;

    /// `ReadingInit.by = value`
    #[cfg(feature = "Reading")]
    #[wasm_bindgen(method, setter = "by")]
    pub fn set_by(this: &ReadingInit, value: &Reading);

    /// `ReadingInit.more = value`
    #[wasm_bindgen(method, setter = "more")]
    pub fn set_more(this: &ReadingInit, value: &JsValue);

    /// `ReadingInit.value = value`
    #[wasm_bindgen(method, setter = "value")]
    pub fn set_value(this: &ReadingInit, value: f64);

    #[wasm_bindgen(method, setter = "kind")]
    fn put_kind(this: &ReadingInit, value: &str);
}

impl ReadingInit {
    /// A `ReadingInit` with what it cannot be without.
    #[cfg(feature = "Reading")]
    pub fn new(by: &Reading, kind: &str, value: f64) -> Self {
        let made: Self = ::js_sys::Object::new().unchecked_into();
        made.set_by(by);
        made.put_kind(kind);
        made.set_value(value);
        made
    }
}
"##,
    );
    // A field of what it inherits from is set by a function of its own,
    // and the value that is made is not named as a field is.
    same(
        file(&sdk, "src/types/deep_init.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `DeepInit` of `spec`.
    #[wasm_bindgen(extends = "ReadingInit", extends = "::web_sys::EventInit", extends = "::js_sys::Object", js_name = "DeepInit", typescript_type = "DeepInit")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub type DeepInit;

    /// `DeepInit.made`
    #[wasm_bindgen(method, getter = "made")]
    pub fn get_made(this: &DeepInit) -> i32;

    /// `DeepInit.made = value`
    #[wasm_bindgen(method, setter = "made")]
    pub fn set_made(this: &DeepInit, value: i32);

    #[cfg(feature = "Reading")]
    #[wasm_bindgen(method, setter = "by")]
    fn put_by(this: &DeepInit, value: &Reading);

    #[wasm_bindgen(method, setter = "value")]
    fn put_value(this: &DeepInit, value: f64);

    #[wasm_bindgen(method, setter = "kind")]
    fn put_kind(this: &DeepInit, value: &str);
}

impl DeepInit {
    /// A `DeepInit` with what it cannot be without.
    #[cfg(feature = "Reading")]
    pub fn new(by: &Reading, kind: &str, made: i32, value: f64) -> Self {
        let made_: Self = ::js_sys::Object::new().unchecked_into();
        made_.put_by(by);
        made_.put_kind(kind);
        made_.set_made(made);
        made_.put_value(value);
        made_
    }
}
"##,
    );
    same(
        file(&sdk, "src/types/plain.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `Plain` of `spec`.
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Plain", typescript_type = "Plain")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub type Plain;

    /// `Plain.detail`
    #[wasm_bindgen(method, getter = "detail")]
    pub fn get_detail(this: &Plain) -> Option<i32>;

    /// `Plain.mode`
    #[cfg(feature = "Mode")]
    #[wasm_bindgen(method, getter = "mode")]
    pub fn get_mode(this: &Plain) -> Option<Mode>;

    /// `Plain.detail = value`
    #[wasm_bindgen(method, setter = "detail")]
    pub fn set_detail(this: &Plain, value: i32);

    /// `Plain.mode = value`
    #[cfg(feature = "Mode")]
    #[wasm_bindgen(method, setter = "mode")]
    pub fn set_mode(this: &Plain, value: Mode);
}

impl Plain {
    /// A `Plain` with nothing set.
    pub fn new() -> Self {
        ::js_sys::Object::new().unchecked_into()
    }
}

impl Default for Plain {
    fn default() -> Self {
        Self::new()
    }
}
"##,
    );
    same(
        features(&sdk),
        r##"[features]
default = []
# Every type.
all = [
    "DeepInit",
    "EventInit",
    "Mode",
    "Plain",
    "Reading",
    "ReadingInit",
]
DeepInit = ["EventInit", "ReadingInit"]
EventInit = ["web-sys/EventInit"]
Mode = []
Plain = []
Reading = []
ReadingInit = ["EventInit"]
"##,
    );
}

#[test]
fn an_enum_has_a_variant_for_each_value() {
    let sdk = made(DICTIONARIES, DICTIONARIES_WEB, OBJECT);
    same(
        file(&sdk, "src/types/mode.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

/// `Mode` of `spec`.
#[wasm_bindgen]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    None = "",
    N2d = "2d",
    AB = "a-b",
    AB_ = "a_b",
    ReadOnly = "read-only",
    Self_ = "self",
}
"##,
    );
    assert_eq!(said(&sdk, "Mode", Kind::Value, "a_b"), "AB_ +Mode");
}

#[test]
fn what_a_crate_leaves_out_of_a_type_is_a_trait_for_it() {
    let sdk = made(ELEMENT, ELEMENT_WEB, OBJECT);
    // `new`, `id` and `focus` are names of the crate for the type, `remove`
    // is one of what the type can be used as, `clone` is one of every type,
    // and `from` is one that every type has itself. `keys` is of `Object`
    // itself, which a value is not called by.
    same(
        file(&sdk, "src/types/element.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "Element")]
    type ElementRest;

    #[wasm_bindgen(catch, constructor, js_class = "Element")]
    fn new_0() -> Result<ElementRest, JsValue>;

    #[wasm_bindgen(method, getter, js_class = "Element", js_name = "ariaLabel")]
    fn aria_label(this: &ElementRest) -> Option<String>;

    #[wasm_bindgen(method, getter, js_class = "Element", js_name = "marginTop")]
    fn margin_top(this: &ElementRest) -> String;

    #[wasm_bindgen(method, setter, js_class = "Element", js_name = "ariaLabel")]
    fn set_aria_label(this: &ElementRest, value: Option<&str>);

    #[wasm_bindgen(catch, method, js_class = "Element", js_name = "clone")]
    fn clone_(this: &ElementRest) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_class = "Element", js_name = "focus")]
    fn focus_with_now(this: &ElementRest, now: bool) -> Result<(), JsValue>;

    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "Mode")]
    #[cfg(feature = "Sensor")]
    #[wasm_bindgen(catch, method, js_class = "Element", js_name = "observe")]
    fn observe(this: &ElementRest, sensor: &::web_sys::Sensor, mode: ::web_sys::Mode) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_class = "Element", js_name = "remove")]
    fn remove_(this: &ElementRest) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_class = "Element", js_name = "scroll")]
    fn scroll(this: &ElementRest) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, method, js_class = "Element", js_name = "scroll")]
    fn scroll_with_x(this: &ElementRest, x: i32) -> Result<(), JsValue>;

    #[wasm_bindgen(catch, static_method_of = "ElementRest", js_class = "Element", js_name = "from")]
    fn from_static(value: &JsValue) -> Result<::web_sys::Element, JsValue>;

    #[wasm_bindgen(catch, static_method_of = "ElementRest", js_class = "Element", js_name = "id")]
    fn id_static() -> Result<::web_sys::Element, JsValue>;

    #[wasm_bindgen(catch, static_method_of = "ElementRest", js_class = "Element", js_name = "keys")]
    fn keys() -> Result<::web_sys::Element, JsValue>;

    #[wasm_bindgen(method, getter, js_class = "Element", js_name = "margin-top")]
    fn margin_top_(this: &ElementRest) -> String;
}

/// What `web-sys` leaves out of `Element` of `spec`.
pub trait ElementExt: JsCast {
    /// `Element.ELEMENT_NODE`
    const ELEMENT_NODE: u16 = 1;

    /// `new Element()`
    fn new_0() -> Result<Self, JsValue> {
        ElementRest::new_0().map(JsCast::unchecked_into)
    }

    /// `Element.ariaLabel`
    fn aria_label(&self) -> Option<String> {
        self.unchecked_ref::<ElementRest>().aria_label()
    }

    /// `Element.marginTop`
    fn margin_top(&self) -> String {
        self.unchecked_ref::<ElementRest>().margin_top()
    }

    /// `Element.ariaLabel = value`
    fn set_aria_label(&self, value: Option<&str>) {
        self.unchecked_ref::<ElementRest>().set_aria_label(value)
    }

    /// `Element.clone()`
    fn clone_(&self) -> Result<(), JsValue> {
        self.unchecked_ref::<ElementRest>().clone_()
    }

    /// `Element.focus()`
    fn focus_with_now(&self, now: bool) -> Result<(), JsValue> {
        self.unchecked_ref::<ElementRest>().focus_with_now(now)
    }

    /// `Element.observe()`
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "Mode")]
    #[cfg(feature = "Sensor")]
    fn observe(&self, sensor: &::web_sys::Sensor, mode: ::web_sys::Mode) -> Result<(), JsValue> {
        self.unchecked_ref::<ElementRest>().observe(sensor, mode)
    }

    /// `Element.remove()`
    fn remove_(&self) -> Result<(), JsValue> {
        self.unchecked_ref::<ElementRest>().remove_()
    }

    /// `Element.scroll()`
    fn scroll(&self) -> Result<(), JsValue> {
        self.unchecked_ref::<ElementRest>().scroll()
    }

    /// `Element.scroll()`
    fn scroll_with_x(&self, x: i32) -> Result<(), JsValue> {
        self.unchecked_ref::<ElementRest>().scroll_with_x(x)
    }

    /// `Element.from()`
    fn from_static(value: &JsValue) -> Result<::web_sys::Element, JsValue> {
        ElementRest::from_static(value)
    }

    /// `Element.id()`
    fn id_static() -> Result<::web_sys::Element, JsValue> {
        ElementRest::id_static()
    }

    /// `Element.keys()`
    fn keys() -> Result<::web_sys::Element, JsValue> {
        ElementRest::keys()
    }

    /// `Element.margin-top`
    fn margin_top_(&self) -> String {
        self.unchecked_ref::<ElementRest>().margin_top_()
    }
}

impl ElementExt for ::web_sys::Element {}
"##,
    );
    assert_eq!(
        said(&sdk, "Element", Kind::Method, "observe"),
        "rnkit_web_sdk::ElementExt::observe +Element +Mode +Sensor +web_sys_unstable_apis"
    );
    assert_eq!(
        said(&sdk, "Element", Kind::Attribute, "margin-top"),
        "rnkit_web_sdk::ElementExt::margin_top_ +Element"
    );
    assert_eq!(said(&sdk, "Element", Kind::Attribute, "id"), "");
    // The crate has every value of `Mode`, so the enum stays the crate's.
    assert!(!sdk.files.contains_key("src/types/mode.rs"));
}

#[test]
fn a_trait_for_a_dictionary_is_for_those_that_inherit_from_it() {
    let sdk = made(ELEMENT, ELEMENT_WEB, OBJECT);
    same(
        file(&sdk, "src/types/event_init.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "EventInit")]
    type EventInitRest;

    #[wasm_bindgen(method, getter = "label")]
    fn get_label(this: &EventInitRest) -> Option<String>;

    #[wasm_bindgen(method, setter = "label")]
    fn set_label(this: &EventInitRest, value: &str);
}

/// What `web-sys` leaves out of `EventInit` of `spec`.
pub trait EventInitExt: JsCast {
    /// `EventInit.label`
    fn get_label(&self) -> Option<String> {
        self.unchecked_ref::<EventInitRest>().get_label()
    }

    /// `EventInit.label = value`
    fn set_label(&self, value: &str) {
        self.unchecked_ref::<EventInitRest>().set_label(value)
    }
}

impl EventInitExt for ::web_sys::EventInit {}
#[cfg(feature = "DragInit")]
impl EventInitExt for ::web_sys::DragInit {}
"##,
    );
    // A dictionary that is made here can be used as those of the crate.
    assert!(file(&sdk, "src/types/made_init.rs").contains(
        r#"extends = "::web_sys::DragInit", extends = "::web_sys::EventInit", extends = "::js_sys::Object""#
    ));
    same(
        file(&sdk, "src/types/mod.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#[cfg(feature = "Element")]
mod element;
#[cfg(feature = "Element")]
pub use element::*;
#[cfg(feature = "EventInit")]
mod event_init;
#[cfg(feature = "EventInit")]
pub use event_init::*;
#[cfg(feature = "MadeInit")]
mod made_init;
#[cfg(feature = "MadeInit")]
pub use made_init::*;
"##,
    );
    same(
        features(&sdk),
        r##"[features]
default = []
# Every type.
all = [
    "DragInit",
    "Element",
    "EventInit",
    "MadeInit",
    "Mode",
    "Sensor",
]
DragInit = ["web-sys/DragInit"]
Element = ["web-sys/Element"]
EventInit = ["web-sys/EventInit"]
MadeInit = ["DragInit", "EventInit"]
Mode = ["web-sys/Mode"]
Sensor = ["web-sys/Sensor"]
"##,
    );
    assert!(file(&sdk, "Cargo.toml").contains(
        r#"unexpected_cfgs = { level = "warn", check-cfg = ["cfg(web_sys_unstable_apis)"] }"#
    ));
    assert_eq!(
        (sdk.types, sdk.traits, sdk.functions, sdk.features),
        (1, 2, 16, 6)
    );
}

#[test]
fn a_namespace_is_a_module_of_functions() {
    let sdk = made(NAMESPACES, NAMESPACES_WEB, OBJECT);
    // What is read is asked of the namespace as of a type.
    same(
        file(&sdk, "src/types/css.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
//! `CSS` of `spec`.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "CSS")]
    type CssRest;

    #[cfg(feature = "Registry")]
    #[wasm_bindgen(static_method_of = "CssRest", getter, js_class = "CSS", js_name = "highlights")]
    fn highlights() -> Registry;

    /// `CSS.paint()`
    #[wasm_bindgen(catch, js_namespace = "CSS", js_name = "paint")]
    pub fn paint() -> Result<(), JsValue>;

    /// `CSS.paint()`
    #[wasm_bindgen(catch, variadic, js_namespace = "CSS", js_name = "paint")]
    pub fn paint_with_what(what: &::js_sys::Array) -> Result<(), JsValue>;

    /// `CSS.px()`
    #[wasm_bindgen(catch, js_namespace = "CSS", js_name = "px")]
    pub fn px(value: f64) -> Result<f64, JsValue>;
}

/// `CSS.highlights`
#[cfg(feature = "Registry")]
pub fn highlights() -> Registry {
    CssRest::highlights()
}
"##,
    );
    same(
        file(&sdk, "src/types/gauge.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
//! `Gauge` of `spec`.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

/// `Gauge.MAX`
pub const MAX: u32 = 4;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "Gauge")]
    type GaugeRest;

    #[wasm_bindgen(static_method_of = "GaugeRest", getter, js_class = "Gauge", js_name = "on")]
    fn on() -> bool;

    /// `Gauge.reset()`
    #[wasm_bindgen(catch, js_namespace = "Gauge", js_name = "reset")]
    pub fn reset() -> Result<(), JsValue>;
}

/// `Gauge.on`
pub fn on() -> bool {
    GaugeRest::on()
}
"##,
    );
    same(
        file(&sdk, "src/types/limits.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
//! `Limits` of `spec`.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

/// `Limits.MOST`
pub const MOST: u32 = 0x10;
"##,
    );
    same(
        file(&sdk, "src/types/mod.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#[cfg(feature = "css")]
pub mod css;
#[cfg(feature = "gauge")]
pub mod gauge;
#[cfg(feature = "limits")]
pub mod limits;
#[cfg(feature = "Registry")]
mod registry;
#[cfg(feature = "Registry")]
pub use registry::*;
"##,
    );
    assert_eq!(
        said(&sdk, "CSS", Kind::StaticAttribute, "highlights"),
        "rnkit_web_sdk::css::highlights +Registry +css"
    );
    assert_eq!(
        said(&sdk, "Gauge", Kind::Namespace, ""),
        "rnkit_web_sdk::gauge +gauge"
    );
    assert_eq!(
        said(&sdk, "Gauge", Kind::Constant, "MAX"),
        "rnkit_web_sdk::gauge::MAX +gauge"
    );
}

#[test]
fn what_a_page_gives_is_taken_as_any_object() {
    let sdk = made(GIVEN_BY_A_PAGE, "", OBJECT);
    // What a map stands for does not fail, except where it calls a
    // function of the page.
    same(
        file(&sdk, "src/types/thing.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `Thing` of `spec`.
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Thing", typescript_type = "Thing")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub type Thing;

    /// `Thing.size`
    #[wasm_bindgen(method, getter, js_class = "Thing", js_name = "size")]
    pub fn size(this: &Thing) -> u32;

    /// `Thing.watcher`
    #[wasm_bindgen(method, getter, js_class = "Thing", js_name = "watcher")]
    pub fn watcher(this: &Thing) -> ::js_sys::Object;

    /// `Thing.clear()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "clear")]
    pub fn clear(this: &Thing);

    /// `Thing.delete()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "delete")]
    pub fn delete(this: &Thing, key: &str) -> bool;

    /// `Thing.entries()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "entries")]
    pub fn entries(this: &Thing) -> ::js_sys::Iterator;

    /// `Thing.forEach()`
    #[wasm_bindgen(catch, method, js_class = "Thing", js_name = "forEach")]
    pub fn for_each(this: &Thing, callback: &::js_sys::Function) -> Result<(), JsValue>;

    /// `Thing.forEach()`
    #[wasm_bindgen(catch, method, js_class = "Thing", js_name = "forEach")]
    pub fn for_each_with_this_arg(this: &Thing, callback: &::js_sys::Function, this_arg: &JsValue) -> Result<(), JsValue>;

    /// `Thing.get()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "get")]
    pub fn get(this: &Thing, key: &str) -> Option<Thing>;

    /// `Thing.has()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "has")]
    pub fn has(this: &Thing, key: &str) -> bool;

    /// `Thing.keys()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "keys")]
    pub fn keys(this: &Thing) -> ::js_sys::Iterator;

    /// `Thing.set()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "set")]
    pub fn set(this: &Thing, key: &str, value: &Thing) -> Thing;

    /// `Thing.values()`
    #[wasm_bindgen(method, js_class = "Thing", js_name = "values")]
    pub fn values(this: &Thing) -> ::js_sys::Iterator;

    /// `Thing.watch()`
    #[wasm_bindgen(catch, method, js_class = "Thing", js_name = "watch")]
    pub fn watch(this: &Thing, watcher: Option<&::js_sys::Object>) -> Result<(), JsValue>;
}
"##,
    );
    assert!(!sdk.files.contains_key("src/types/watcher.rs"));
    for (kind, name) in [
        (Kind::CallbackInterface, ""),
        (Kind::Constant, "ALL"),
        (Kind::Method, "changed"),
    ] {
        assert_eq!(said(&sdk, "Watcher", kind, name), format!("- {GIVEN}"));
    }
}

#[test]
fn what_a_set_and_a_stream_stand_for_is_made() {
    let sdk = made(GIVEN_BY_A_PAGE, "", OBJECT);
    assert_eq!(
        functions(file(&sdk, "src/types/bag.rs")),
        [
            "pub fn size(this: &Bag) -> u32;",
            "pub fn add(this: &Bag, value: i32) -> Bag;",
            "pub fn clear(this: &Bag);",
            "pub fn delete(this: &Bag, value: i32) -> bool;",
            "pub fn entries(this: &Bag) -> ::js_sys::Iterator;",
            "pub fn for_each(this: &Bag, callback: &::js_sys::Function) -> Result<(), JsValue>;",
            "pub fn for_each_with_this_arg(this: &Bag, callback: &::js_sys::Function, this_arg: &JsValue) -> Result<(), JsValue>;",
            "pub fn has(this: &Bag, value: i32) -> bool;",
            "pub fn keys(this: &Bag) -> ::js_sys::Iterator;",
            "pub fn values(this: &Bag) -> ::js_sys::Iterator;",
        ]
    );
    assert_eq!(
        functions(file(&sdk, "src/types/stream.rs")),
        [
            "pub fn values(this: &Stream) -> ::js_sys::AsyncIterator;",
            "pub fn values_with_from(this: &Stream, from: &str) -> ::js_sys::AsyncIterator;",
        ]
    );
}

#[test]
fn a_type_inside_a_namespace_is_named_with_it() {
    let sdk = made(SCOPED, "", SCOPED_LANGUAGE);
    same(
        file(&sdk, "src/types/web_assembly_global.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = "WebAssembly", js_name = "Global")]
    type WebAssemblyGlobalRest;

    #[cfg(feature = "GlobalDescriptor")]
    #[wasm_bindgen(catch, constructor, js_class = "Global", js_namespace = "WebAssembly")]
    fn new_1(descriptor: &GlobalDescriptor) -> Result<WebAssemblyGlobalRest, JsValue>;

    #[wasm_bindgen(method, setter, js_class = "Global", js_name = "value", js_namespace = "WebAssembly")]
    fn set_value(this: &WebAssemblyGlobalRest, value: &JsValue);
}

/// What `js-sys` leaves out of `WebAssembly.Global` of `spec`.
pub trait WebAssemblyGlobalExt: JsCast {
    /// `new WebAssembly.Global()`
    #[cfg(feature = "GlobalDescriptor")]
    fn new_1(descriptor: &GlobalDescriptor) -> Result<Self, JsValue> {
        WebAssemblyGlobalRest::new_1(descriptor).map(JsCast::unchecked_into)
    }

    /// `WebAssembly.Global.value = value`
    fn set_value(&self, value: &JsValue) {
        self.unchecked_ref::<WebAssemblyGlobalRest>().set_value(value)
    }
}

impl WebAssemblyGlobalExt for ::js_sys::WebAssembly::Global {}
"##,
    );
    same(
        file(&sdk, "src/types/web_assembly.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
//! `WebAssembly` of `spec`.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `WebAssembly.compile()`
    #[wasm_bindgen(catch, js_namespace = "WebAssembly", js_name = "compile")]
    pub fn compile(bytes: &JsValue) -> Result<::js_sys::Promise, JsValue>;
}
"##,
    );
    // A crate without features for its types has none to turn on.
    same(
        features(&sdk),
        r##"[features]
default = []
# Every type.
all = [
    "GlobalDescriptor",
    "WebAssembly",
    "WebAssemblyGlobal",
]
GlobalDescriptor = []
WebAssembly = []
WebAssemblyGlobal = []
"##,
    );
    assert_eq!(
        said(&sdk, "WebAssembly.Global", Kind::Constructor, ""),
        "rnkit_web_sdk::WebAssemblyGlobalExt::new_1 +GlobalDescriptor +WebAssemblyGlobal"
    );
}

#[test]
fn each_way_to_call_a_member_has_a_name_and_the_types_of_rust() {
    let sdk = made(CALLS, CALLS_WEB, OBJECT);
    // The crate takes any number of arguments for `log`, so there is
    // nothing to add for it.
    assert_eq!(
        functions(file(&sdk, "src/types/socket.rs")),
        [
            "fn anything(this: &SocketRest) -> Result<JsValue, JsValue>;",
            "fn blobs(this: &SocketRest) -> Result<::js_sys::Array, JsValue>;",
            "fn either(this: &SocketRest) -> Result<JsValue, JsValue>;",
            "fn mode(this: &SocketRest) -> Result<Option<Mode>, JsValue>;",
            "fn open(this: &SocketRest, url: &str) -> Result<(), JsValue>;",
            "fn open_with_name(this: &SocketRest, url: &str, name: &str) -> Result<(), JsValue>;",
            "fn open_with_name_and_now(this: &SocketRest, url: &str, name: &str, now: bool) -> Result<(), JsValue>;",
            "fn put(this: &SocketRest, blobs: &JsValue, sizes: &::js_sys::Object, one: Option<&::js_sys::Object>) -> Result<(), JsValue>;",
            "fn send(this: &SocketRest) -> Result<(), JsValue>;",
            "fn send_with_str(this: &SocketRest, data: &str) -> Result<(), JsValue>;",
            "fn send_with_blob(this: &SocketRest, data: &::web_sys::Blob) -> Result<(), JsValue>;",
            "fn send_with_str_and_flags(this: &SocketRest, data: &str, flags: i32) -> Result<(), JsValue>;",
            "fn take(this: &SocketRest, far: f64, small: u8, f: f32, mode: Mode, blob: Option<&::web_sys::Blob>) -> Result<(), JsValue>;",
            "fn thing(this: &SocketRest) -> Result<::js_sys::Object, JsValue>;",
            "fn type_(this: &SocketRest, self_: &str, this_: &::js_sys::Object, async_: &::js_sys::Symbol) -> Result<(), JsValue>;",
            "fn window(this: &SocketRest) -> Result<Option<::web_sys::Window>, JsValue>;",
        ]
    );
    assert_eq!(said(&sdk, "Socket", Kind::Method, "log"), "");
}

const WHOLE: &str = r#"
    enum Format { "gzip", "brotli" };
    interface Stream {
      constructor(Format format);
      readonly attribute Format format;
      attribute DOMString label;
      undefined reset(optional Format? to);
      undefined close();
      undefined pipe(Format from, optional boolean now);
    };
    dictionary StreamInit { Format format; };
    interface Sink { undefined open(Format format); };
"#;

const WHOLE_WEB: &str = r#"
    #[cfg(feature = "Format")]
    #[wasm_bindgen]
    pub enum Format { Gzip = "gzip" }
    #[wasm_bindgen]
    extern "C" {
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(extends = "::js_sys::Object", js_name = "Stream")]
        pub type Stream;
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(catch, constructor, js_class = "Stream")]
        pub fn new(format: Format) -> Result<Stream, JsValue>;
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(method, getter, js_class = "Stream")]
        pub fn format(this: &Stream) -> Format;
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(method, getter, js_class = "Stream")]
        pub fn label(this: &Stream) -> ::alloc::string::String;
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(method, setter, js_class = "Stream")]
        pub fn set_label(this: &Stream, value: &str);
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(method, js_class = "Stream")]
        pub fn reset(this: &Stream);
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(method, js_class = "Stream")]
        pub fn close(this: &Stream);
        #[cfg(feature = "Stream")]
        #[wasm_bindgen(method, js_class = "Stream")]
        pub fn pipe(this: &Stream, from: Format);
    }
    #[cfg(feature = "StreamInit")]
    mod gen_stream_init {
        #[wasm_bindgen]
        extern "C" {
            pub type StreamInit;
            #[wasm_bindgen(method, getter = "format")]
            pub fn get_format(this: &StreamInit) -> Option<Format>;
            #[wasm_bindgen(method, setter = "format")]
            pub fn set_format(this: &StreamInit, val: Format);
        }
    }
"#;

#[test]
fn an_enum_that_a_crate_has_a_part_of_is_made_whole() {
    let sdk = made(WHOLE, WHOLE_WEB, OBJECT);
    same(
        file(&sdk, "src/types/format.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

/// `Format` of `spec`.
/// With every value: the one of `web-sys` lacks `brotli`.
#[wasm_bindgen(private)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Brotli = "brotli",
    Gzip = "gzip",
}
"##,
    );
    // What the crate has with its own enum is made again with the whole
    // one, each way to call it that names the enum. `reset()` names none.
    same(
        file(&sdk, "src/types/stream.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "Stream")]
    type StreamRest;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(catch, constructor, js_class = "Stream")]
    fn new_1(format: Format) -> Result<StreamRest, JsValue>;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(method, getter, js_class = "Stream", js_name = "format")]
    fn format_(this: &StreamRest) -> Format;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(catch, method, js_class = "Stream", js_name = "pipe")]
    fn pipe_(this: &StreamRest, from: Format) -> Result<(), JsValue>;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(catch, method, js_class = "Stream", js_name = "pipe")]
    fn pipe_with_now(this: &StreamRest, from: Format, now: bool) -> Result<(), JsValue>;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(catch, method, js_class = "Stream", js_name = "reset")]
    fn reset_with_to(this: &StreamRest, to: Option<Format>) -> Result<(), JsValue>;
}

/// What `web-sys` leaves out of `Stream` of `spec`.
pub trait StreamExt: JsCast {
    /// `new Stream()`
    /// With the whole enum: the one of `web-sys` lacks values.
    #[cfg(feature = "Format")]
    fn new_1(format: Format) -> Result<Self, JsValue> {
        StreamRest::new_1(format).map(JsCast::unchecked_into)
    }

    /// `Stream.format`
    /// With the whole enum: the one of `web-sys` lacks values.
    #[cfg(feature = "Format")]
    fn format_(&self) -> Format {
        self.unchecked_ref::<StreamRest>().format_()
    }

    /// `Stream.pipe()`
    /// With the whole enum: the one of `web-sys` lacks values.
    #[cfg(feature = "Format")]
    fn pipe_(&self, from: Format) -> Result<(), JsValue> {
        self.unchecked_ref::<StreamRest>().pipe_(from)
    }

    /// `Stream.pipe()`
    #[cfg(feature = "Format")]
    fn pipe_with_now(&self, from: Format, now: bool) -> Result<(), JsValue> {
        self.unchecked_ref::<StreamRest>().pipe_with_now(from, now)
    }

    /// `Stream.reset()`
    #[cfg(feature = "Format")]
    fn reset_with_to(&self, to: Option<Format>) -> Result<(), JsValue> {
        self.unchecked_ref::<StreamRest>().reset_with_to(to)
    }
}

impl StreamExt for ::web_sys::Stream {}
"##,
    );
    same(
        file(&sdk, "src/types/stream_init.rs"),
        r##"// Generated by rnkit-codegen. Do not edit.
#![allow(unused_imports)]
use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = "StreamInit")]
    type StreamInitRest;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(method, getter = "format")]
    fn get_format_(this: &StreamInitRest) -> Option<Format>;

    #[cfg(feature = "Format")]
    #[wasm_bindgen(method, setter = "format")]
    fn set_format_(this: &StreamInitRest, value: Format);
}

/// What `web-sys` leaves out of `StreamInit` of `spec`.
pub trait StreamInitExt: JsCast {
    /// `StreamInit.format`
    /// With the whole enum: the one of `web-sys` lacks values.
    #[cfg(feature = "Format")]
    fn get_format_(&self) -> Option<Format> {
        self.unchecked_ref::<StreamInitRest>().get_format_()
    }

    /// `StreamInit.format = value`
    /// With the whole enum: the one of `web-sys` lacks values.
    #[cfg(feature = "Format")]
    fn set_format_(&self, value: Format) {
        self.unchecked_ref::<StreamInitRest>().set_format_(value)
    }
}

impl StreamInitExt for ::web_sys::StreamInit {}
"##,
    );
    // What is made here names the whole enum.
    assert_eq!(
        functions(file(&sdk, "src/types/sink.rs")),
        ["pub fn open(this: &Sink, format: Format) -> Result<(), JsValue>;"]
    );
    same(
        features(&sdk),
        r##"[features]
default = []
# Every type.
all = [
    "Format",
    "Sink",
    "Stream",
    "StreamInit",
]
Format = ["web-sys/Format"]
Sink = []
Stream = ["web-sys/Stream"]
StreamInit = ["web-sys/StreamInit"]
"##,
    );
    assert_eq!(
        said(&sdk, "Format", Kind::Enum, ""),
        "rnkit_web_sdk::Format +Format"
    );
    assert_eq!(
        said(&sdk, "Format", Kind::Value, "brotli"),
        "rnkit_web_sdk::Format::Brotli +Format"
    );
    // The value that the crate has stays the one of the crate.
    assert_eq!(said(&sdk, "Format", Kind::Value, "gzip"), "");
    assert_eq!(
        said(&sdk, "Stream", Kind::Attribute, "format"),
        "rnkit_web_sdk::StreamExt::format_ +Format +Stream"
    );
    assert_eq!(said(&sdk, "Stream", Kind::Method, "close"), "");
    for (kind, name) in [
        (Kind::Enum, ""),
        (Kind::Constructor, ""),
        (Kind::Method, "pipe"),
    ] {
        let owner = if kind == Kind::Enum {
            "Format"
        } else {
            "Stream"
        };
        assert!(sdk.made[&(owner.to_owned(), kind, name.to_owned())].whole);
    }
    assert_eq!(
        (sdk.types, sdk.traits, sdk.functions, sdk.features),
        (2, 2, 8, 4)
    );
}
