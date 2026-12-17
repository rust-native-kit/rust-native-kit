//! System tab and navigation bars around an RNKit root. The app owns the
//! selected key, the page tree and all actions.
use super::{Color, Hook, NativeHook, SizeExt, UIView};
use rnkit_core::{PageState, ViewId};
use rnkit_platform::{EventSink, Registry};
use std::cell::Cell;
use std::{
    ffi::{CString, c_char, c_void},
    rc::Rc,
};

struct Item {
    label: CString,
    symbol: CString,
    title: Option<CString>,
}
impl Item {
    fn new(label: &str, symbol: &str, title: Option<&str>) -> Self {
        let string = |s: &str| CString::new(s).expect("bar label contains NUL");
        Self {
            label: string(label),
            symbol: string(symbol),
            title: title.map(string),
        }
    }
}

/// Apply once to a window's root, using the same tab order as its page deck.
#[derive(Default)]
#[must_use]
pub struct TabBar {
    items: Vec<Item>,
    actions: Vec<(Item, Box<dyn Fn()>)>,
    icons: Vec<NativeHook>,
    tint: Option<Color>,
    leading: bool,
    separate: bool,
    fixed_header: bool,
    appearance: Option<rnkit_layout::ColorScheme>,
}

impl TabBar {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn tab(mut self, label: &str, symbol: &str, title: &str) -> Self {
        self.items.push(Item::new(label, symbol, Some(title)));
        self
    }
    pub fn button(mut self, label: &str, symbol: &str, action: impl Fn() + 'static) -> Self {
        self.actions
            .push((Item::new(label, symbol, None), Box::new(action)));
        self
    }
    pub fn toggle_button(
        mut self,
        label: &str,
        symbol: &str,
        alternate: &str,
        active: impl Fn() -> bool + 'static,
        action: impl Fn() + 'static,
    ) -> Self {
        let index = self.actions.len();
        let icons = [symbol.to_owned(), alternate.to_owned()];
        self.icons.push(NativeHook::bound(active, move |selected| {
            Hook::new(ActionIcon {
                index,
                symbol: icons[usize::from(*selected)].clone(),
            })
        }));
        self.button(label, symbol, action)
    }
    /// Prefer a single-row, leading root title where UIKit supports it.
    pub fn leading_title(mut self, leading: bool) -> Self {
        self.leading = leading;
        self
    }
    /// Use a fixed title row instead of a large title that collapses on scroll.
    pub fn fixed_header(mut self, fixed: bool) -> Self {
        self.fixed_header = fixed;
        self
    }
    /// Give each image action its own system glass background on iOS 26+.
    pub fn separate_buttons(mut self, separate: bool) -> Self {
        self.separate = separate;
        self
    }
    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }
    pub fn appearance(mut self, scheme: rnkit_layout::ColorScheme) -> Self {
        self.appearance = Some(scheme);
        self
    }
    pub fn attach<V: SizeExt>(
        mut self,
        mut pages: V,
        selected: impl Fn() -> usize + 'static,
        select: impl Fn(usize) + 'static,
    ) -> V {
        let initial = selected();
        assert!(initial < self.items.len(), "missing initial tab");
        let wake = rnkit_lifecycle::updater();
        let icons = std::mem::take(&mut self.icons);
        let bar = Rc::new(self);
        let handler = bar.clone();
        let listener = Rc::new(move |index: usize, action: isize| {
            wake.run(|| {
                if action == -1 {
                    select(index);
                } else if let Some((_, press)) = handler.actions.get(action as usize) {
                    press();
                }
            });
        });
        let hooks = &mut pages.attributes().native;
        hooks.push(NativeHook::Once(Hook::new(Install {
            bar,
            initial,
            listener,
        })));
        hooks.push(NativeHook::bound(selected, |index| {
            Hook::new(Selection(*index))
        }));
        hooks.extend(icons);
        pages
    }
}

type Listener = Rc<dyn Fn(usize, isize)>;
thread_local! { static LISTENERS:Registry<Listener> = Registry::default(); }
pub(super) struct Install {
    bar: Rc<TabBar>,
    initial: usize,
    listener: Listener,
}
pub(super) struct Selection(pub usize);
pub(super) struct ActionIcon {
    index: usize,
    symbol: String,
}
pub(super) struct Binding {
    pub next: Cell<Option<rnkit_renderer::PageSwitch>>,
    ptr: *mut c_void,
    token: u64,
    active: Rc<Cell<Option<ViewId>>>,
}

