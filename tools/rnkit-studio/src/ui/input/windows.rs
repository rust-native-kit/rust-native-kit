//! Local WinUI routes. Keep each root subscription tied to the loaded
//! game panel, and leave native text composition and clipboard input alone.
use super::*;
use rust_native::windows::{
    Local,
    sdk::{
        Microsoft::UI::{
            Input::{InputKeyboardSource, PointerDeviceType},
            Xaml::{
                Controls::TextBox,
                FocusState, FrameworkElement,
                Input::{FocusManager, KeyRoutedEventArgs, PointerRoutedEventArgs},
            },
        },
        Windows::{System::VirtualKey, UI::Core::CoreVirtualKeyStates},
        windows_core::{EventRevoker, Interface, Result as WinResult},
    },
};
use std::rc::Weak;

struct Router {
    view: FrameworkElement,
    ui: Ui,
    updater: Updater,
    events: RefCell<Vec<EventRevoker>>,
    keyboard: RefCell<Vec<EventRevoker>>,
    ime: RefCell<Vec<EventRevoker>>,
    composing: Cell<bool>,
    last: Cell<Option<Vec2>>,
    capture: Cell<Option<(u32, Nav, Vec2)>>,
}

fn modifiers() -> u8 {
    let mut mods = 0;
    for (key, mask) in [
        (VirtualKey::Control, CTRL),
        (VirtualKey::Menu, ALT),
        (VirtualKey::Shift, SHIFT),
    ] {
        if InputKeyboardSource::GetKeyStateForCurrentThread(key)
            .is_ok_and(|state| state.contains(CoreVirtualKeyStates::Down))
        {
            mods |= mask;
        }
    }
    mods
}

fn local(router: &Rc<Router>) -> Local<Weak<Router>> {
    Local::new(Rc::downgrade(router))
}
fn live(weak: &Local<Weak<Router>>) -> Option<Rc<Router>> {
    weak.try_get()?.upgrade().filter(|r| r.updater.is_alive())
}

