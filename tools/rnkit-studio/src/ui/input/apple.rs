use super::super::keymap::CMD;
use super::*;
use objc2_app_kit::{NSEventMask as Mask, NSEventModifierFlags, NSEventType as Kind, NSView};
use rust_native::macos::{WindowEvent, WindowEvents, watch_window_events};
fn modifiers(flags: NSEventModifierFlags) -> u8 {
    let mut m = 0;
    for (flag, id) in [
        (NSEventModifierFlags::Command, CMD),
        (NSEventModifierFlags::Control, CTRL),
        (NSEventModifierFlags::Shift, SHIFT),
        (NSEventModifierFlags::Option, ALT),
    ] {
        if flags.contains(flag) {
            m |= id;
        }
    }
    m
}
fn route_key(ui: Ui, ctx: &WindowEvent<'_>, point: Vec2, mods: u8) -> bool {
    use objc2_app_kit::{NSTextInputClient, NSTextView};
    // Accept Korean and other IME candidates before routing keyboard commands.
    if ctx.window.firstResponder().is_some_and(|r| {
        r.downcast_ref::<NSTextView>()
            .is_some_and(|e| e.hasMarkedText())
    }) {
        return false;
    }
    dispatch_key(
        ui,
        keymap::physical(ctx.event.keyCode()),
        point,
        mods,
        ctx.editing_text(),
        ctx.event.isARepeat(),
        || ctx.text_shortcut(),
    )
}
fn position(ctx: &WindowEvent<'_>, keyboard: bool) -> Vec2 {
    let p = if keyboard {
        ctx.window.mouseLocationOutsideOfEventStream()
    } else {
        ctx.event.locationInWindow()
    };
    let p = ctx.view.convertPoint_fromView(p, None);
    let y = if ctx.view.isFlipped() {
        p.y
    } else {
        ctx.view.bounds().size.height - p.y
    };
    vec2(p.x as f32, y as f32)
}
fn route(ui: Ui, ctx: WindowEvent<'_>, mouse: &Mouse) -> bool {
    let event = ctx.event;
    let kind = event.r#type();
    let mods = modifiers(event.modifierFlags());
    if ui.game.active() {
        if kind == Kind::FlagsChanged {
            let name = match event.keyCode() {
                56 => "Shift",
                60 => "Right Shift",
                _ => return false,
            };
            return ui.game.key(name, mods & SHIFT != 0, false);
        }
        if !matches!(kind, Kind::KeyDown | Kind::KeyUp)
            || ctx.editing_text()
            || (kind == Kind::KeyDown && mods & (CMD | CTRL | ALT) != 0)
        {
            return false;
        }
        return ui.game.key(
            keymap::physical(event.keyCode()),
            kind == Kind::KeyDown,
            kind == Kind::KeyDown && event.isARepeat(),
        );
    }
    if matches!(kind, Kind::KeyDown | Kind::KeyUp)
        && preview_key(
            ui,
            keymap::physical(event.keyCode()),
            mods,
            ctx.editing_text(),
            kind == Kind::KeyDown,
            kind == Kind::KeyDown && event.isARepeat(),
        )
    {
        return true;
    }
    if kind == Kind::FlagsChanged
        && event.keyCode() == 56
        && preview_key(
            ui,
            "Shift",
            mods,
            ctx.editing_text(),
            mods & SHIFT != 0,
            false,
        )
    {
        return true;
    }
    if kind == Kind::KeyUp {
        return false;
    }
    let active = || ui.keys.prompt.with(Option::is_some);
    if kind == Kind::KeyDown {
        let p = position(&ctx, true);
        let consumed = route_key(ui, &ctx, p, mods);
        if active() && mouse.move_preference.get().is_none() {
            mouse
                .move_preference
                .set(Some(ctx.window.acceptsMouseMovedEvents()));
            ctx.window.setAcceptsMouseMovedEvents(true);
        }
        return consumed;
    }
    if ui.keys.popup.get().is_some() {
        return false;
    }
    if kind == Kind::FlagsChanged {
        if active() {
            ui.send(Command::Transform(Input::Modifiers {
                precise: mods & SHIFT != 0,
                invert_snap: mods & CTRL != 0,
            }));
        }
        return false;
    }
    if !active() && kind == Kind::MouseMoved {
        if mouse.capture.get().is_none() && tiles::follows(ui) {
            tiles::hover(ui, position(&ctx, false));
        }
        return false;
    }
    let point = position(&ctx, false);
    let bounds = ctx.view.bounds().size;
    if active() {
        let input = match kind {
            Kind::MouseMoved | Kind::LeftMouseDragged => Some(Input::Cursor(point)),
            Kind::LeftMouseDown => Some(Input::Confirm),
            Kind::RightMouseDown => Some(Input::Cancel),
            _ => None,
        };
        if let Some(event) = input {
            if matches!(event, Input::Confirm | Input::Cancel) {
                ui.keys.prompt.set(None);
            }
            ui.send(Command::Transform(event));
            return true;
        }
        return kind == Kind::ScrollWheel || kind == Kind::Magnify;
    }
    if let Some((nav, previous)) = mouse.capture.get() {
        if matches!(
            kind,
            Kind::OtherMouseUp | Kind::LeftMouseUp | Kind::RightMouseUp
        ) {
            mouse.capture.set(None);
            return true;
        }
        if matches!(
            kind,
            Kind::OtherMouseDragged | Kind::LeftMouseDragged | Kind::RightMouseDragged
        ) {
            if point.is_finite() {
                drag(ui, nav, previous, point);
                mouse.capture.set(Some((nav, point)));
            }
            return true;
        }
    }
    let size = vec2(bounds.width as f32, bounds.height as f32);
    if !ui.snapshot.with(|s| s.screen.contains(size, point)) {
        return false;
    }
    if matches!(kind, Kind::ScrollWheel | Kind::Magnify) {
        let factor = if kind == Kind::Magnify {
            1. + event.magnification() as f32
        } else {
            let k = if event.hasPreciseScrollingDeltas() {
                0.006
            } else {
                0.1
            };
            (event.scrollingDeltaY() as f32 * k).exp()
        };
        if factor.is_finite() && factor != 1. {
            ui.send(Command::ZoomAt(factor.clamp(0.25, 4.), point));
        }
        return true;
    }
    if matches!(
        kind,
        Kind::LeftMouseDown | Kind::OtherMouseDown | Kind::RightMouseDown
    ) {
        if ctx.editing_text() {
            ctx.window.makeFirstResponder(None);
        }
        let button = match kind {
            Kind::LeftMouseDown => MouseButton::Left,
            Kind::RightMouseDown => MouseButton::Right,
            _ if event.buttonNumber() == 2 => MouseButton::Middle,
            _ => return false,
        };
        let nav = navigation(
            ui.keys.profile.get(),
            ui.snapshot.with(|s| s.mode),
            button,
            mods,
        );
        if let Some(nav) = nav {
            mouse.capture.set(Some((nav, point)));
            return true;
        }
        if kind == Kind::LeftMouseDown {
            return apply_before_pick(ui);
        }
    }
    false
}
pub(in super::super) fn bind(view: Surface, ui: Ui) -> Surface {
    let mask = Mask::KeyDown
        | Mask::KeyUp
        | Mask::FlagsChanged
        | Mask::MouseMoved
        | Mask::ScrollWheel
        | Mask::Magnify
        | Mask::OtherMouseDown
        | Mask::OtherMouseUp
        | Mask::OtherMouseDragged
        | Mask::LeftMouseDown
        | Mask::LeftMouseUp
        | Mask::LeftMouseDragged
        | Mask::RightMouseDown
        | Mask::RightMouseUp
        | Mask::RightMouseDragged;
    let watch = Rc::new(RefCell::new(None::<WindowEvents>));
    let release = watch.clone();
    on_dispose(move || {
        release.borrow_mut().take();
    });
    let wake = rust_native::updater();
    let mouse = Rc::new(Mouse::default());
    let reset = mouse.clone();
    let first = Cell::new(true);
    view.with_native(move |v: &NSView| {
        let mouse = mouse.clone();
        let wake = wake.clone();
        let monitor = watch_window_events(v, mask, move |ctx| {
            let kind = ctx.event.r#type();
            if kind == Kind::MouseMoved && mouse.move_preference.get().is_none() {
                return false;
            }
            wake.run(|| route(ui, ctx, &mouse)).unwrap_or(false)
        });
        if monitor.is_none() {
            ui.report("Could not install window shortcuts".into());
        }
        *watch.borrow_mut() = monitor;
    })
    .bind_native(
        move || {
            (
                ui.game.active(),
                ui.snapshot
                    .with(|s| s.form.as_ref().map(|v| (v.id, v.revision))),
            )
        },
        move |v: &NSView, _| {
            if let Some(window) = v.window() {
                if first.replace(false) {
                    window.setInitialFirstResponder(None);
                }
                window.makeFirstResponder(None);
            }
        },
    )
    .bind_native(
        move || ui.keys.prompt.with(Option::is_some) || tiles::follows(ui),
        move |v: &NSView, active| {
            if let Some(window) = v.window() {
                if *active && reset.move_preference.get().is_none() {
                    reset
                        .move_preference
                        .set(Some(window.acceptsMouseMovedEvents()));
                    window.setAcceptsMouseMovedEvents(true);
                } else if !active && let Some(b) = reset.move_preference.take() {
                    window.setAcceptsMouseMovedEvents(b);
                }
            }
        },
    )
}
