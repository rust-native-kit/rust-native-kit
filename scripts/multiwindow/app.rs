//! A new project can use this as src/lib.rs without editing the host.
use rust_native::prelude::*;
use std::{cell::Cell, rc::Rc};

#[screen]
fn detail() -> impl View {
    let nav = navigation();
    col! {
        text("Entry details"),
        button("Back to book").on_press(move || nav.back()),
    }
    .gap(12)
}

#[screen]
fn book(sequence: Rc<Cell<u32>>) -> impl View {
    let count = state(|| 0u32);
    let draft = state(String::new);
    let message = state(|| "Ready");
    let latest = state(|| None::<WindowHandle>);
    let nav = navigation();
    col! {
        text(move || format!("Pages {}", count.get())),
        text_field().value(draft).placeholder("New draft").width(180),
        button("Add page").on_press(move || count.inc()),
        button("Read entry").on_press(move || nav.push(detail())),
        button("New window").on_press(move || {
            let number = sequence.get() + 1;
            let next = navigation_stack(book(sequence.clone()));
            match open_window(next).title(format!("Book {number}")).size(440, 360).send() {
                Ok(handle) => {
                    sequence.set(number);
                    latest.set(Some(handle));
                    message.set("Window opened");
                }
                Err(WindowError::Unsupported) => message.set("Single window"),
                Err(_) => message.set("Window unavailable"),
            }
        }),
        row! {
            button("Show latest").on_press(move || {
                let found = latest.get().is_some_and(|item| item.focus());
                message.set(if found { "Activated" } else { "Already closed" });
            }),
            button("Close latest").on_press(move || {
                let found = latest.get().is_some_and(|item| item.close());
                message.set(if found { "Close requested" } else { "Already closed" });
            }),
        }.gap(10),
        text(move || message.get()),
    }
    .gap(7)
    .padding(10)
}

pub fn app() -> impl View {
    navigation_stack(book(Rc::new(Cell::new(0))))
}
