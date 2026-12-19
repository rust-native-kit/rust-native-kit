use rnkit_image::{Frame, ImageFit, Pool, Request, Source, freshness, image};
use rnkit_view::{Node, View};
use std::{cell::Cell, rc::Rc};

fn key(name: &str) -> Request {
    Request {
        url: format!("https://example.test/{name}"),
        width: 80,
        height: 60,
        fit: ImageFit::Cover,
        watch: 0,
    }
}

#[test]
fn frame_reserves_space_and_density_is_part_of_the_cache_key() {
    let node = image("https://example.test/a")
        .dimensions(40, 30)
        .fit(ImageFit::Contain)
        .alt("lake")
        .into_node();
    let Node::Native {
        create, attributes, ..
    } = node
    else {
        panic!()
    };
    let frame = create.get::<Frame>().unwrap();
    assert_eq!(frame.alt, "lake");
    assert_eq!(
        (attributes.layout.min_width, attributes.layout.min_height),
        (40, 30)
    );
    let source = Source("https://example.test/a".into(), 0);
    let a = frame.request(&source, 2.).unwrap();
    assert_eq!((a.width, a.height), (80, 60));
    assert_ne!(a, key("a"));
    assert_ne!(a, frame.request(&source, 3.).unwrap());
    assert_eq!(frame.request(&source, 999.).unwrap().width, 4096);
    assert!(frame.request(&source, f64::NAN).is_none());
    for bad in [
        "",
        "file:///tmp/a",
        "http://example.test/a",
        "http://localhost.example/a",
        "http://127.0.0.1:85@evil.invalid/",
        "https://",
        "https://host/a\0",
    ] {
        assert!(frame.request(&Source(bad.into(), 0), 1.).is_none());
    }
}

#[test]
fn cancel_only_after_last_target_and_ignore_late_completion_for_same_key() {
    let pool = Pool::<usize>::new(10);
    let canceled = Rc::new(Cell::new(0));
    let first = Cell::new(0);
    let a = pool.load(
        key("a"),
        |job, _| first.set(job),
        |_| panic!(),
        |_| panic!(),
    );
    let n = canceled.clone();
    let b = pool.load(key("a"), |_, _| panic!(), move |id| n.set(id), |_| panic!());
    drop(a);
    assert_eq!(canceled.get(), 0);
    drop(b);
    assert_eq!(canceled.get(), first.get());
    let second = Cell::new(0);
    let got = Rc::new(Cell::new(None));
    let dst = got.clone();
    let _c = pool.load(
        key("a"),
        |job, _| second.set(job),
        |_| panic!(),
        move |v| dst.set(v.copied()),
    );
    pool.finish(first.get(), Some(41), 1, 60_000);
    assert_eq!(got.get(), None);
    pool.finish(second.get(), Some(42), 1, 60_000);
    assert_eq!(got.get(), Some(42));
}

#[test]
fn coalesced_success_reaches_live_targets_and_a_hit_does_not_restart_io() {
    let pool = Pool::new(10);
    let first = Cell::new(0);
    let a = pool.load(key("a"), |id, _| first.set(id), |_| panic!(), |_| panic!());
    let total = Rc::new(Cell::new(0));
    let join = || {
        let log = total.clone();
        pool.load(
            key("a"),
            |_, _| panic!("another download"),
            |_| panic!(),
            move |value| log.set(log.get() + value.unwrap()),
        )
    };
    let (_b, _c) = (join(), join());
    drop(a);
    pool.finish(first.get(), Some(7usize), 8, 30_000);
    assert_eq!(total.get(), 14);
    let _cache_hit = join();
    assert_eq!(total.get(), 21);
}

#[test]
fn byte_budget_evicts_the_least_recently_used_and_never_pins_errors() {
    let pool = Pool::<u32>::new(10);
    let fetch = |name: &str, expected: bool, value: Option<u32>, size, ttl| {
        let started = Cell::new(false);
        let _lease = pool.load(
            key(name),
            |id, _| {
                started.set(true);
                pool.finish(id, value, size, ttl);
            },
            |_| panic!(),
            move |v| assert_eq!(v.copied(), value),
        );
        assert_eq!(started.get(), expected);
    };
    fetch("a", true, Some(1), 5, 30_000);
    fetch("b", true, Some(2), 5, 30_000);
    fetch("a", false, Some(1), 5, 30_000);
    fetch("c", true, Some(3), 5, 30_000);
    fetch("a", false, Some(1), 5, 30_000);
    fetch("b", true, Some(4), 5, 30_000);
    for _ in 0..2 {
        fetch("too-large", true, Some(10), 11, 30_000);
        fetch("no-store", true, Some(11), 1, 0);
        fetch("failed", true, None, 1, 30_000);
    }
    pool.clear();
    fetch("b", true, Some(4), 5, 30_000);
}

