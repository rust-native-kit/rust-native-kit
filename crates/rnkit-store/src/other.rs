use crate::{Listener, Order, Outcome, Product, Purchase, StoreError};

type Answer<T> = Result<T, StoreError>;
pub(crate) async fn products(_: Vec<String>) -> Answer<Vec<Product>> {
    Err(StoreError::Unsupported)
}
pub(crate) async fn purchase(_: Order) -> Answer<Outcome> {
    Err(StoreError::Unsupported)
}
pub(crate) async fn purchases() -> Answer<Vec<Purchase>> {
    Err(StoreError::Unsupported)
}
pub(crate) async fn restore() -> Answer<Vec<Purchase>> {
    Err(StoreError::Unsupported)
}
pub(crate) async fn finish(_: Purchase, _: bool) -> Answer<()> {
    Err(StoreError::Unsupported)
}
pub(crate) fn listen(_: Listener) {}
pub(crate) async fn store_key(_: String, _: String) -> Answer<String> {
    Err(StoreError::Unsupported)
}