impl Router {
    fn focused_field(&self) -> Option<TextBox> {
        FocusManager::GetFocusedElementWithRoot(&self.view.XamlRoot().ok()?)
            .ok()?
            .cast()
            .ok()
    }
    fn focus_changed(self: &Rc<Self>) -> WinResult<()> {
        self.ime.take();
        self.composing.set(false);
        let Some(field) = self.focused_field() else {
            return Ok(());
        };
        self.updater
            .run(|| self.ui.sender.with(|h| h.release_keys()));
        let weak = local(self);
        let start = field.TextCompositionStarted(move |_, _| {
            if let Some(r) = live(&weak) {
                r.composing.set(true);
            }
        })?;
        let weak = local(self);
        let end = field.TextCompositionEnded(move |_, _| {
            if let Some(r) = live(&weak) {
                r.composing.set(false);
            }
        })?;
        self.ime.replace(vec![start, end]);
        Ok(())
    }
    fn detach(&self) {
        self.keyboard.take();
        self.ime.take();
        self.composing.set(false);
        self.capture.set(None);
        self.last.set(None);
    }
    fn attach(self: &Rc<Self>) -> WinResult<()> {
        self.detach();
        let root = self.view.XamlRoot()?.Content()?;
        let weak = local(self);
        let down = root.PreviewKeyDown(move |_, args| {
            if let Some(r) = live(&weak)
                && let Some(args) = args.as_ref()
            {
                r.key(args, true);
            }
        })?;
        let weak = local(self);
        let up = root.PreviewKeyUp(move |_, args| {
            if let Some(r) = live(&weak)
                && let Some(args) = args.as_ref()
            {
                r.key(args, false);
            }
        })?;
        let weak = local(self);
        let focus = root.GotFocus(move |_, _| {
            if let Some(r) = live(&weak)
                && let Err(err) = r.focus_changed()
            {
                eprintln!("Studio IME tracking failed ({err})");
            }
        })?;
        self.keyboard.replace(vec![down, up, focus]);
        self.focus_changed()?;
        let _ = self.view.Focus(FocusState::Programmatic);
        Ok(())
    }
    fn key(&self, args: &KeyRoutedEventArgs, pressed: bool) {
        if self.composing.get() || args.Handled().unwrap_or(true) {
            return;
        }
        let Ok(code) = args.Key() else { return };
        let editing = self.focused_field().is_some();
        let mods = modifiers();
        if self.updater.enter(|| self.ui.game.active()).unwrap_or(true) {
            if editing || (pressed && mods & (CTRL | ALT) != 0) {
                return;
            }
            let name = match code {
                VirtualKey::Shift if args.KeyStatus().is_ok_and(|v| v.ScanCode == 54) => {
                    "Right Shift"
                }
                VirtualKey::Shift => "Shift",
                _ => keymap::virtual_key(code.0),
            };
            let repeat = pressed && args.KeyStatus().is_ok_and(|v| v.WasKeyDown);
            if self.updater.run(|| self.ui.game.key(name, pressed, repeat)) == Some(true) {
                let _ = args.SetHandled(true);
            }
            return;
        }
        let preview_name = match code {
            VirtualKey::Shift if args.KeyStatus().is_ok_and(|v| v.ScanCode == 54) => "Right Shift",
            VirtualKey::Shift => "Shift",
            _ => keymap::virtual_key(code.0),
        };
        let repeated = pressed && args.KeyStatus().is_ok_and(|v| v.WasKeyDown);
        if self
            .updater
            .run(|| preview_key(self.ui, preview_name, mods, editing, pressed, repeated))
            == Some(true)
        {
            let _ = args.SetHandled(true);
            return;
        }
        if matches!(
            code,
            VirtualKey::Shift | VirtualKey::Control | VirtualKey::Menu
        ) {
            if !editing
                && self
                    .updater
                    .enter(|| self.ui.keys.prompt.with(Option::is_some))
                    == Some(true)
            {
                self.updater.run(|| {
                    self.ui.send(Command::Transform(Input::Modifiers {
                        precise: mods & SHIFT != 0,
                        invert_snap: mods & CTRL != 0,
                    }))
                });
            }
            return;
        }
        if !pressed {
            return;
        }
        let key = keymap::virtual_key(code.0);
        if key.is_empty() {
            return;
        }
        let point = self.last.get().unwrap_or_else(|| {
            vec2(
                self.view.ActualWidth().unwrap_or(0.) as f32,
                self.view.ActualHeight().unwrap_or(0.) as f32,
            ) * 0.5
        });
        let repeat = args.KeyStatus().is_ok_and(|v| v.WasKeyDown);
        if self
            .updater
            .run(|| dispatch_key(self.ui, key, point, mods, editing, repeat, || false))
            == Some(true)
        {
            let _ = args.SetHandled(true);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Down,
    Move,
    Up,
    Wheel,
    Cancel,
}

impl Router {
    fn pointer(&self, args: &PointerRoutedEventArgs, phase: Phase) -> WinResult<()> {
        if self.updater.run(|| self.ui.game.active()).unwrap_or(true) || args.Handled()? {
            return Ok(());
        }
        let sample = args.GetCurrentPoint(&self.view)?;
        let id = sample.PointerId()?;
        if let Some((held, nav, previous)) = self.capture.get()
            && id == held
        {
            match phase {
                Phase::Move => {
                    let pt = sample.Position()?;
                    let point = vec2(pt.X, pt.Y);
                    if point.is_finite() {
                        self.updater.run(|| drag(self.ui, nav, previous, point));
                        self.capture.set(Some((held, nav, point)));
                        self.last.set(Some(point));
                    }
                }
                Phase::Up | Phase::Cancel => {
                    self.capture.set(None);
                    if phase == Phase::Up {
                        let _ = self.view.ReleasePointerCapture(&args.Pointer()?);
                    }
                }
                _ => {}
            }
            return args.SetHandled(true);
        }
        if matches!(phase, Phase::Cancel | Phase::Up) {
            return Ok(());
        }
        let pt = sample.Position()?;
        let point = vec2(pt.X, pt.Y);
        if !point.is_finite() {
            return Ok(());
        }
        self.last.set(Some(point));
        if phase == Phase::Down {
            let _ = self.view.Focus(FocusState::Pointer);
        }
        let ui = self.ui;
        let modal = self
            .updater
            .enter(|| ui.keys.prompt.with(Option::is_some))
            .unwrap_or(false);
        if phase == Phase::Move {
            if modal {
                self.updater
                    .run(|| ui.send(Command::Transform(Input::Cursor(point))));
                args.SetHandled(true)?;
            } else if !sample.IsInContact()? {
                self.updater.run(|| {
                    if tiles::follows(ui) {
                        tiles::hover(ui, point);
                    }
                });
            }
            return Ok(());
        }
        if !modal {
            let size = vec2(
                self.view.ActualWidth()? as f32,
                self.view.ActualHeight()? as f32,
            );
            if !self
                .updater
                .enter(|| ui.snapshot.with(|s| s.screen.contains(size, point)))
                .unwrap_or(false)
            {
                return args.SetHandled(true);
            }
        }
        let props = sample.Properties()?;
        if phase == Phase::Wheel {
            let delta = props.MouseWheelDelta()? as f32;
            if !modal && delta != 0. {
                let factor = (delta / 1200.).exp().clamp(0.25, 4.);
                self.updater.run(|| ui.send(Command::ZoomAt(factor, point)));
            }
            return args.SetHandled(true);
        }
        let button = if props.IsMiddleButtonPressed()? {
            MouseButton::Middle
        } else if props.IsRightButtonPressed()? {
            MouseButton::Right
        } else if props.IsLeftButtonPressed()? || sample.IsInContact()? {
            MouseButton::Left
        } else {
            return Ok(());
        };
        if modal {
            let event = if matches!(button, MouseButton::Right) {
                Input::Cancel
            } else {
                Input::Confirm
            };
            self.updater.run(|| {
                ui.keys.prompt.set(None);
                ui.send(Command::Transform(event));
            });
            return args.SetHandled(true);
        }
        if matches!(
            sample.PointerDeviceType()?,
            PointerDeviceType::Mouse | PointerDeviceType::Touchpad
        ) && let Some(Some(nav)) = self.updater.enter(|| {
            navigation(
                ui.keys.profile.get(),
                ui.snapshot.with(|s| s.mode),
                button,
                modifiers(),
            )
        }) {
            if self.view.CapturePointer(&args.Pointer()?)? {
                self.capture.set(Some((id, nav, point)));
            }
            return args.SetHandled(true);
        }
        if matches!(button, MouseButton::Left)
            && self.updater.run(|| apply_before_pick(ui)) == Some(true)
        {
            args.SetHandled(true)?;
        }
        Ok(())
    }
}

impl Router {
    fn listen(self: &Rc<Self>) -> WinResult<()> {
        self.view.SetIsTabStop(true)?;
        let mut events = Vec::with_capacity(8);
        let weak = local(self);
        events.push(self.view.Loaded(move |_, _| {
            if let Some(r) = live(&weak)
                && let Err(err) = r.attach()
            {
                r.updater
                    .run(|| r.ui.report(format!("Window shortcuts unavailable ({err})")));
            }
        })?);
        let weak = local(self);
        events.push(self.view.Unloaded(move |_, _| {
            if let Some(r) = live(&weak) {
                r.detach();
            }
        })?);
        macro_rules! on_pointer {
            ($api:ident, $phase:ident) => {{
                let weak = local(self);
                events.push(self.view.$api(move |_, args| {
                    if let Some(r) = live(&weak)
                        && let Some(args) = args.as_ref()
                        && let Err(err) = r.pointer(args, Phase::$phase)
                    {
                        r.capture.set(None);
                        eprintln!("Studio pointer error ({err})");
                    }
                })?);
            }};
        }
        on_pointer!(PointerPressed, Down);
        on_pointer!(PointerMoved, Move);
        on_pointer!(PointerReleased, Up);
        on_pointer!(PointerCanceled, Cancel);
        on_pointer!(PointerCaptureLost, Cancel);
        on_pointer!(PointerWheelChanged, Wheel);
        self.events.replace(events);
        if self.view.IsLoaded()? {
            self.attach()?;
        }
        Ok(())
    }
}

pub(in super::super) fn bind(view: Surface, ui: Ui) -> Surface {
    // Revokers retain their XAML source. The native delegates only hold
    // Weak references back to the owner, released on screen disposal.
    let watch = Rc::new(RefCell::new(None::<Rc<Router>>));
    let release = watch.clone();
    on_dispose(move || {
        release.take();
    });
    let updater = rust_native::updater();
    view.with_native(move |panel: &FrameworkElement| {
        let router = Rc::new(Router {
            view: panel.clone(),
            ui,
            updater: updater.clone(),
            events: RefCell::default(),
            keyboard: RefCell::default(),
            ime: RefCell::default(),
            composing: Cell::new(false),
            last: Cell::new(None),
            capture: Cell::new(None),
        });
        router.listen()?;
        watch.replace(Some(router));
        Ok(())
    })
    .bind_native(
        move || {
            (
                ui.game.active(),
                ui.snapshot
                    .with(|s| s.form.as_ref().map(|v| (v.id, v.revision))),
            )
        },
        move |view: &FrameworkElement, _| {
            if view.IsLoaded()? {
                let _ = view.Focus(FocusState::Programmatic);
            }
            Ok(())
        },
    )
}
