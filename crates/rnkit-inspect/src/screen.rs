//! What the screen shows and how a tool uses it. With hot reload the app runs
//! inside an interpreter. It knows its views, and this host knows their place.
use super::{Registry, SESSION, access, trace};
use rnkit_core::{Hook, ViewId};
use rnkit_inspect_protocol::{Call, Fault, Look, Part, Reply, Report, Stage};
use rnkit_platform::{
    Edit,
    screen::{self, Picture},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::Duration,
};

/// The interpreted app of a window.
pub trait Guest {
    fn active(&self) -> bool;
    /// The window that shows the app.
    fn window(&self) -> u64;
    /// Pass a question on and return the answer, both as JSON.
    fn ask(&self, call: &[u8]) -> Option<Vec<u8>>;
    /// The native view behind a view of the app.
    fn native(&self, view: u64) -> Option<ViewId>;
}
struct Turn {
    view: u64,
    at_us: u64,
    duration_us: u64,
}
thread_local! {
    static GUEST: RefCell<Option<Weak<dyn Guest>>> = const { RefCell::new(None) };
    static TURNS: RefCell<std::collections::VecDeque<Turn>> = RefCell::default();
    static SHOT: RefCell<Shot> = const { RefCell::new(Shot::None) };
    static SHOTS: Cell<u64> = const { Cell::new(0) };
}
enum Shot {
    None,
    Waiting(u64, u64),
    Ready(u64, Option<Picture>),
}

pub fn host_guest(guest: &Rc<dyn Guest>) {
    GUEST.set(Some(Rc::downgrade(guest)));
}
pub(super) fn guest() -> Option<Rc<dyn Guest>> {
    GUEST
        .with_borrow(|slot| slot.as_ref().and_then(Weak::upgrade))
        .filter(|guest| guest.active())
}
/// The interpreter has no clock. Its host keeps the time of each input.
pub fn turn(view: u64, started: u64) {
    let now = trace::micros();
    TURNS.with_borrow_mut(|turns| {
        if turns.len() == 256 {
            turns.pop_front();
        }
        turns.push_back(Turn {
            view,
            at_us: started,
            duration_us: now.saturating_sub(started),
        });
    });
}
pub fn now() -> u64 {
    trace::micros()
}

/// Remember a value that the app just wrote to a view.
pub fn look(view: ViewId, change: impl FnOnce(&mut Look)) {
    access(|registry| {
        registry.changes += 1;
        if let Some(item) = registry
            .windows
            .get_mut(&view.window().number())
            .and_then(|tree| tree.nodes.get_mut(&view.generation()))
        {
            change(&mut item.look);
        }
    });
}
/// The screen moved without a new value, as while it scrolls.
pub fn moved() {
    access(|registry| registry.changes += 1);
}

fn fill(window: u64, parts: &mut [Part], native: impl Fn(u64) -> Option<u64>) -> [f32; 2] {
    let Some(host) = screen::find(window) else {
        return [0.; 2];
    };
    for part in parts {
        part.rect = native(part.node.id)
            .and_then(|id| host.frame(id))
            .filter(|rect| rect.iter().all(|value| value.is_finite()))
            .map(|rect| rect.map(|value| (value * 10.).round() / 10.));
    }
    host.size()
}

impl Registry {
    pub(super) fn screen(&self, call: &Call) -> Result<Report, Fault> {
        let p = &call.params;
        let window = p.window.ok_or_else(Fault::invalid)?;
        let tree = self.windows.get(&window).ok_or_else(Fault::stale_window)?;
        let revision = tree.info.revision;
        if p.revision.is_some_and(|r| r != revision) {
            return Err(Fault::stale_tree());
        }
        let after = p.after.unwrap_or(0);
        let mut items = tree.nodes.range(after + 1..);
        let mut parts: Vec<_> = items
            .by_ref()
            .take(p.page())
            .map(|(_, item)| Part {
                node: item.node.clone(),
                rect: None,
                look: item.look.clone(),
                bindings: self.bindings(tree, item, &mut 64),
            })
            .collect();
        let next = items.next().and(parts.last().map(|part| part.node.id));
        let [width, height] = fill(window, &mut parts, Some);
        Ok(Report::Screen {
            window,
            revision,
            width,
            height,
            parts,
            next,
        })
    }
}

