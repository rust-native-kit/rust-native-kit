//! Lends this page to the development tools. `rnkit dev` draws the picture
//! with a script of its own, so the site carries none of that.
use rnkit_core::ViewId;
use rnkit_platform::{
    EventSink,
    screen::{Shown, Views, Window, show},
};
use web_sys::Element;

#[derive(Default)]
pub(super) struct Tools {
    views: Views<Element>,
    shown: Option<Shown>,
}
impl Tools {
    pub fn created(&mut self, id: ViewId, view: &Element, events: &EventSink) {
        self.views.insert(id.generation(), view.clone());
        self.shown.get_or_insert_with(|| {
            let host = Host(self.views.clone(), events.clone());
            show(id.window().number(), host)
        });
    }
    pub fn removed(&self, id: ViewId) {
        self.views.remove(id.generation());
    }
}
struct Host(Views<Element>, EventSink);
impl Window for Host {
    fn size(&self) -> [f32; 2] {
        let page = web_sys::window().and_then(|w| w.document()?.document_element());
        page.map_or([0.; 2], |page| {
            [page.client_width() as f32, page.client_height() as f32]
        })
    }
    fn frame(&self, view: u64) -> Option<[f32; 4]> {
        let rect = self.0.with(view, Element::get_bounding_client_rect)?;
        // An element of a closed tab has no box at all.
        let size = (rect.width(), rect.height());
        (size != (0., 0.)).then_some([
            rect.x() as f32,
            rect.y() as f32,
            size.0 as f32,
            size.1 as f32,
        ])
    }
    fn events(&self) -> EventSink {
        self.1.clone()
    }
}
