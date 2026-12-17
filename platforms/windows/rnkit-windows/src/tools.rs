//! Lends this window to the development tools. They draw the views themselves,
//! because a picture of WinUI arrives only through the compositor.
use crate::host::{VIEWS, WINDOWS, changed, deliver};
use rnkit_platform::{
    Event, EventSink,
    screen::{self, Shown, Window},
};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{Controls::Panel, UIElement, Visibility},
    Windows::Foundation::Rect,
};
use std::{cell::RefCell, collections::HashMap};
use windows_core::Interface;

thread_local! {
    static SHOWN: RefCell<HashMap<u64, Shown>> = RefCell::default();
}
struct Host {
    key: u64,
    root: Panel,
}
impl Window for Host {
    fn size(&self) -> [f32; 2] {
        let side = |value: windows_core::Result<f64>| value.unwrap_or_default() as f32;
        [
            side(self.root.ActualWidth()),
            side(self.root.ActualHeight()),
        ]
    }
    fn frame(&self, id: u64) -> Option<[f32; 4]> {
        VIEWS
            .with(|all| {
                all.read(self.key, |views| {
                    let view = views.view(id)?;
                    if view.Visibility().ok()? != Visibility::Visible {
                        return None;
                    }
                    let whole = Rect {
                        X: 0.,
                        Y: 0.,
                        Width: view.ActualWidth().ok()? as f32,
                        Height: view.ActualHeight().ok()? as f32,
                    };
                    let root = self.root.cast::<UIElement>().ok()?;
                    let at = view.TransformToVisual(&root).ok()?;
                    let rect = at.TransformBounds(whole).ok()?;
                    Some([rect.X, rect.Y, rect.Width, rect.Height])
                })
            })
            .flatten()
    }
    fn events(&self) -> EventSink {
        let key = self.key;
        EventSink::new(move |event| {
            let commands = WINDOWS.with(|windows| match event {
                Event::Press(id) => windows.press(key, id.generation()),
                Event::Adjust(id, value) => windows.adjust(key, id.generation(), value),
                Event::Edit(id, edit) => windows.edit(key, id.generation(), edit),
                _ => None,
            });
            if let Some(commands) = commands {
                changed(deliver(key, commands));
            }
        })
    }
}
pub(super) fn opened(key: u64, root: &Panel) {
    let window = WINDOWS.with(|windows| windows.window(key));
    if let Some(window) = window {
        let root = root.clone();
        let shown = screen::show(window.number(), Host { key, root });
        SHOWN.with_borrow_mut(|all| all.insert(key, shown));
    }
}
pub(super) fn closed(key: u64) {
    let shown = SHOWN.with_borrow_mut(|all| all.remove(&key));
    drop(shown);
}