fn image(window: u64) -> Result<Report, Fault> {
    let host = screen::find(window).ok_or_else(Fault::stale_window)?;
    let now = trace::micros();
    let stale = Duration::from_secs(3).as_micros() as u64;
    let ready = SHOT.with_borrow_mut(|shot| match shot {
        Shot::Waiting(_, since) if now.saturating_sub(*since) < stale => Err(Fault::pending()),
        // A picture that nobody came back for shows an older screen.
        Shot::Ready(since, picture) if now.saturating_sub(*since) < stale => {
            let picture = picture.take();
            *shot = Shot::None;
            Ok(Some(picture))
        }
        _ => Ok(None),
    })?;
    let picture = match ready {
        Some(picture) => picture,
        None => {
            let id = SHOTS.get() + 1;
            SHOTS.set(id);
            SHOT.set(Shot::Waiting(id, now));
            host.picture(Box::new(move |picture| {
                SHOT.with_borrow_mut(|shot| {
                    if matches!(shot, Shot::Waiting(other, _) if *other == id) {
                        *shot = Shot::Ready(trace::micros(), picture);
                    }
                });
            }));
            match SHOT.replace(Shot::None) {
                Shot::Ready(_, picture) => picture,
                waiting => {
                    SHOT.set(waiting);
                    return Err(Fault::pending());
                }
            }
        }
    };
    let picture = picture.ok_or_else(Fault::no_image)?;
    Ok(Report::Image {
        window,
        format: picture.format.into(),
        data: base64(&picture.bytes),
    })
}
fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk
            .iter()
            .enumerate()
            .fold(0u32, |word, (i, &b)| word | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(SET[(word >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A press, an edit or a new value, delivered like one from the platform.
/// No registry borrow is held here, because the app runs inside this call.
fn act(call: &Call, host: u64, target: ViewId) -> Result<Report, Fault> {
    let events = screen::find(host).ok_or_else(Fault::stale_window)?.events();
    let p = &call.params;
    Ok(match call.method.as_str() {
        "input.press" => {
            events.press(target);
            Report::Pressed {}
        }
        "input.adjust" => {
            events.adjust(target, p.value.unwrap_or_default());
            Report::Adjusted {}
        }
        _ => {
            events.edit(target, Edit::Commit(p.text.clone().unwrap_or_default()));
            Report::Edited {}
        }
    })
}

/// Methods that need this host and not only the tree of the app.
pub(super) fn answer(call: &Call) -> Option<Result<Report, Fault>> {
    // Connections belong to the native host even during a screen VM reload.
    if call.method == "network.since" {
        return None;
    }
    let image_of = call.method == "screen.image";
    let input = call.method.starts_with("input.");
    let guest = guest();
    if !image_of && !input && guest.is_none() {
        return None;
    }
    let stale = SESSION.with_borrow(|r| call.params.run.as_deref() != Some(r.run.as_str()));
    if stale {
        return Some(Err(Fault::stale_run()));
    }
    let window = call.params.window.unwrap_or_default();
    let host = guest.as_ref().map_or(window, |guest| guest.window());
    if image_of {
        return Some(image(host));
    }
    let Some(guest) = guest else {
        let id = SESSION.with_borrow(|r| {
            let tree = r.windows.get(&window).ok_or_else(Fault::stale_window)?;
            let item = tree.nodes.get(&call.params.view.unwrap_or_default());
            item.and_then(|item| item.id).ok_or_else(Fault::stale_view)
        });
        return Some(id.and_then(|id| act(call, host, id)));
    };
    if input {
        let id = guest.native(call.params.view.unwrap_or_default());
        return Some(
            id.ok_or_else(Fault::stale_view)
                .and_then(|id| act(call, host, id)),
        );
    }
    Some(forward(call, &*guest, host))
}
fn forward(call: &Call, guest: &dyn Guest, host: u64) -> Result<Report, Fault> {
    let body = serde_json::to_vec(call).map_err(|_| Fault::invalid())?;
    let reply = guest
        .ask(&body)
        .and_then(|body| serde_json::from_slice::<Reply>(&body).ok())
        .ok_or_else(|| Fault::new(-32010, "HOST_BUSY"))?;
    let mut report = match (reply.result, reply.error) {
        (Some(report), _) => report,
        (_, error) => return Err(error.unwrap_or_else(Fault::invalid)),
    };
    let native = |id| guest.native(id);
    match &mut report {
        Report::Screen {
            parts,
            width,
            height,
            ..
        } => {
            [*width, *height] = fill(host, parts, |id| Some(native(id)?.generation()));
            for part in parts {
                part.node.native = class(host, native(part.node.id));
            }
        }
        Report::Tree { nodes, .. } => {
            for node in nodes {
                node.native = class(host, native(node.id));
            }
        }
        Report::View { node, .. } => node.native = class(host, native(node.id)),
        Report::Windows { windows, .. } => {
            let here = SESSION.with_borrow(|r| r.changes);
            for window in windows {
                window.changes += here;
            }
        }
        Report::Trace { events, .. } => TURNS.with_borrow(|turns| {
            // Both lists hold the same inputs in the same order.
            let mut left = turns.iter().rev();
            for i in (0..events.len()).rev() {
                if events[i].stage != Stage::Input {
                    continue;
                }
                let found = left.find(|turn| Some(turn.view) == events[i].view);
                if let Some(turn) = found {
                    let action = events[i].action;
                    events[i].duration_us = Some(turn.duration_us);
                    for event in events.iter_mut().filter(|event| event.action == action) {
                        event.at_us = turn.at_us;
                    }
                }
            }
        }),
        _ => {}
    }
    Ok(report)
}
fn class(window: u64, view: Option<ViewId>) -> Option<String> {
    SESSION.with_borrow(|r| {
        let tree = r.windows.get(&window)?;
        tree.nodes.get(&view?.generation())?.node.native.clone()
    })
}

/// The other side of [`Guest::ask`]: answer a question of the host.
pub fn answer_host(body: &[u8]) -> Vec<u8> {
    let reply = match Call::decode(body) {
        Ok(call) => {
            let result = SESSION.with_borrow_mut(|registry| registry.query(&call, ""));
            call.answer(result)
        }
        Err(error) => Reply::failed(None, error),
    };
    reply.encode().into_bytes()
}
/// The app was replaced, so every view that a tool remembers is gone.
pub fn replaced() {
    access(|registry| registry.run.clear());
    TURNS.with_borrow_mut(std::collections::VecDeque::clear);
}

/// Copy what a configuration says about the appearance of a view.
pub fn configured(view: ViewId, hook: &Hook) {
    if let Some(info) = hook.get::<rnkit_core::Accessibility>() {
        look(view, |look| {
            look.label = info.label.clone();
            look.test_id = info.identifier.clone();
        });
    }
}
