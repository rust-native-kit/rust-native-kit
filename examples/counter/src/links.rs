//! One opt-in address space, with two independently retained tabs.
//! The host decides where external links come from.
use rust_native::prelude::*;

const ENTRY: &str = "/diary/42";
const PHOTO: &str = "/diary/42/봄";

#[screen]
fn diary() -> impl View {
    let draft = state(String::new);
    let nav = navigation();
    col! {
        text("Diary list"),
        text_field().value(draft).placeholder("Draft").width(230),
        button("Open entry").on_press(move || nav.push(entry()).path(ENTRY).title("Entry")),
    }
    .gap(12)
}

#[screen]
fn entry() -> impl View {
    let nav = navigation();
    let back = nav.clone();
    col! {
        text("Entry 42"),
        button("See photo").on_press(move || nav.push(photo()).path(PHOTO).title("Spring")),
        button("Close entry").on_press(move || back.back()),
    }
    .gap(12)
}

#[screen]
fn photo() -> impl View {
    let nav = navigation();
    col! {
        text("봄 산책"),
        button("Close photo").on_press(move || nav.back()),
    }
    .gap(12)
}

#[screen]
fn chat() -> impl View {
    text("Chat list")
}

#[screen]
pub fn links(connect: Box<dyn FnOnce(TabsHandle<u8>)>) -> impl View {
    let pages = tabs()
        .tab_at(0, "/diary", diary())
        .tab_at(1, "/chat", chat())
        .on_link(|path| match path {
            ENTRY => Some(route(0).page(ENTRY, entry()).title("Entry")),
            PHOTO => Some(
                route(0)
                    .page(ENTRY, entry())
                    .title("Entry")
                    .page(PHOTO, photo())
                    .title("Spring"),
            ),
            _ => None,
        });
    let menu = pages.handle();
    connect(menu);
    col! {
        row! {
            button("Diary").on_press(move || menu.select(0)),
            button("Chat").on_press(move || menu.select(1)),
        }.gap(12),
        pages,
        button("Open shared link").on_press(move || { menu.open_path(PHOTO); }),
    }
    .gap(18)
    .padding(16)
}
