//! Integrate a fixed-step session in a Rust Native Kit screen. The view owns
//! the clock and stops when unmounted. No global registry or polling worker.
use crate::{Game, Input, Session};
use rust_native::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

/// Called once per mounted screen. Return false to stop requesting frames.
pub fn frame_clock(frame: impl FnMut(Instant) -> bool + 'static) {
    let handle = Rc::new(Cell::new(None::<Timer>));
    let next = handle.clone();
    let f = RefCell::new(frame);
    let alarm = timer(move || {
        let now = Instant::now();
        if f.borrow_mut()(now)
            && let Some(a) = next.get()
        {
            let ms = now.elapsed().as_millis().min(15) as u32;
            a.start(16 - ms);
        }
    });
    handle.set(Some(alarm));
    on_appear(move || alarm.start(1));
}

/// A lightweight 2D canvas adapter for a native screen. Draw receives logical
/// coordinates. Publish score changes in the tick callback, outside drawing.
pub fn canvas_game<G: Game>(
    game: G,
    size: (u16, u16),
    description: &str,
    input: impl Fn(PointerEvent, &mut Input) + 'static,
    draw: impl Fn(&G, &mut Drawing) + 'static,
    changed: impl Fn(&G) + 'static,
) -> impl View {
    let session = Rc::new(RefCell::new(Session::new(game)));
    let commands = Rc::new(Cell::new(Input::default()));
    let tick = state(|| 0u64);
    let mut last = None;
    let active = session.clone();
    let queued = commands.clone();
    frame_clock(move |now| {
        let dt = now.duration_since(last.replace(now).unwrap_or(now));
        let mut i = queued.get();
        let mut s = active.borrow_mut();
        let n = s.advance(dt, i);
        i.action = false;
        i.secondary = false;
        i.reset = false;
        queued.set(i);
        if n > 0 {
            tick.set(s.ticks);
            changed(&s.game);
        }
        true
    });
    canvas()
        .dimensions(size.0, size.1)
        .alt(description.to_owned())
        .draw(move |ctx| {
            let _ = tick.get();
            draw(&session.borrow().game, ctx);
        })
        .on_pointer(move |e| {
            let mut i = commands.get();
            input(e, &mut i);
            if e.phase == PointerPhase::Cancel {
                i = Input::default();
            }
            commands.set(i);
        })
}
