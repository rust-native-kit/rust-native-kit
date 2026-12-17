//! Lends this window to the development tools.
use objc2::rc::{Retained, Weak};
use objc2_app_kit::NSView;
use rnkit_core::ViewId;
use rnkit_platform::{
    EventSink,
    screen::{Deliver, Shown, Views, Window, show},
};

#[derive(Default)]
pub(super) struct Tools {
    views: Views<Weak<NSView>>,
    shown: Option<Shown>,
}
impl Tools {
    pub fn created(
        &mut self,
        id: ViewId,
        view: &Retained<NSView>,
        root: &NSView,
        events: &EventSink,
    ) {
        self.views
            .insert(id.generation(), Weak::from_retained(view));
        self.shown.get_or_insert_with(|| {
            let host = Host {
                views: self.views.clone(),
                root: Weak::new(root),
                events: events.clone(),
            };
            show(id.window().number(), host)
        });
    }
    pub fn removed(&self, id: ViewId) {
        self.views.remove(id.generation());
    }
}

struct Host {
    views: Views<Weak<NSView>>,
    root: Weak<NSView>,
    events: EventSink,
}
impl Window for Host {
    fn size(&self) -> [f32; 2] {
        self.root.load().map_or([0.; 2], |root| {
            // SAFETY: The tools ask on the main thread, and the view is retained.
            unsafe { rnkit_swift::screen::size(Retained::as_ptr(&root).cast()) }
        })
    }
    fn frame(&self, view: u64) -> Option<[f32; 4]> {
        let view = self.views.with(view, Weak::load)??;
        // SAFETY: The tools ask on the main thread, and the view is retained.
        unsafe { rnkit_swift::screen::frame(Retained::as_ptr(&view).cast()) }
    }
    fn picture(&self, deliver: Deliver) {
        match self.root.load() {
            // SAFETY: The tools ask on the main thread, and the view is retained.
            Some(root) => unsafe {
                rnkit_swift::screen::picture(Retained::as_ptr(&root).cast(), deliver)
            },
            None => deliver(None),
        }
    }
    fn events(&self) -> EventSink {
        self.events.clone()
    }
}
