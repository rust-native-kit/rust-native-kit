//! The camera is read from MapKit at teardown. The session stores no views.
use objc2::{MainThreadOnly, rc::Retained, runtime::ProtocolObject};
use objc2_core_location::CLLocationCoordinate2D as Coordinate;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use objc2_map_kit::{
    MKAnnotation, MKCoordinateRegion as Region, MKCoordinateSpan, MKMapView, MKPointAnnotation,
};
use rust_native::{ReloadGuard, macos::native_with_cleanup, prelude::*};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

fn region(latitude: f64, longitude: f64, span: f64) -> Region {
    Region {
        center: Coordinate {
            latitude,
            longitude,
        },
        span: MKCoordinateSpan {
            latitudeDelta: span * 0.4,
            longitudeDelta: span,
        },
    }
}

struct Document {
    camera: Cell<Region>,
    pin: Cell<Option<Coordinate>>,
    mounts: Cell<u32>,
}

struct Mount {
    map: Retained<MKMapView>,
    doc: Rc<Document>,
    tool: Cell<u32>,
    drag: RefCell<Option<(Region, ReloadGuard)>>,
    input: NativeProp<u32>,
}

thread_local! {
    static ACTIVE: RefCell<Weak<Mount>> = const { RefCell::new(Weak::new()) };
    // Start counting after the startup screen hands off to the VM.
    static CLEANUPS: Cell<Option<u32>> = const { Cell::new(None) };
}

impl Mount {
    fn add_pin(&self, point: Coordinate) {
        // SAFETY: The UI thread owns the map and the annotation. The point
        // comes from one of the two fixed test regions.
        unsafe {
            let pin = MKPointAnnotation::new();
            pin.setCoordinate(point);
            self.map.addAnnotation(ProtocolObject::from_ref(&*pin));
        }
    }

    fn pin(&self) -> Option<Coordinate> {
        // SAFETY: This map contains only our point annotation.
        unsafe {
            let pins = self.map.annotations();
            assert!(pins.count() <= 1);
            pins.firstObject().map(|pin| pin.coordinate())
        }
    }
}

pub fn panel(input: NativeProp<u32>, owner: String) -> Native {
    let value = input.clone();
    native_with_cleanup(move |mtm| {
        let doc = input.session(&owner, || Document {
            camera: Cell::new(region(37.57, 126.98, 0.2)),
            pin: Cell::new(None),
            mounts: Cell::default(),
        });
        doc.mounts.set(doc.mounts.get() + 1);
        let frame = NSRect::new(NSPoint::new(0., 0.), NSSize::new(320., 192.));
        // SAFETY: A main-thread AppKit view with a finite, nonzero frame.
        let map = unsafe { MKMapView::initWithFrame(MKMapView::alloc(mtm), frame) };
        let mount = Rc::new(Mount {
            doc,
            map: map.clone(),
            tool: Cell::default(),
            drag: RefCell::default(),
            input: input.clone(),
        });
        // SAFETY: A fixed region or the last region returned by MapKit.
        unsafe { map.setRegion_animated(mount.doc.camera.get(), false) };
        if let Some(point) = mount.doc.pin.get() {
            mount.add_pin(point);
        }
        let old = ACTIVE.replace(Rc::downgrade(&mount));
        assert!(old.upgrade().is_none(), "previous mount still alive");
        (map, move || {
            // SAFETY: The renderer still holds the view on the UI thread.
            mount.doc.camera.set(unsafe { mount.map.region() });
            mount.doc.pin.set(mount.pin());
            CLEANUPS.set(CLEANUPS.get().map(|n| n + 1));
        })
    })
    .bind_native(
        move || value.get(),
        |_: &MKMapView, tool| {
            ACTIVE.with_borrow(Weak::upgrade).unwrap().tool.set(*tool);
        },
    )
}

pub fn inspect(command: u8) -> String {
    let cleanups = CLEANUPS.get().unwrap_or_default();
    CLEANUPS.set(Some(cleanups));
    let mount = ACTIVE.with_borrow(Weak::upgrade).unwrap();
    let map = &mount.map;
    assert!(map.window().is_some());
    // SAFETY: All commands run on the host UI thread and use valid regions.
    let current = unsafe {
        match command {
            1 => {
                mount
                    .drag
                    .replace(Some((map.region(), mount.input.hold_reload())));
                map.setRegion_animated(region(35.16, 129.06, 0.04), false);
            }
            2 => {
                mount.add_pin(map.centerCoordinate());
                mount.drag.take();
            }
            3 => {
                let (before, _guard) = mount.drag.take().unwrap();
                map.setRegion_animated(before, false);
            }
            _ => {}
        }
        map.region()
    };
    let point = current.center;
    let pin = mount.pin().map_or_else(
        || "none".into(),
        |pin| format!("{:.2},{:.2}", pin.latitude, pin.longitude),
    );
    format!(
        "{:.2},{:.2}/{:.3} pin={} tool={} mounts={} cleanups={}",
        point.latitude,
        point.longitude,
        current.span.longitudeDelta,
        pin,
        mount.tool.get(),
        mount.doc.mounts.get(),
        cleanups
    )
}
