//! Debug APK only. Calls generated Android bindings on the UI thread and
//! reports what they returned. The Activity checks the report against Kotlin.
use rnkit_android_libraries::{
    androidx::core::graphics::ColorUtils, com::google::android::material::color::MaterialColors,
};
use rnkit_android_sdk::{
    Any, Env, Exception, Global, Reference, Subclass,
    android::{
        R_id,
        app::{Activity, Service},
        content::ContextWrapper,
        graphics::{Bitmap, Bitmap_Config, Canvas, Paint, Rect},
        os::Build_VERSION,
        util::Log,
        view::{
            View, View_MeasureSpec, View_OnClickListener, View_OnLongClickListener, ViewGroup,
            WindowMetrics,
        },
        widget::{
            AbsListView, BaseAdapter, Button, Checkable, Filter, Filter_FilterResults, Filterable,
            ListView, TextView,
        },
    },
    api_level, api_version, catch, enter, extend, extend_local,
    java::{
        io::{InputStream, StringWriter, Writer},
        lang::{Appendable, Integer, Object, Runnable, String as JavaString, System},
        util::{AbstractList, ArrayList, Comparator, Iterator, PrimitiveIterator_OfInt, Random},
    },
    with_api, with_api_range,
};
use rnkit_jni::sys;
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicUsize, Ordering},
    },
    time::Duration,
};

const TEXT: &str = "애랑 🎉";

fn verify_libraries<'env>(env: Env<'env>, activity: &'env Activity, report: &mut Vec<String>) {
    use rnkit_android_libraries::{
        androidx::core::{text::BidiFormatter, util::Pools_SimplePool},
        com::google::android::material::button::{
            MaterialButton, MaterialButton_OnCheckedChangeListener,
        },
    };
    let bidi = BidiFormatter::get_instance_boolean(env, false).expect("LTR context");
    let hebrew = bidi.is_rtl_string("שלום");
    let hangul = bidi.is_rtl_string("안녕하세요");
    report.push(format!("bidi={hebrew},{hangul}"));

    // A method on TextView and the setId call on View cross AppCompatButton.
    let buttons =
        rnkit_android_libraries::extend_local::<MaterialButton, Cell<u32>>(env, |class| {
            class.toggle(|toggled, this| {
                toggled.set(toggled.get() + 1);
                this.above().toggle();
            });
        });
    let button = buttons.new_context(env, Cell::new(0), activity);
    let platform: &Button = button;
    platform.set_text_char_sequence("다시 읽기");
    button.set_id(55);
    button.set_corner_radius(19);
    button.set_checkable(true);
    let clicks = Rc::new(Cell::new(0));
    let count = clicks.clone();
    let listener =
        MaterialButton_OnCheckedChangeListener::from_fn_local(env, move |_, view, checked| {
            assert_eq!(view.expect("checked button").get_id(), 55);
            if checked {
                count.set(count.get() + 1)
            }
        });
    button.add_on_checked_change_listener(listener);
    button.toggle();
    assert_eq!(
        buttons
            .state(button)
            .expect("extended MaterialButton")
            .get(),
        1
    );
    button.remove_on_checked_change_listener(listener);
    button.set_checked(false);
    button.set_checked(true);
    report.push(format!(
        "material={},{},{},{}",
        platform.get_text().expect("label"),
        button.get_corner_radius(),
        button.is_checked(),
        clicks.get()
    ));

    // Kotlin delivers a normal slider event through the erased Object bridge.
    use rnkit_android_libraries::com::google::android::material::slider::Slider_OnChangeListener;
    let receive = Slider_OnChangeListener::from_fn_local(env, |_, slider, value, user| {
        if !user && value == 0.5 {
            slider.set_id(420);
        }
    });
    activity
        .get_window()
        .expect("window")
        .get_decor_view()
        .set_tag(receive);

    // The class loader that loaded the AAR must also be visible to the
    // in-memory dex for this Rust subclass. Exercise both super and override.
    struct Seen(AtomicI32);
    let class = rnkit_android_libraries::extend::<Pools_SimplePool, Seen>(env, |class| {
        class.release(|state, this, element| {
            let result = this.above().release(element);
            if result {
                state.0.fetch_add(1, Ordering::Relaxed);
            }
            result
        });
    });
    let pool = class.new(env, Seen(AtomicI32::new(0)), 1);
    assert!(pool.release(button));
    assert!(!pool.release(activity));
    let same = pool
        .acquire()
        .expect("item")
        .cast::<MaterialButton>()
        .expect("MaterialButton")
        .get_id()
        == 55;
    report.push(format!(
        "pool={},{same}",
        class
            .state(pool)
            .expect("library subclass")
            .0
            .load(Ordering::Relaxed)
    ));
}

