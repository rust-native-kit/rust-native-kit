use rust_native::prelude::*;

mod shares;
pub use shares::shares;
mod dialogs;
pub use dialogs::dialogs;
mod ink;
pub use ink::ink;
mod orbit;
pub use orbit::orbit;
mod links;
pub use links::links;
mod chapters;
pub use chapters::chapters;
mod tints;
pub use tints::tints;
mod adaptive;
pub use adaptive::adaptive;
mod regions;
pub use regions::regions;
mod motion;
pub use motion::motion;
mod dock;
pub use dock::dock;
mod reveal;
pub use reveal::reveal;
mod focus;
pub use focus::focus;
mod profile;
pub use profile::profile;
mod covers;
pub use covers::covers;
mod swatches;
pub use swatches::swatches;
mod spacing;
pub use spacing::spacing;
mod work;
pub use work::work;
mod reading;
pub use reading::reading;
mod inbox;
mod photo_source;
pub use inbox::inbox;
pub use photo_source::photo_urls;
mod lookup;
pub use lookup::lookup;
mod notes;
pub use notes::notes;
mod level;
pub use level::levels;
mod grid;
pub use grid::{calendar_grid, gallery};
mod press;
pub use press::{press_list, pressing};
mod scroll;
pub use scroll::scrolling;
mod overlay;
mod platform;
pub use overlay::layers;

const GAP: u16 = 12;
const ACTION_SIZE: u16 = 48;
const ACCENT: Color = Color::rgb(47, 85, 230);

fn action(title: &str, accent: bool) -> Button {
    let control = button(title).min_width(ACTION_SIZE).min_height(ACTION_SIZE);
    if accent {
        control
            .background(ACCENT)
            .foreground(Color::WHITE)
            .radius(14)
    } else {
        control
    }
}

#[component]
fn counter(accent: bool) -> impl View {
    let count = state(|| 0);
    row! {
        action("−", accent).on_press(move || count.dec()),
        text(move || count.get().to_string()).min_width(36),
        action("+", accent).on_press(move || count.inc()),
    }
    .gap(GAP)
}

#[screen]
pub fn home() -> impl View {
    col! { counter(false), counter(false), counter(true) }
        .gap(GAP)
        .padding(4)
}

/// A switch of the platform itself in a screen of the kit. Turning it writes
/// state, which the label shows. The button writes the same state, which the
/// switch follows.
#[screen]
pub fn switches() -> impl View {
    let on = state(|| false);
    let label = text(move || if on.get() { "On" } else { "Off" }).min_width(36);
    col! {
        row! { platform::mark(label), platform::toggle(
            NativeProp::new("power", move || on.get()),
            NativeEvent::new(move |next| on.set(next)),
        ) }.gap(GAP),
        button("Reset")
            .on_press(move || on.set(false))
            .min_height(ACTION_SIZE),
    }
    .gap(GAP)
}

/// The first field mirrors committed text. Its return action increments
/// the same counter as +. The second field only accepts ASCII digits.
#[screen]
pub fn fields() -> impl View {
    let draft = state(String::new);
    let code = state(String::new);
    let count = state(|| 0);
    col! {
        text_field().placeholder("메시지").value(draft).min_width(220).min_height(ACTION_SIZE)
            .on_submit(move |_| count.inc()),
        text(move || draft.get()).min_height(22),
        text_field().placeholder("숫자만").value(code).min_width(220).min_height(ACTION_SIZE)
            .on_change(move |next| {
                if next.chars().all(|c| c.is_ascii_digit()) { code.set(next); }
            }),
        text(move || code.get()).min_height(22),
        row! {
            action("+",false).on_press(move || count.inc()),
            text(move || count.get().to_string()).min_width(36),
            action("Clear",true).min_width(80).on_press(move || {draft.set(String::new()); code.set(String::new());})
        }.gap(GAP)
    }.gap(GAP)
}

