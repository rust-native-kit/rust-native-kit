//! A XamlRoot has one native ContentDialog. Nested pickers swap content in
//! that dialog, retaining each previous control tree for the return trip.
use crate::Local;
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::Controls::{ContentDialog, Grid, Panel},
    Windows::Foundation::PropertyValue,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use windows_core::{EventRevoker, HSTRING, Interface, Result};

#[derive(Clone)]
pub(crate) struct Page {
    pub grid: Grid,
    pub(super) _outside: Rc<crate::outside::OutsideTap>,
    pub title: RefCell<HSTRING>,
    pub dismissible: bool,
    pub id: u64,
}

#[derive(Default)]
struct State {
    active: Cell<Option<(u64, bool)>>,
    closing: Cell<Option<u64>>,
    shown: Cell<bool>,
}

fn show(dialog: &ContentDialog, state: &State) -> Result<()> {
    if state.active.get().is_some() && !state.shown.get() {
        let _operation = dialog.ShowAsync()?;
        state.shown.set(true);
    }
    Ok(())
}

pub(crate) struct Dialogs {
    dialog: ContentDialog,
    state: Rc<State>,
    pages: Vec<Page>,
    _closing: EventRevoker,
    _closed: EventRevoker,
    _loaded: Option<EventRevoker>,
}

impl Dialogs {
    pub fn new(root: &Panel, pressed: Rc<dyn Fn(u64)>) -> Result<Self> {
        let dialog = ContentDialog::new()?;
        let state = Rc::new(State::default());
        let held = Local::new(state.clone());
        let closing = dialog.Closing(move |_, args| {
            if let Some(state) = held.try_get()
                && let Some((id, enabled)) = state.active.get()
            {
                if enabled {
                    state.closing.set(Some(id));
                } else if let Some(args) = args.as_ref() {
                    let _ = args.SetCancel(true);
                }
            }
        })?;
        let held = Local::new((state.clone(), pressed));
        let closed = dialog.Closed(move |sender, _| {
            if let Some(c) = held.try_get() {
                c.0.shown.set(false);
                let from = c.0.closing.take();
                if let Some(id) = from
                    && c.0.active.get().is_some_and(|(top, _)| top == id)
                {
                    (c.1)(id);
                } else if let Some(sender) = sender.as_ref() {
                    let _ = show(sender, &c.0);
                }
            }
        })?;
        let loaded = if root.IsLoaded()? {
            dialog.SetXamlRoot(&root.XamlRoot()?)?;
            None
        } else {
            let held = Local::new((state.clone(), dialog.downgrade()?));
            Some(root.Loaded(move |sender, _| {
                if let Some(c) = held.try_get()
                    && let Some(dialog) = c.1.upgrade()
                    && let Some(sender) = sender.as_ref()
                    && let Ok(xaml) = sender.cast::<Panel>().and_then(|p| p.XamlRoot())
                    && dialog.SetXamlRoot(&xaml).is_ok()
                {
                    let _ = show(&dialog, &c.0);
                }
            })?)
        };
        Ok(Self {
            dialog,
            state,
            pages: Vec::new(),
            _closing: closing,
            _closed: closed,
            _loaded: loaded,
        })
    }
    pub fn push(&mut self, page: &Page) -> Result<()> {
        self.pages.push(page.clone());
        self.refresh()
    }
    pub fn pop(&mut self, id: u64) -> Result<()> {
        if self.pages.last().is_some_and(|page| page.id == id) {
            self.pages.pop();
            self.refresh()?;
        }
        Ok(())
    }
    fn refresh(&self) -> Result<()> {
        let Some(top) = self.pages.last() else {
            self.state.active.set(None);
            if self.state.shown.get() {
                self.dialog.Hide()?;
            }
            self.dialog
                .SetContent(None::<&windows_core::IInspectable>)?;
            return Ok(());
        };
        self.state.active.set(Some((top.id, top.dismissible)));
        self.dialog
            .SetTitle(&PropertyValue::CreateString(&top.title.borrow())?)?;
        self.dialog.SetContent(&top.grid)?;
        if self.dialog.XamlRoot().is_ok() {
            show(&self.dialog, &self.state)?;
        }
        Ok(())
    }
}
impl Drop for Dialogs {
    fn drop(&mut self) {
        self.state.active.set(None);
        if self.state.shown.get() {
            let _ = self.dialog.Hide();
        }
    }
}