fn probe<'env>(env: Env<'env>, activity: &'env Activity) -> String {
    // Standalone JNI entry points must install the same app loader as the
    // RNKit Activity. An in-memory proxy can only see the platform by default.
    activity.register_class_loader();
    let mut report = Vec::new();
    let level = api_level(env);
    assert_eq!(level, Build_VERSION::sdk_int(env));
    let version = api_version(env);
    assert_eq!(version.0, level);
    assert_eq!(with_api_range(env, version.., || 7), Some(7));
    assert_eq!(
        with_api_range(env, ..version, || panic!("removed API resolved")),
        None::<()>
    );
    assert_eq!(
        with_api_range(env, (version.0, version.1 + 1).., || panic!(
            "future API resolved"
        )),
        None::<()>
    );
    if level >= 36 {
        assert_eq!(
            version.1,
            rnkit_android_sdk::android::os::Build::get_minor_sdk_version(
                env,
                Build_VERSION::sdk_int_full(env)
            )
        );
    } else {
        assert_eq!(version.1, 0);
    }
    report.push(format!("api={level}"));
    report.push(format!("minor={}", version.1));
    if let Some(settings) = with_api_range(env, (36, 1).., || {
        let paint = Paint::new(env);
        paint.set_font_variation_override("'wght' 550");
        paint
            .get_font_variation_override()
            .expect("font variation")
            .to_rust()
    }) {
        report.push(format!("variation={settings}"));
    }
    verify_libraries(env, activity, &mut report);
    let mixed = ColorUtils::blend_argb(env, 0xff3366ccu32 as i32, 0xffcc9933u32 as i32, 0.25);
    let roles = MaterialColors::get_color_roles_int_boolean(env, mixed, true);
    report.push(format!("libraries={mixed},{}", roles.get_accent()));
    let package = activity.get_package_name().expect("package name");
    report.push(format!("package={package}"));

    // The first generator case. `getDensity` and the three-argument constructor exist from API 34.
    let manager = activity.get_window_manager().expect("window manager");
    let modern = with_api(env, 30, || {
        let metrics = manager.get_current_window_metrics();
        let bounds = metrics.get_bounds();
        report.push(format!("bounds={}x{}", bounds.width(), bounds.height()));
        #[allow(deprecated)]
        let old = WindowMetrics::new(env, bounds, metrics.get_window_insets());
        assert_eq!(old.get_bounds().width(), bounds.width());
        let _ = with_api(env, 34, || {
            report.push(format!("density={}", metrics.get_density()));
            let copy = WindowMetrics::new_rect_window_insets_float(
                env,
                bounds,
                metrics.get_window_insets(),
                1.5,
            );
            assert_eq!(copy.get_density(), 1.5);
            assert!(copy.get_bounds().equals(bounds));
        });
    });
    if modern.is_err() {
        #[allow(deprecated)]
        let (width, height) = {
            let display = manager.get_default_display().expect("display");
            (display.get_width(), display.get_height())
        };
        report.push(format!("bounds={width}x{height}"));
    }
    assert!(
        with_api(env, level + 1, || unreachable!(
            "an unavailable member was called"
        ))
        .is_err()
    );

    // Public fields are read and written through JNI.
    let rect = Rect::new_int_int_int_int(env, 1, 2, 30, 40);
    assert_eq!((rect.left(), rect.width(), rect.height()), (1, 29, 38));
    rect.set_left(10);
    assert_eq!(rect.width(), 20);
    report.push(format!("rect={rect}"));

    // A view that Rust creates, configures and adds to the tree of the Activity.
    let text = TextView::new_context(env, activity);
    text.set_text_char_sequence(TEXT);
    text.set_padding(4, 8, 12, 16);
    text.set_visibility(View::INVISIBLE);
    assert_eq!(text.get_visibility(), View::INVISIBLE);
    text.set_visibility(View::VISIBLE);
    assert_eq!(text.get_padding_left(), 4);
    let read = text.get_text().expect("text").to_string();
    assert_eq!(read, TEXT);
    let content = activity
        .find_view_by_id(R_id::content)
        .expect("content view");
    let content = content
        .cast::<ViewGroup>()
        .expect("the content view is a ViewGroup");
    let before = content.get_child_count();
    content.add_view_view(text);
    assert_eq!(content.get_child_count(), before + 1);
    let child = content.get_child_at(before).expect("the added child");
    assert!(child.is_same(text));
    assert!(child.cast::<TextView>().is_some());
    assert!(child.cast::<ViewGroup>().is_none());
    report.push(format!("text={read}"));

    // An exception that Java does not declare unwinds, and `catch` returns it.
    let thrown = catch(|| activity.get_string_int(0)).expect_err("resource 0 does not exist");
    report.push(format!("thrown={}", thrown.class_name()));
    assert_eq!(text.get_text().expect("text").length(), 5);

    callbacks(env, activity, content, &mut report);
    subclasses(env, activity, content, &mut report);
    interfaces(env, activity, content, &mut report);

    // A global reference outlives the frame that released every local one.
    let kept = text.global();
    let units = env.frame(move |env| kept.get(env).get_text().map_or(0, |text| text.length()));
    assert_eq!(units, 5);
    report.join("\n")
}