/// A bounded text viewport and a live editor in the same Rust screen.
#[screen]
pub fn history() -> impl View {
    use std::cell::Cell;
    let draft = state(String::new);
    let chat = list((1_000_000..1_100_000u64).map(|id| (id, false)))
        .key(|m| m.0)
        .render(|m| {
            format!(
                "{} · {}",
                m.0,
                if m.1 {
                    "수정된 메시지"
                } else {
                    "메시지"
                }
            )
        })
        .preserve_scroll_position(true)
        .follow_end(Follow::WhenAtEnd);
    let first = Cell::new(1_000_000);
    let next = Cell::new(1_100_000);
    let older = chat.handle();
    let append = chat.handle();
    let edit = chat.handle();
    let grow = chat.handle();
    let end = chat.handle();
    col!{
        chat,
        row!{
            action("Older",false).on_press(move ||{
                let id=first.get();
                if id>=100 {older.prepend((id-100..id).map(|i|(i,false))).unwrap();first.set(id-100);}
            }),
            action("Grow",false).on_press(move ||grow.set_height(1_000_000,168).unwrap()),
            action("Edit",false).on_press(move ||edit.replace(1_000_002,(1_000_002,true)).unwrap()),
            action("New",false).on_press(move ||{
                append.append([(next.get(),false)]).unwrap();
                next.set(next.get()+1);
            }),
            action("End",true).on_press(move ||end.scroll_to_end()),
        }.gap(4),
        text_field().placeholder("메시지").value(draft).min_width(300).min_height(48),
        text(move || draft.get()).min_height(22)
    }.gap(8)
}

/// Selection belongs to the screen and survives recycling without keeping
/// one state allocation for every message in the history.
#[component]
fn message_card(id: u64, edited: bool, selected: State<Option<u64>>) -> impl View {
    row! {
        col! {
            text(format!("Message {id}")).min_width(152),
            text(if edited {"수정된 메시지"} else {"메시지"})
        }.gap(4),
        button(move || if selected.get() == Some(id) {"Picked"} else {"Pick"})
            .background(ACCENT).foreground(Color::WHITE).radius(14)
            .min_width(84).min_height(ACTION_SIZE)
            .on_press(move || selected.set(Some(id)))
    }
    .gap(GAP)
}

#[screen]
pub fn cards() -> impl View {
    let selected = state(|| None);
    let rows = list((1_000_000..1_100_000u64).map(|id| (id, false)))
        .key(|m| m.0)
        .row_height(76)
        .render(move |m| message_card(m.0, m.1, selected))
        .min_height(304);
    let older = rows.handle();
    let edit = rows.handle();
    let end = rows.handle();
    let start = rows.handle();
    let first = std::cell::Cell::new(1_000_000);
    col! {
        rows,
        row!{
            action("Older",false).on_press(move ||{
                let id=first.get();
                if id>=100 {older.prepend((id-100..id).map(|i|(i,false))).unwrap();first.set(id-100);}
            }),
            action("Edit",false).on_press(move ||edit.replace(1_000_001,(1_000_001,true)).unwrap()),
            action("End",false).on_press(move ||end.scroll_to_end()),
            action("Back",false).on_press(move ||start.scroll_to_key(1_000_000).unwrap()),
            action("Clear",false).on_press(move ||selected.set(None)),
        }.gap(4),
        text(move || selected.get().map_or_else(||"Choose a message".to_owned(), |id|format!("Selected {id}"))).min_height(24)
    }.gap(GAP)
}

/// Adjacent rows deliberately share an asset. The first image can be
/// changed while it is in flight without replacing its native control.
#[screen]
pub fn photos(urls: Vec<String>) -> impl View {
    use std::rc::Rc;
    let urls: Rc<[String]> = urls.into();
    assert!(urls.len() >= 4);
    let swapped = state(|| false);
    let selected = state(|| None::<u64>);
    let feed = list(0..100_000u64)
        .key(|id| *id)
        .row_height(84)
        .render(move |&id| {
            let urls = urls.clone();
            let thumb = image(move || {
                let i = if id == 0 && swapped.get() {
                    3
                } else {
                    (id / 2) as usize % urls.len()
                };
                urls[i].clone()
            })
            .dimensions(84, 64)
            .alt(format!("Photo {id}"));
            row! {
                thumb,
                col! {
                    text(format!("Photo {id}")).min_width(108),
                    text(move ||if selected.get()==Some(id){"Selected"}else{"Album"})
                }.gap(4),
                action("Pick",true).min_width(64).on_press(move||selected.set(Some(id)))
            }
            .gap(10)
        })
        .min_height(336);
    let middle = feed.handle();
    let end = feed.handle();
    let back = feed.handle();
    col!{
        feed,
        row!{
            action("Swap",false).on_press(move||swapped.set(!swapped.get())),
            action("Mid",false).on_press(move||middle.scroll_to_key(50_000).unwrap()),
            action("End",false).on_press(move||end.scroll_to_end()),
            action("Back",false).on_press(move||back.scroll_to_start())
        }.gap(8),
        text(move||selected.get().map_or_else(||"100,000 photos".to_owned(),|id|format!("Selected {id}"))).min_height(22)
    }.gap(10)
}