unsafe extern "C" {
    fn rnkit_tabs_create(
        deck: *mut c_void,
        token: u64,
        report: extern "C" fn(u64, usize, isize),
    ) -> *mut c_void;
    fn rnkit_tabs_add(
        ptr: *mut c_void,
        label: *const c_char,
        symbol: *const c_char,
        title: *const c_char,
    );
    fn rnkit_tabs_install(
        ptr: *mut c_void,
        root: *mut c_void,
        initial: usize,
        tint: u32,
        appearance: usize,
        leading: bool,
        separate: bool,
        fixed_header: bool,
    );
    fn rnkit_tabs_icon(ptr: *mut c_void, index: usize, symbol: *const u8, len: usize);
    fn rnkit_tabs_select(ptr: *mut c_void, index: usize);
    fn rnkit_tabs_page(
        ptr: *mut c_void,
        view: *mut c_void,
        tab: usize,
        id: u64,
        previous: u64,
        title: *const u8,
        len: usize,
        back: bool,
        animated: bool,
        covers: bool,
        motion: *const f32,
    );
    fn rnkit_tabs_release(ptr: *mut c_void);
}
extern "C" fn report(token: u64, index: usize, action: isize) {
    if let Some(listener) = LISTENERS.with(|r| r.get(token)) {
        listener(index, action);
    }
}
impl Binding {
    pub fn mount(root: &UIView, deck: &UIView, config: &Install, sink: EventSink) -> Self {
        let active = Rc::new(Cell::new(None::<ViewId>));
        let current = active.clone();
        let action = config.listener.clone();
        let listener: Listener = Rc::new(move |index, code| {
            if code == -2 {
                if let Some(id) = current.get().filter(|id| id.generation() == index as u64) {
                    sink.press(id);
                }
            } else {
                action(index, code);
            }
        });
        let token = LISTENERS.with(|r| r.insert(listener));
        let bar = &config.bar;
        let scheme = match bar.appearance {
            None => 0,
            Some(rnkit_layout::ColorScheme::Light) => 1,
            Some(rnkit_layout::ColorScheme::Dark) => 2,
        };
        // SAFETY: UIKit owns both views on the main thread. Swift retains the deck,
        // copies each C string synchronously and returns one retained container.
        unsafe {
            let ptr = rnkit_tabs_create(std::ptr::from_ref(deck).cast_mut().cast(), token, report);
            for item in bar
                .items
                .iter()
                .chain(bar.actions.iter().map(|(item, _)| item))
            {
                rnkit_tabs_add(
                    ptr,
                    item.label.as_ptr(),
                    item.symbol.as_ptr(),
                    item.title.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                );
            }
            rnkit_tabs_install(
                ptr,
                std::ptr::from_ref(root).cast_mut().cast(),
                config.initial,
                bar.tint.map_or(0, Color::argb),
                scheme,
                bar.leading,
                bar.separate,
                bar.fixed_header,
            );
            Self {
                ptr,
                token,
                active,
                next: Cell::new(None),
            }
        }
    }
    pub fn show(&self, view: &UIView, id: ViewId, state: &PageState) {
        let back = state.previous.is_some() && state.system_back && state.dismissible;
        self.active.set(back.then_some(id));
        let next = self.next.take();
        let motion = next.and_then(|switch| switch.transition.motion());
        let motion = motion.map(|motion| rnkit_swift::page::parts(&motion));
        // SAFETY: The native page is retained by the renderer until unmount.
        // Swift copies the title and retains the page for the navigation transition.
        unsafe {
            rnkit_tabs_page(
                self.ptr,
                std::ptr::from_ref(view).cast_mut().cast(),
                state.tab_index,
                id.generation(),
                state.previous.map_or(0, ViewId::generation),
                state.title.as_ptr(),
                state.title.len(),
                back,
                next.is_some(),
                state.covers,
                motion.as_ref().map_or(std::ptr::null(), |m| m.as_ptr()),
            )
        }
    }
    pub fn update_icon(&self, icon: &ActionIcon) {
        // SAFETY: The active binding owns the container and Swift copies the borrowed bytes.
        unsafe {
            rnkit_tabs_icon(
                self.ptr,
                icon.index,
                icon.symbol.as_ptr(),
                icon.symbol.len(),
            )
        }
    }
    pub fn select(&self, index: usize) {
        // SAFETY: The container remains live until this main-thread binding drops.
        unsafe { rnkit_tabs_select(self.ptr, index) }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        LISTENERS.with(|r| r.remove(self.token));
        // SAFETY: Balance the single retained container, after invalidating callbacks.
        unsafe { rnkit_tabs_release(self.ptr) }
    }
}

/// Use the same UIKit controllers and callback lifetime as a compiled app.
pub(super) fn receive(
    binding: &mut Option<Binding>,
    root: &UIView,
    deck: &UIView,
    id: ViewId,
    msg: &rnkit_platform::bars::Bars,
    sink: EventSink,
) {
    use rnkit_platform::bars::Bars;
    match msg {
        Bars::Install {
            tabs,
            actions,
            initial,
            tint,
            dark,
            fixed_header,
            haptics,
            ..
        } => {
            if !msg.valid() {
                return;
            }
            let mut bar = TabBar::new()
                .leading_title(true)
                .separate_buttons(true)
                .fixed_header(*fixed_header)
                .tint(Color::rgb(tint[0], tint[1], tint[2]));
            if let Some(dark) = dark {
                bar = bar.appearance(if *dark {
                    rnkit_layout::ColorScheme::Dark
                } else {
                    rnkit_layout::ColorScheme::Light
                });
            }
            for (label, symbol, title) in tabs {
                bar = bar.tab(label, symbol, title);
            }
            for (label, symbol) in actions {
                bar = bar.button(label, symbol, || {});
            }
            let events = sink.clone();
            let feedback = *haptics;
            let listener = Rc::new(move |index: usize, action: isize| {
                if feedback {
                    super::press_feedback(action < 0);
                }
                events.bar(id, index, usize::try_from(action).ok());
            });
            *binding = Some(Binding::mount(
                root,
                deck,
                &Install {
                    bar: Rc::new(bar),
                    initial: *initial,
                    listener,
                },
                sink,
            ));
        }
        Bars::Select(index) => {
            if let Some(bar) = binding {
                bar.select(*index)
            }
        }
        Bars::Icon(index, symbol) => {
            if let Some(bar) = binding {
                bar.update_icon(&ActionIcon {
                    index: *index,
                    symbol: symbol.clone(),
                })
            }
        }
    }
}