fn int(object: Option<&Object>) -> i32 {
    let integer = object.and_then(|object| object.cast::<Integer>());
    integer.expect("an Integer").int_value()
}

/// Java calls Rust: listeners and other interfaces that Rust values implement.
fn callbacks<'env>(
    env: Env<'env>,
    activity: &'env Activity,
    content: &'env ViewGroup,
    report: &mut Vec<String>,
) {
    // The framework calls a listener that lives on this thread.
    let clicks = Rc::new(Cell::new(0));
    let seen = clicks.clone();
    let button = Button::new_context(env, activity);
    button.set_on_click_listener(View_OnClickListener::from_fn_local(env, move |_, view| {
        assert!(view.is_some_and(|view| view.cast::<Button>().is_some()));
        seen.set(seen.get() + 1);
    }));
    assert!(button.perform_click());
    assert!(button.perform_click());
    report.push(format!("clicks={}", clicks.get()));

    // A boolean result. From API 34 the framework also asks a default method of the
    // listener, which Rust leaves to Java.
    let presses = Rc::new(Cell::new(0));
    let seen = presses.clone();
    button.set_on_long_click_listener(View_OnLongClickListener::from_fn_local(env, move |_, _| {
        seen.set(seen.get() + 1);
        true
    }));
    content.add_view_view(button);
    assert!(button.perform_long_click());
    content.remove_view(button);
    report.push(format!("long={}", presses.get()));

    // Boxed arguments and a default method that Java composes over the Rust closure.
    let list = ArrayList::new(env);
    for value in [2, 3, 1] {
        list.add(Integer::value_of_int(env, value));
    }
    let descending = Comparator::from_fn(env, |_, left, right| int(right).cmp(&int(left)) as i32);
    list.sort(descending);
    let sorted = list.to_string();
    list.sort(descending.reversed());
    report.push(format!("sorted={sorted}{list}"));

    // A call that arrives later, when this native method has long returned.
    let text = JavaString::from_rust(env, "posted").global();
    let posted = content.post(Runnable::from_fn_local(env, move |this| {
        Log::i_string_string(this.env(), "RnkitBinding", &text);
        Log::i_string_string(this.env(), "RnkitBinding", "POSTED");
    }));
    assert!(posted);
}

/// The color that the view of Rust draws: opaque cobalt.
const COBALT: i32 = 0xFF2F_55E6_u32 as i32;

/// A view whose size and picture come from Rust.
struct Gauge {
    width: i32,
    height: i32,
    drawn: Cell<i32>,
}

struct Squares {
    count: i32,
}

struct Loud {
    calls: AtomicI32,
}

struct Seeded {
    seen: AtomicI64,
}

struct Closed(AtomicBool);

struct Tracked(Arc<AtomicUsize>);

