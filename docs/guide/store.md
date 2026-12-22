# In-app purchases

The `rnkit-store` package sells products and subscriptions through the store of the platform: StoreKit 2 on iOS and macOS, Google Play Billing on Android and the Microsoft Store on Windows. The web has no such store, and every call there answers `StoreError::Unsupported`. So do calls before macOS 12.

## Set it up

```toml
[dependencies]
rnkit-store = "0.3"

[package.metadata.rnkit.app]
id = "com.example.notes"
```

Create the products in App Store Connect, the Play Console and Partner Center. Sign the agreements for paid apps there first, or the stores return no products.

- **iOS, macOS**: Turn on In-App Purchase for the identifier. Test with a sandbox account or TestFlight.
- **Android**: Upload a signed build to a test track once, and add yourself as a license tester. The package brings the billing permission.
- **Windows**: The app has to come from the store as an MSIX. Name products by their Store ID.

## Show products and buy one

```rust
use rnkit_store::{Order, Outcome, Product, StoreError};

async fn offers() -> Result<Vec<Product>, StoreError> {
    rnkit_store::products(vec!["com.example.notes.pro".into()]).await
}

async fn buy(product: Product, account: String) -> Result<bool, StoreError> {
    let order = Order::new(product.id).account(account);
    match rnkit_store::purchase(order).await? {
        Outcome::Bought(purchase) => {
            // Your server checks the proof and unlocks the product.
            if !crate::api::unlock(purchase.proof.clone()).await {
                return Ok(false);
            }
            rnkit_store::finish(purchase).await?;
            Ok(true)
        }
        // Pending: `listen` reports it once it is paid.
        _ => Ok(false),
    }
}
```

Show `product.price` as it is. The store has already chosen the currency. On Google Play a subscription can have several base plans, which are in `product.offers`. Pass the token of one to `Order::offer`.

`account` ties the purchase to an account of your service. Use a random UUID that your server keeps for the account. Apple accepts nothing else.

## Hear about other purchases

Renewals, purchases on another device and payments that were open arrive later. Listen from the first screen of the app:

```rust
let changed = callback(move |purchase: rnkit_store::Purchase| {
    if !purchase.pending {
        task(crate::api::deliver(purchase));
    }
});
on_appear(move || rnkit_store::listen(changed));
```

The same purchase can arrive more than once, also after `purchase` has returned it. Let your server treat the second time as nothing new.

## Finish every purchase

Call `finish` after the person has what they paid for, and `consume` for something that is used up, such as coins. Google Play returns the money after three days without either. Until then the purchase comes back at each start through `listen` and `purchases`, so a crash in between loses nothing.

`purchases` returns what the person owns now. Put a “Restore purchases” button in the app that calls `restore`. Apple asks for one, and shows a sign-in.

## Check the proof on your server

An app can be changed on the device of the person who runs it. The answer of the store inside the app is good enough to draw a screen, and not to give away anything that costs you money. Send `purchase.proof` to your server and let it decide:

| `store` | What the server does |
| --- | --- |
| `app_store` | Check the signature of `jws` up to Apple's root certificate, with Apple's App Store Server Library. Compare the bundle identifier, the product and `appAccountToken` |
| `google_play` | Ask the Google Play Developer API about `token`, and compare the product and the account. `signature` signs `purchase` with the key of your app |
| Microsoft | There is no proof in the purchase. Pass a ticket of your server to `microsoft_store_key` and ask the Microsoft Store with the key that it returns |

Remember each transaction, so that one proof does not unlock two accounts. Subscriptions also end, are refunded and move into a grace period while the app is closed. Subscribe your server to the App Store Server Notifications and the real-time notifications of Google Play.

## Not included

Changing from one subscription to another on Google Play, promotional offers that a server signs, refund requests, and payments outside the stores.
