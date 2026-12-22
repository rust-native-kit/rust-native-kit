//! Swift and Kotlin take the same JSON requests and give the same answers.
//! An answer has the number of its request, and zero is a purchase that
//! nobody asked for.
use crate::{Order, Outcome, Product, Purchase, StoreError, platform::send};
use rust_native::Callback;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};
use tokio::sync::oneshot;

#[derive(Serialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
enum Request {
    Products { ids: Vec<String> },
    Purchase { order: Order },
    Purchases,
    Restore,
    Finish { purchase: Purchase, consume: bool },
    Listen,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Response<T> {
    Ok(T),
    Error(StoreError),
}

#[derive(Default)]
struct Waiting {
    last: u64,
    answers: Option<HashMap<u64, oneshot::Sender<String>>>,
    listeners: Vec<Callback<Purchase>>,
}
static WAITING: Mutex<Waiting> = Mutex::new(Waiting {
    last: 0,
    answers: None,
    listeners: Vec::new(),
});
fn waiting() -> MutexGuard<'static, Waiting> {
    WAITING.lock().unwrap_or_else(|e| e.into_inner())
}
fn failed(error: impl std::fmt::Display) -> StoreError {
    StoreError::Failed(error.to_string())
}

async fn ask<T: DeserializeOwned>(request: Request) -> Result<T, StoreError> {
    let text = serde_json::to_string(&request).map_err(failed)?;
    let (reply, answer) = oneshot::channel();
    let number = {
        let mut waiting = waiting();
        waiting.last += 1;
        let number = waiting.last;
        waiting
            .answers
            .get_or_insert_default()
            .insert(number, reply);
        number
    };
    if !send(number, &text) {
        waiting().answers.get_or_insert_default().remove(&number);
        return Err(StoreError::Unsupported);
    }
    let text = answer.await.map_err(failed)?;
    match serde_json::from_str(&text).map_err(failed)? {
        Response::Ok(value) => Ok(value),
        Response::Error(error) => Err(error),
    }
}

/// Swift and Kotlin call this from any thread.
pub(crate) fn received(number: u64, text: String) {
    if number != 0 {
        let reply = waiting()
            .answers
            .as_mut()
            .and_then(|all| all.remove(&number));
        if let Some(reply) = reply {
            let _ = reply.send(text);
        }
        return;
    }
    match serde_json::from_str::<Purchase>(&text) {
        Ok(purchase) => waiting().listeners.retain(|one| one.call(purchase.clone())),
        Err(error) => eprintln!("rnkit-store: unreadable purchase ({error})"),
    }
}

pub(crate) async fn products(ids: Vec<String>) -> Result<Vec<Product>, StoreError> {
    ask(Request::Products { ids }).await
}
pub(crate) async fn purchase(order: Order) -> Result<Outcome, StoreError> {
    ask(Request::Purchase { order }).await
}
pub(crate) async fn purchases() -> Result<Vec<Purchase>, StoreError> {
    ask(Request::Purchases).await
}
pub(crate) async fn restore() -> Result<Vec<Purchase>, StoreError> {
    ask(Request::Restore).await
}
pub(crate) async fn finish(purchase: Purchase, consume: bool) -> Result<(), StoreError> {
    ask(Request::Finish { purchase, consume }).await
}
pub(crate) fn listen(changed: Callback<Purchase>) {
    let mut waiting = waiting();
    waiting.listeners.retain(|one| !one.is_closed());
    waiting.listeners.push(changed);
    drop(waiting);
    if let Ok(text) = serde_json::to_string(&Request::Listen) {
        send(0, &text);
    }
}