#[test]
fn only_fresh_explicitly_cacheable_responses_survive_in_memory() {
    assert_eq!(freshness("public, max-age=3600", 0), 300_000);
    assert_eq!(freshness("max-age=20", 11), 9000);
    assert_eq!(freshness("max-age=20", 23), 0);
    for policy in [
        "",
        "max-age=15, no-store",
        "NO-CACHE, max-age=50",
        "private, max-age=30",
        "max-age=bad",
    ] {
        assert_eq!(freshness(policy, 0), 0);
    }
}

#[test]
fn runtime_limits_only_evict_decoded_images_and_keep_subscribers() {
    let pool = Pool::<u8>::new(30);
    let cache = pool.cache();
    let settings = cache.clone();
    assert_eq!(settings.stats().budget, 30);
    let load = |url: &str| pool.load(key(url), |_, _| {}, |_| {}, |_| {});
    let _one = load("a");
    pool.finish(1, Some(1), 10, 60_000);
    let _two = load("b");
    pool.finish(2, Some(2), 10, 60_000);
    let _again = load("a");
    settings.set_budget(10);
    assert_eq!((cache.stats().entries, cache.stats().bytes), (1, 10));
    let _hit = pool.load(
        key("a"),
        |_, _| panic!("lost more recent image"),
        |_| {},
        |v| assert_eq!(v, Some(&1)),
    );
    let delivered = Rc::new(Cell::new(0));
    let viewed = delivered.clone();
    let _miss = pool.load(
        key("b"),
        |job, _| assert_eq!(job, 5),
        |_| {},
        move |image| viewed.set(*image.unwrap()),
    );
    assert_eq!(cache.stats().pending, 1);
    cache.clear();
    assert_eq!(
        settings.stats(),
        rnkit_image::ImageCacheStats {
            bytes: 0,
            budget: 10,
            entries: 0,
            pending: 1
        }
    );
    cache.set_budget(0);
    pool.finish(5, Some(3), 10, 60_000);
    assert_eq!(delivered.get(), 3);
    assert_eq!(settings.stats().entries, 0);
    assert_eq!(cache.stats().pending, 0);
    settings.set_budget(128);
    let _new = load("c");
    pool.finish(6, Some(4), 127, 60_000);
    assert_eq!(cache.stats().bytes, 127);
}

#[test]
fn clearing_during_fetch_delivers_without_undoing_a_memory_warning() {
    let pool = Pool::new(16);
    let cache = pool.cache();
    let deliveries = Rc::new(Cell::new(0));
    let next = || {
        let seen = deliveries.clone();
        pool.load(
            key("late"),
            |_, _| {},
            |_| {},
            move |value| {
                seen.set(seen.get() + value.copied().unwrap_or(0));
            },
        )
    };
    let _a = next();
    let _b = next();
    cache.clear();
    assert_eq!(cache.stats().pending, 1);
    pool.finish(1, Some(1), 8, 60_000);
    assert_eq!(deliveries.get(), 2);
    assert_eq!(cache.stats().bytes, 0);
    assert_eq!(cache.stats().budget, 16);
    let _c = next();
    pool.finish(3, Some(2), 8, 60_000);
    assert_eq!(cache.stats().bytes, 8);
    assert_eq!(deliveries.get(), 4);
}

#[test]
fn each_bitmap_can_be_released_without_a_reentrant_borrow() {
    struct Bitmap(rnkit_image::ImageCache);
    impl Drop for Bitmap {
        fn drop(&mut self) {
            assert!(self.0.stats().bytes <= 1);
        }
    }
    let pool = Pool::new(1);
    for name in ["a", "b", "c"] {
        let _keep = pool.load(
            key(name),
            |job, _| pool.finish(job, Some(Bitmap(pool.cache())), 1, 10000),
            |_| unreachable!(),
            |value| assert!(value.is_some()),
        );
    }
    pool.clear();
}

