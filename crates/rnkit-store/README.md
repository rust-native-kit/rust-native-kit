# rnkit-store

In-app purchases for [Rust Native Kit](https://rnkit.dev/) apps through
StoreKit 2, Google Play Billing and the Microsoft Store.
[Setup, and what your server checks](https://rnkit.dev/guide/store).

```rust,no_run
use rust_native::prelude::*;
use rnkit_store::{Order, Outcome, StoreError};

async fn buy() -> Result<(), StoreError> {
    let order = Order::new("com.example.notes.pro");
    if let Outcome::Bought(purchase) = rnkit_store::purchase(order).await? {
        // Your server checks the proof and gives the person what they paid for.
        if confirm(purchase.proof.clone()).await {
            rnkit_store::finish(purchase).await?;
        }
    }
    Ok(())
}
# async fn confirm(_: Option<rnkit_store::Proof>) -> bool { true }
```

An app can be changed on the device of the person who runs it. Unlock anything
that costs you money on your server, after it has checked the proof.