impl Drop for Tracked {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// Rust extends classes of the platform. Android loads each class from a dex
/// file that the binding wrote in memory.
fn subclasses<'env>(
    env: Env<'env>,
    activity: &'env Activity,
    content: &'env ViewGroup,
    report: &mut Vec<String>,
) {
    // The value stays on the UI thread, so the class is a local one.
    let class = extend_local::<View, Gauge>(env, |class| {
        class.on_measure(|gauge, this, _width, _height| {
            // Protected and final in `View`: only a class below calls it.
            this.protected()
                .set_measured_dimension(gauge.width, gauge.height);
        });
        class.on_draw(|gauge, this, canvas| {
            // `super.onDraw(canvas)`
            this.above().on_draw(canvas);
            canvas.draw_color_int(COBALT);
            gauge.drawn.set(gauge.drawn.get() + 1);
            if this.is_attached_to_window() {
                // The framework drew the view in the window of the Activity.
                Log::i_string_string(this.env(), "RnkitBinding", "DRAWN");
            }
        });
    });
    let gauge = class.new_context(
        env,
        Gauge {
            width: 120,
            height: 80,
            drawn: Cell::new(0),
        },
        activity,
    );
    report.push(format!("class={}", gauge.class_name()));
    let any = View_MeasureSpec::make_measure_spec(env, 0, View_MeasureSpec::UNSPECIFIED);
    gauge.measure(any, any);
    report.push(format!(
        "gauge={}x{}",
        gauge.get_measured_width(),
        gauge.get_measured_height()
    ));
    gauge.layout(0, 0, 120, 80);
    let bitmap = Bitmap::create_bitmap_int_int_config(env, 120, 80, Bitmap_Config::argb_8888(env));
    gauge.draw(Canvas::new_bitmap(env, bitmap));
    let state = class.state(gauge).expect("the value of the view");
    report.push(format!("drawn={}", state.drawn.get()));
    report.push(format!("pixel={:08x}", bitmap.get_pixel(60, 40) as u32));
    content.add_view_view(gauge);

    // An abstract class: Java walks the list and asks Rust for every element.
    let class = extend::<AbstractList, Squares>(env, |class| {
        class.size(|squares, _| squares.count);
        class.get(|_, this, index| {
            Integer::value_of_int(this.env(), index * index).map(|square| square.upcast())
        });
    });
    let list = class.new(env, Squares { count: 4 });
    report.push(format!("squares={list}"));

    // A method that the classes above declare with three result types.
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
    writer.append_char(u16::from(b'a'));
    writer
        .upcast::<Writer>()
        .append_char(u16::from(b'b'))
        .expect("no error");
    writer
        .upcast::<Appendable>()
        .append_char(u16::from(b'c'))
        .expect("no error");
    let calls = class.state(writer).expect("the value of the writer");
    report.push(format!(
        "loud={writer}{}",
        calls.calls.load(Ordering::Relaxed)
    ));

    // The constructor above calls a method that Rust overrides, and finds the value.
    let class = extend::<Random, Seeded>(env, |class| {
        class.set_seed(|seeded, this, seed| {
            seeded.seen.store(seed, Ordering::Relaxed);
            this.above().set_seed(seed);
        });
        class.next(|_, _, bits| 0x1234_5678 >> (32 - bits));
    });
    let random = class.new_long(
        env,
        Seeded {
            seen: AtomicI64::new(0),
        },
        42,
    );
    let seeded = class.state(random).expect("the value of the object");
    report.push(format!(
        "seeded={}:{:x}",
        seeded.seen.load(Ordering::Relaxed),
        random.next_int()
    ));

    // An error of Rust is an exception of Java, of the class that the method declares.
    let class = extend::<InputStream, Closed>(env, |class| {
        class.read(|closed, this| {
            if closed.0.load(Ordering::Relaxed) {
                return Err(Exception::new(
                    this.env(),
                    c"java/io/IOException",
                    "the source is closed",
                ));
            }
            Ok(-1)
        });
    });
    let stream = class.new(env, Closed(AtomicBool::new(false)));
    assert_eq!(stream.read().expect("the end of the stream"), -1);
    class
        .state(stream)
        .expect("the value of the stream")
        .0
        .store(true, Ordering::Relaxed);
    let error = stream.read().expect_err("the stream is closed");
    report.push(format!("closed={}", error.class_name()));

    // Java drops the Rust value when it has collected the object and its copy.
    let drops = Arc::new(AtomicUsize::new(0));
    let counter = drops.clone();
    env.frame(move |env| {
        let class = extend::<ArrayList, Tracked>(env, |_| {});
        let list = class.new(env, Tracked(counter));
        let copy = list.clone().expect("the copy");
        let (first, second) = (class.state(list), class.state(copy));
        assert!(std::ptr::eq(&*first.unwrap(), &*second.unwrap()));
    });
    for _ in 0..100 {
        if drops.load(Ordering::SeqCst) != 0 {
            break;
        }
        System::gc(env);
        System::run_finalization(env);
        std::thread::sleep(Duration::from_millis(10));
    }
    report.push(format!("dropped={}", drops.load(Ordering::SeqCst)));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_rnkit_BindingProbeActivity_run(
    env: *mut sys::JNIEnv,
    activity: sys::jobject,
) -> sys::jobject {
    // SAFETY: Java passed the environment of this call and the Activity it runs on.
    unsafe {
        enter(env, |env| {
            let activity = Any::from_raw(activity).and_then(|object| object.cast::<Activity>());
            let report = probe(env, activity.expect("the receiver is an Activity"));
            JavaString::from_rust(env, &report).as_any().as_raw()
        })
    }
}

/// A row of a list. The list checks it through `android.widget.Checkable`.
#[derive(Default)]
struct Row {
    checked: Cell<bool>,
}

fn rows(env: Env<'_>) -> Subclass<TextView, Row> {
    extend_local::<TextView, Row>(env, |class| {
        // An interface that `TextView` does not have.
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
    })
}

const NAMES: [&str; 4] = ["Hana", "Duri", "Nana", "Sena"];

/// The adapter of the list: the names it shows now, and how many rows it made.
struct Names {
    shown: RefCell<Vec<String>>,
    made: Cell<i32>,
}

fn names(env: Env<'_>) -> Subclass<BaseAdapter, Names> {
    extend_local::<BaseAdapter, Names>(env, |class| {
        // `BaseAdapter` leaves these four methods of `android.widget.Adapter` without a body.
        class.get_count(|names, _| names.shown.borrow().len() as i32);
        class.get_item(|names, this, position| {
            let shown = names.shown.borrow();
            Some(JavaString::from_rust(this.env(), &shown[position as usize]).upcast())
        });
        class.get_item_id(|_, _, position| i64::from(position));
        class.get_view(|names, this, position, old, parent| {
            let env = this.env();
            // The list hands back a row that it has no place for any more.
            let row = old
                .and_then(|old| old.cast::<TextView>())
                .unwrap_or_else(|| {
                    names.made.set(names.made.get() + 1);
                    let context = parent.and_then(|parent| parent.get_context());
                    rows(env).new_context(env, Row::default(), context.expect("the context"))
                });
            row.set_text_char_sequence(names.shown.borrow()[position as usize].as_str());
            Some(row.upcast())
        });
        // `android.widget.Filterable`, which `BaseAdapter` does not have.
        class.implement::<Filterable>().get_filter(|_, this| {
            let adapter = this.object().global();
            Some(matchers(this.env()).new(this.env(), Matcher { adapter }))
        });
    })
}

/// The filter of the adapter. Android asks it on a thread of its own and
/// hands the answer back on the UI thread.
struct Matcher {
    adapter: Global<BaseAdapter>,
}

fn matchers(env: Env<'_>) -> Subclass<Filter, Matcher> {
    extend::<Filter, Matcher>(env, |class| {
        // Both methods are protected and without a body in `Filter`. This one
        // runs on the filter thread.
        class.perform_filtering(|_, this, constraint| {
            let env = this.env();
            let wanted = constraint.map_or_else(String::new, |text| text.to_string());
            let found = ArrayList::new(env);
            for name in NAMES {
                if name.contains(&wanted) {
                    found.add(name);
                }
            }
            let results = Filter_FilterResults::new(env);
            results.set_count(found.size());
            results.set_values(found);
            Some(results)
        });
        // And this one on the UI thread, where the Rust value of the adapter lives.
        class.publish_results(|matcher, this, _, results| {
            let env = this.env();
            let found = results
                .and_then(|results| results.values())
                .and_then(|values| values.cast::<ArrayList>())
                .expect("the list of the filter");
            let adapter = matcher.adapter.get(env);
            let state = names(env).state(adapter).expect("the adapter of Rust");
            let shown: Vec<String> = (0..found.size())
                .map(|index| found.get(index).expect("a name").to_string())
                .collect();
            let line = format!("filtered={}", shown.join(","));
            *state.shown.borrow_mut() = shown;
            adapter.notify_data_set_changed();
            Log::i_string_string(env, "RnkitBinding", &line);
            Log::i_string_string(env, "RnkitBinding", "FILTERED");
        });
    })
}

struct Countdown(AtomicI32);

struct Lazy;

/// A class of Rust has interfaces that the class above it does not have.
/// The framework reaches the Rust methods through those interfaces.
fn interfaces<'env>(
    env: Env<'env>,
    activity: &'env Activity,
    content: &'env ViewGroup,
    report: &mut Vec<String>,
) {
    let class = names(env);
    let adapter = class.new(
        env,
        Names {
            shown: RefCell::new(NAMES.iter().map(|name| (*name).to_owned()).collect()),
            made: Cell::new(0),
        },
    );
    let list = ListView::new_context(env, activity);
    list.set_adapter(adapter);
    list.set_choice_mode(AbsListView::CHOICE_MODE_SINGLE);
    list.set_item_checked(1, true);
    let exactly = |size| View_MeasureSpec::make_measure_spec(env, size, View_MeasureSpec::EXACTLY);
    let lay_out = || {
        list.measure(exactly(600), exactly(1200));
        list.layout(0, 0, 600, 1200);
    };
    // One letter for each row on the screen: whether the list checked it.
    let checks = || -> String {
        (0..list.get_child_count())
            .map(|index| {
                let row = list.get_child_at(index).expect("a row");
                let row = row.cast::<Checkable>().expect("a row that a list checks");
                if row.is_checked() { '1' } else { '0' }
            })
            .collect()
    };
    lay_out();
    report.push(format!("rows={}", checks()));
    list.set_item_checked(3, true);
    lay_out();
    report.push(format!("rows_after={}", checks()));
    let state = class.state(adapter).expect("the value of the adapter");
    report.push(format!("made={}", state.made.get()));

    let filter = adapter
        .cast::<Filterable>()
        .expect("an adapter with a filter")
        .get_filter()
        .expect("the filter of Rust");
    report.push(format!("filter={}", filter.class_name()));
    // The answer comes later: `FILTERED` in the log.
    filter.filter_char_sequence("an");
    content.add_view_view(list);

    // `PrimitiveIterator.OfInt` has a default body for `next()`, which is the
    // method that `Iterator` declares without one. Rust leaves it to Java.
    let class = extend::<Object, Countdown>(env, |class| {
        let ints = class.implement::<PrimitiveIterator_OfInt>();
        ints.has_next(|countdown, _| countdown.0.load(Ordering::Relaxed) > 0);
        ints.next_int(|countdown, _| countdown.0.fetch_sub(1, Ordering::Relaxed));
    });
    let ints = class.new(env, Countdown(AtomicI32::new(3)));
    let ints = ints.cast::<Iterator>().expect("an iterator");
    let mut seen = Vec::new();
    while ints.has_next() {
        seen.push(ints.next().expect("a number").to_string());
    }
    report.push(format!("countdown={}", seen.join(",")));

    // A method without a body is refused when the class is defined, not when Java calls it.
    let refused = catch_unwind(AssertUnwindSafe(|| {
        extend::<Object, Lazy>(env, |class| {
            class.implement::<Runnable>();
        });
    }));
    let message = refused.expect_err("a class without a body for `run`");
    let message = message
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    report.push(format!(
        "refused={}",
        message.contains("needs a body for `public abstract void java.lang.Runnable.run()`")
    ));

    // `Context` declares methods that Android hides from applications, and
    // `ContextWrapper` answers them with methods that it hides too. A class
    // below is asked for the methods of the public API only: an interface of
    // its own is taken, and a missing body is the one that is named.
    let class = extend_local::<ContextWrapper, Lazy>(env, |class| {
        class.implement::<Runnable>().run(|_, this| {
            let name = this.get_package_name().expect("a package name");
            Log::i_string_string(
                this.env(),
                "RnkitBinding",
                format!("wrapped={name}").as_str(),
            );
        });
    });
    let wrapper = class.new(env, Lazy, activity);
    wrapper.cast::<Runnable>().expect("a Runnable").run();
    let refused = catch_unwind(AssertUnwindSafe(|| {
        extend::<Service, Lazy>(env, |class| {
            class.implement::<Runnable>().run(|_, _| ());
        });
    }));
    let message = refused.expect_err("a service without a body for `onBind`");
    let message = message
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    report.push(format!(
        "service={}",
        message.contains(
            "needs a body for `public abstract android.os.IBinder \
             android.app.Service.onBind(android.content.Intent)`"
        )
    ));
}