#[test]
fn out_of_order_requests_release_both_indexes_on_completion_or_cancellation() {
    let pool = Pool::new(0);
    let seen = Rc::new(Cell::new(0));
    let mut leases = Vec::new();
    for id in 1..=2048u64 {
        let hits = seen.clone();
        leases.push(Some(pool.load(
            key(&id.to_string()),
            |job, _| assert_eq!(job, id),
            move |job| assert_eq!(job, id),
            move |value| {
                assert_eq!(value, Some(&id));
                hits.set(hits.get() + 1);
            },
        )));
    }
    for i in (1..leases.len()).step_by(2) {
        drop(leases[i].take());
    }
    assert_eq!(pool.cache().stats().pending, 1024);
    for id in (1..=2048u64).rev() {
        pool.finish(id, Some(id), 8, 0);
    }
    assert_eq!(pool.cache().stats().pending, 0);
    assert_eq!(seen.get(), 1024);
    let _last = pool.load(key("1"), |job, _| assert_eq!(job, 2049), |_| {}, |_| {});
}

#[test]
fn bundled_images_share_decodes_without_a_network_cache_header() {
    let frame = Frame {
        tint: false,
        width: 64,
        height: 48,
        fit: ImageFit::Cover,
        alt: String::new(),
    };
    let request = frame
        .request(&Source("assets/표지/아침 하늘.png".into(), 0), 2.)
        .unwrap();
    assert!(request.url.starts_with("rnkit-images/"));
    assert_eq!((request.width, request.height), (128, 96));
    for path in [
        "assets/../../secret.png",
        "rnkit-images/a.png",
        "file:///private/a.png",
    ] {
        assert!(frame.request(&Source(path.into(), 0), 1.).is_none());
    }
    let pool = Pool::new(128);
    let job = Cell::new(0);
    let _a = pool.load(
        request.clone(),
        |id, _| job.set(id),
        |_| panic!(),
        |v| assert_eq!(v, Some(&37)),
    );
    pool.finish(job.get(), Some(37), 64, 0);
    assert_eq!(pool.cache().stats().entries, 1);
    let _b = pool.load(
        request.clone(),
        |_, _| panic!("redecoded"),
        |_| panic!(),
        |v| assert_eq!(v, Some(&37)),
    );
    pool.cache().clear();
    assert_eq!(pool.cache().stats().bytes, 0);
    let _c = pool.load(
        request,
        |id, _| job.set(id),
        |_| panic!(),
        |v| assert!(v.is_none()),
    );
    pool.finish(job.get(), None, 0, 0);
    assert_eq!(pool.cache().stats().entries, 0);
}

#[test]
fn resize_preview_is_local_to_the_same_immutable_asset_and_crop() {
    let pool = Pool::default();
    let mut asset = key("lake");
    asset.url = "rnkit-images/lake.png".into();
    let _lease = pool.load(
        asset.clone(),
        |id, _| pool.finish(id, Some(42), 4, 0),
        |_| {},
        |_| {},
    );
    assert!(pool.resize_preview(&asset).is_none());
    asset.width = 81;
    assert_eq!(pool.resize_preview(&asset).as_deref(), Some(&42));
    for other in [
        Request {
            fit: ImageFit::Contain,
            ..asset.clone()
        },
        Request {
            height: 120,
            ..asset.clone()
        },
        Request {
            url: "rnkit-images/tree.png".into(),
            ..asset.clone()
        },
        Request {
            url: "https://example.org/lake.png".into(),
            ..asset.clone()
        },
    ] {
        assert!(pool.resize_preview(&other).is_none());
    }
    pool.cache().clear();
    assert!(pool.resize_preview(&asset).is_none());
}

