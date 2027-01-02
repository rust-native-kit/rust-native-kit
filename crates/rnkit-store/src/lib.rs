#![doc = include_str!("../README.md")]
use rust_native::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(all(
    not(rnkit_vm_guest),
    any(target_os = "ios", target_os = "macos", target_os = "android")
))]
mod bridge;
#[cfg(not(rnkit_vm_guest))]
#[cfg_attr(any(target_os = "ios", target_os = "macos"), path = "apple.rs")]
#[cfg_attr(target_os = "android", path = "android.rs")]
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(
    not(any(target_os = "ios", target_os = "macos", target_os = "android", windows)),
    path = "other.rs"
)]
mod platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Kind {
    /// Used up and bought again, such as coins.
    Consumable,
    /// Bought once and kept.
    Permanent,
    /// Google Play leaves it to the app which of the two it is.
    OneTime,
    Subscription,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub description: String,
    /// Ready to show, in the currency of the person.
    pub price: String,
    /// Such as `EUR`.
    pub currency: Option<String>,
    /// How long a subscription runs, such as `P1M` or `P1Y`.
    pub period: Option<String>,
    /// The base plans and offers of a Google Play subscription.
    #[serde(default)]
    pub offers: Vec<Offer>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    /// The base plan, or `plan/offer`.
    pub id: String,
    /// What [`Order::offer`] takes.
    pub token: String,
    /// The price after any trial.
    pub price: String,
    pub period: Option<String>,
}

/// What to buy.
#[must_use]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    product: String,
    offer: Option<String>,
    account: Option<String>,
}
impl Order {
    pub fn new(product: impl Into<String>) -> Self {
        Self {
            product: product.into(),
            offer: None,
            account: None,
        }
    }
    /// The token of an [`Offer`]. Without one, Google Play sells the first.
    pub fn offer(mut self, token: impl Into<String>) -> Self {
        self.offer = Some(token.into());
        self
    }
    /// Ties the purchase to an account of your service. Your server finds it
    /// in the checked proof. Use a random UUID that stands for the account,
    /// which is all that Apple accepts. The Microsoft Store has no place for it.
    pub fn account(mut self, id: impl Into<String>) -> Self {
        self.account = Some(id.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purchase {
    pub product: String,
    /// The transaction of Apple, the token of Google Play, or the product in
    /// the Microsoft Store.
    pub id: String,
    /// Still to be paid, as with cash in a shop. Give nothing for it yet.
    pub pending: bool,
    /// Whether [`finish`] has run for it. Always true in the Microsoft Store.
    pub finished: bool,
    /// Milliseconds since 1970, where the store tells the app.
    pub expires: Option<i64>,
    pub proof: Option<Proof>,
}
/// What your server checks with the store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "store", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Proof {
    /// A transaction that Apple signed, as a JWS.
    AppStore { jws: String },
    /// `purchase` is what `signature` signs. The token asks the Google Play
    /// Developer API about it.
    GooglePlay {
        token: String,
        purchase: String,
        signature: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Outcome {
    Bought(Purchase),
    /// A parent has to agree or the payment is open. [`listen`] hears more.
    Pending,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum StoreError {
    /// No store on this platform, in this build or on this device.
    Unsupported,
    Network,
    /// The store does not sell a product with this identifier.
    UnknownProduct,
    /// The person has it already. [`purchases`] finds it.
    Owned,
    Failed(String),
}
impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("no store is available here"),
            Self::Network => f.write_str("the store cannot be reached"),
            Self::UnknownProduct => f.write_str("the store does not have this product"),
            Self::Owned => f.write_str("this product is already bought"),
            Self::Failed(why) => write!(f, "the store refused ({why})"),
        }
    }
}
impl std::error::Error for StoreError {}

/// Read products by their identifiers. One that the store does not know, or
/// does not sell yet, is missing from the answer.
#[api]
pub async fn products(ids: Vec<String>) -> Result<Vec<Product>, StoreError> {
    platform::products(ids).await
}

/// Show the payment sheet of the store.
#[api]
pub async fn purchase(order: Order) -> Result<Outcome, StoreError> {
    platform::purchase(order).await
}

/// What the person owns now: running subscriptions, permanent products, and
/// everything that is not finished.
#[api]
pub async fn purchases() -> Result<Vec<Purchase>, StoreError> {
    platform::purchases().await
}

/// Ask the store again, and answer like [`purchases`]. Apple wants a button
/// for this, and shows a sign-in, so never call it by yourself.
#[api]
pub async fn restore() -> Result<Vec<Purchase>, StoreError> {
    platform::restore().await
}

/// Tell the store that the person has what they paid for. Google Play gives
/// the money back after three days without it.
#[api]
pub async fn finish(purchase: Purchase) -> Result<(), StoreError> {
    platform::finish(purchase, false).await
}

/// Like [`finish`] for something that is used up, which can then be bought again.
#[api]
pub async fn consume(purchase: Purchase) -> Result<(), StoreError> {
    platform::finish(purchase, true).await
}

/// Hear purchases that do not come from [`purchase`]: renewals, another
/// device, a payment that was open, and what an earlier run did not finish.
/// Call it when the app starts. Google Play and the Microsoft Store may report
/// a purchase here that `purchase` also returned.
#[api]
pub fn listen(changed: Callback<Purchase>) {
    platform::listen(Listener::Screen(changed));
}

/// What [`listen`] hears, for a program without a screen of RNKit, such as a
/// game that fills its window by itself. Ask it in every update.
#[cfg(not(rnkit_vm_guest))]
pub fn updates() -> Updates {
    let (to, from) = std::sync::mpsc::channel();
    platform::listen(Listener::Game(to));
    Updates(std::sync::Mutex::new(from))
}
/// Purchases that were heard. Dropping it stops listening.
#[cfg(not(rnkit_vm_guest))]
#[derive(Debug)]
pub struct Updates(std::sync::Mutex<std::sync::mpsc::Receiver<Purchase>>);
#[cfg(not(rnkit_vm_guest))]
impl Updates {
    /// The next one. Never waits.
    pub fn next(&self) -> Option<Purchase> {
        let from = self.0.lock().unwrap_or_else(|e| e.into_inner());
        from.try_recv().ok()
    }
}
#[cfg(not(rnkit_vm_guest))]
#[cfg_attr(
    not(any(target_os = "ios", target_os = "macos", target_os = "android", windows)),
    allow(dead_code)
)]
enum Listener {
    Screen(Callback<Purchase>),
    Game(std::sync::mpsc::Sender<Purchase>),
}
#[cfg(not(rnkit_vm_guest))]
#[cfg_attr(
    not(any(target_os = "ios", target_os = "macos", target_os = "android", windows)),
    allow(dead_code)
)]
impl Listener {
    /// False when nobody listens any more.
    fn call(&self, purchase: Purchase) -> bool {
        match self {
            Self::Screen(changed) => changed.call(purchase),
            Self::Game(to) => to.send(purchase).is_ok(),
        }
    }
    fn is_closed(&self) -> bool {
        matches!(self, Self::Screen(changed) if changed.is_closed())
    }
}

/// The key with which your server asks the Microsoft Store about this
/// customer. `ticket` is an access token of your server for the store, and
/// `account` stands for the person in your service.
#[api]
pub async fn microsoft_store_key(ticket: String, account: String) -> Result<String, StoreError> {
    platform::store_key(ticket, account).await
}