#[test]
fn a_view_that_waits_hears_once_whether_its_picture_arrived() {
    use rnkit_image::status;
    use std::cell::RefCell;
    let pool = Pool::<u8>::default();
    let heard = Rc::new(RefCell::new(Vec::new()));
    let wait = |name: &'static str| {
        let token = status::token();
        let heard = heard.clone();
        status::wait(token, move |loaded| heard.borrow_mut().push((name, loaded)));
        token
    };
    let asked = |name: &str, watch| Request { watch, ..key(name) };
    let said = || {
        let mut all = heard.take();
        all.sort();
        all
    };
    let job = Rc::new(Cell::new(0));
    let start = |job: &Rc<Cell<u64>>| {
        let job = job.clone();
        move |id: u64, _: &Request| job.set(id)
    };

    // Two views of one picture share its load, and both hear of it.
    let first = pool.load(asked("a", wait("first")), start(&job), |_| {}, |_| {});
    let second = pool.load(
        asked("a", wait("second")),
        |_, _| panic!("one load for one picture"),
        |_| {},
        |_| {},
    );
    assert!(said().is_empty());
    pool.finish(job.get(), Some(7), 100, 60_000);
    assert_eq!(said(), [("first", true), ("second", true)]);

    // A picture that is here already answers at once.
    let cached = pool.load(
        asked("a", wait("cached")),
        |_, _| panic!("no load for a picture that is here"),
        |_| {},
        |_| {},
    );
    assert_eq!(said(), [("cached", true)]);

    // A load that fails.
    let failed = pool.load(asked("b", wait("failed")), start(&job), |_| {}, |_| {});
    pool.finish(job.get(), None, 0, 0);
    assert_eq!(said(), [("failed", false)]);

    // A view that went away hears nothing, and neither does one that asked
    // for nothing.
    let gone = pool.load(asked("c", wait("gone")), start(&job), |_| {}, |_| {});
    let quiet = pool.load(asked("c", 0), |_, _| panic!("shared"), |_| {}, |_| {});
    drop(gone);
    pool.finish(job.get(), Some(1), 100, 60_000);
    assert!(said().is_empty());

    // A view that takes another size drops its load and starts one more
    // for the same number, in either order. It still hears.
    for drop_first in [true, false] {
        let number = wait("resized");
        let old = pool.load(asked("d", number), start(&job), |_| {}, |_| {});
        let wider = |watch| Request {
            width: 160,
            watch,
            ..key("d")
        };
        let new = if drop_first {
            drop(old);
            pool.load(wider(number), start(&job), |_| {}, |_| {})
        } else {
            let new = pool.load(wider(number), start(&job), |_| {}, |_| {});
            drop(old);
            new
        };
        // Other views come and go meanwhile.
        status::token();
        pool.finish(job.get(), None, 0, 0);
        assert_eq!(said(), [("resized", false)]);
        drop(new);
    }

    // A source that no platform can load has failed before any load.
    let frame = Frame {
        width: 40,
        height: 30,
        fit: ImageFit::Cover,
        alt: String::new(),
        tint: false,
    };
    let unusable = Source("ftp://example.test/a".into(), wait("unusable"));
    assert!(frame.request(&unusable, 1.).is_none());
    assert_eq!(said(), [("unusable", false)]);
    drop((first, second, cached, failed, quiet));
}

#[test]
fn an_image_tells_its_handler_in_a_later_turn() {
    use rnkit_view::NativeHook;
    use std::cell::RefCell;
    let told = Rc::new(RefCell::new(Vec::new()));
    let node = {
        let told = told.clone();
        image("https://example.test/later")
            .on_load(move |loaded| told.borrow_mut().push(loaded))
            .into_node()
    };
    let Node::Native {
        create, attributes, ..
    } = node
    else {
        panic!()
    };
    let NativeHook::Bound(source) = &attributes.native[0] else {
        panic!("an image that waits keeps its watch in the hook")
    };
    let hook = source();
    let source = hook.get::<Source>().unwrap();
    assert_ne!(source.1, 0);
    // The same value gives the same hook: one number for one source.
    assert_eq!(attributes.native.len(), 1);
    let pool = Pool::<u8>::default();
    let request = create.get::<Frame>().unwrap().request(source, 1.).unwrap();
    let job = Rc::new(Cell::new(0));
    let started = job.clone();
    let lease = pool.load(request, move |id, _| started.set(id), |_| {}, |_| {});
    pool.finish(job.get(), Some(3), 100, 60_000);
    // The platform can answer while the screen is drawn.
    assert!(told.borrow().is_empty());
    rnkit_dispatch::drain();
    assert_eq!(*told.borrow(), [true]);
    drop(lease);
    // An image that is gone takes its place in the table with it.
    drop(attributes);
    rnkit_dispatch::drain();
    assert_eq!(*told.borrow(), [true]);
}
