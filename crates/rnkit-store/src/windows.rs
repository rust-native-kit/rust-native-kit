//! The store of an app that came from the Microsoft Store as an MSIX.
//! Products have their Store ID, such as `9NBLGGH4TNMP`.
use crate::{Kind, Order, Outcome, Product, Purchase, StoreError};
use rust_native::Callback;
use std::sync::{Mutex, MutexGuard};
use windows::{
    Foundation::TypedEventHandler,
    Services::Store::{
        StoreAppLicense, StoreConsumableStatus, StoreContext, StoreDurationUnit, StoreProduct,
        StorePurchaseStatus,
    },
    Win32::UI::{Input::KeyboardAndMouse::GetActiveWindow, Shell::IInitializeWithWindow},
};
use windows_collections::IIterable;
use windows_core::{GUID, HSTRING, Interface};

type Answer<T> = Result<T, StoreError>;

fn failed(error: windows_core::Error) -> StoreError {
    match error.code().0 as u32 {
        // The app has no identity, or its identity is not in the store.
        0x8007_0490 | 0x8007_3D54 | 0x803F_6107 => StoreError::Unsupported,
        // WININET_E_CANNOT_CONNECT, WININET_E_NAME_NOT_RESOLVED and offline.
        0x8007_2EFD | 0x8007_2EE7 | 0x8007_2EFF => StoreError::Network,
        _ => StoreError::Failed(error.to_string()),
    }
}
fn check(error: windows_core::Result<windows_core::HRESULT>) -> Answer<()> {
    error.map_err(failed)?.ok().map_err(failed)
}
fn context() -> Answer<StoreContext> {
    StoreContext::GetDefault().map_err(failed)
}
fn hstrings(all: impl IntoIterator<Item = String>) -> IIterable<HSTRING> {
    all.into_iter()
        .map(|text| HSTRING::from(text.as_str()))
        .collect::<Vec<_>>()
        .into()
}

pub(crate) async fn products(ids: Vec<String>) -> Answer<Vec<Product>> {
    let kinds = ["Durable", "Consumable", "UnmanagedConsumable"].map(String::from);
    let found = context()?
        .GetStoreProductsAsync(&hstrings(kinds), &hstrings(ids.clone()))
        .map_err(failed)?
        .await
        .map_err(failed)?;
    check(found.ExtendedError())?;
    let found = found.Products().map_err(failed)?;
    let mut all = Vec::new();
    for id in ids {
        let id = HSTRING::from(id.as_str());
        if found.HasKey(&id).map_err(failed)? {
            let one = found.Lookup(&id).and_then(|one| product(&one));
            all.push(one.map_err(failed)?);
        }
    }
    Ok(all)
}
fn product(from: &StoreProduct) -> windows_core::Result<Product> {
    let price = from.Price()?;
    let kind = from.ProductKind()?.to_string_lossy();
    let mut period = None;
    for sku in from.Skus()? {
        if sku.IsSubscription()? {
            let info = sku.SubscriptionInfo()?;
            let count = info.BillingPeriod()?;
            period = Some(match info.BillingPeriodUnit()? {
                StoreDurationUnit::Minute => format!("PT{count}M"),
                StoreDurationUnit::Hour => format!("PT{count}H"),
                StoreDurationUnit::Day => format!("P{count}D"),
                StoreDurationUnit::Week => format!("P{count}W"),
                StoreDurationUnit::Year => format!("P{count}Y"),
                _ => format!("P{count}M"),
            });
            break;
        }
    }
    Ok(Product {
        id: from.StoreId()?.to_string_lossy(),
        kind: match kind.as_str() {
            _ if period.is_some() => Kind::Subscription,
            "Durable" => Kind::Permanent,
            _ => Kind::Consumable,
        },
        title: from.Title()?.to_string_lossy(),
        description: from.Description()?.to_string_lossy(),
        price: price.FormattedPrice()?.to_string_lossy(),
        currency: Some(price.CurrencyCode()?.to_string_lossy()),
        period,
        offers: Vec::new(),
    })
}

pub(crate) async fn purchase(order: Order) -> Answer<Outcome> {
    let context = context()?;
    // A desktop app has to name the window below the payment sheet.
    let window: IInitializeWithWindow = context.cast().map_err(failed)?;
    // SAFETY: The call comes from the UI thread, which owns the active window.
    unsafe { window.Initialize(GetActiveWindow()) }.map_err(failed)?;
    let product = order.product;
    let result = context
        .RequestPurchaseAsync(&HSTRING::from(product.as_str()))
        .map_err(failed)?
        .await
        .map_err(failed)?;
    match result.Status().map_err(failed)? {
        StorePurchaseStatus::Succeeded => Ok(Outcome::Bought(bought(product, None))),
        StorePurchaseStatus::AlreadyPurchased => Err(StoreError::Owned),
        StorePurchaseStatus::NetworkError => Err(StoreError::Network),
        StorePurchaseStatus::NotPurchased => {
            // The same status stands for a person who closed the sheet.
            check(result.ExtendedError())?;
            Ok(Outcome::Cancelled)
        }
        _ => {
            check(result.ExtendedError())?;
            Err(StoreError::Failed("the store has a problem".into()))
        }
    }
}
fn bought(product: String, expires: Option<i64>) -> Purchase {
    Purchase {
        id: product.clone(),
        product,
        pending: false,
        finished: true,
        expires,
        proof: None,
    }
}

fn owned(license: &StoreAppLicense) -> windows_core::Result<Vec<Purchase>> {
    let mut all = Vec::new();
    for entry in license.AddOnLicenses()? {
        let license = entry.Value()?;
        if !license.IsActive()? {
            continue;
        }
        // `9NBLGGH4TNMP/0010` is the product and its variant.
        let id = license.SkuStoreId()?.to_string_lossy();
        let id = id.split('/').next().unwrap_or_default().to_owned();
        // From 100 nanoseconds since 1601 to milliseconds since 1970. A
        // product without an end has a date thousands of years away.
        let end = license.ExpirationDate()?.universal_time / 10_000 - 11_644_473_600_000;
        all.push(bought(id, (end < 32_503_680_000_000).then_some(end)));
    }
    Ok(all)
}
pub(crate) async fn purchases() -> Answer<Vec<Purchase>> {
    let license = context()?
        .GetAppLicenseAsync()
        .map_err(failed)?
        .await
        .map_err(failed)?;
    owned(&license).map_err(failed)
}
pub(crate) async fn restore() -> Answer<Vec<Purchase>> {
    purchases().await
}

pub(crate) async fn finish(purchase: Purchase, consume: bool) -> Answer<()> {
    // Only something that is used up needs a word to this store.
    if !consume {
        return Ok(());
    }
    let result = context()?
        .ReportConsumableFulfillmentAsync(
            &HSTRING::from(purchase.id.as_str()),
            1,
            GUID::new().map_err(failed)?,
        )
        .map_err(failed)?
        .await
        .map_err(failed)?;
    match result.Status().map_err(failed)? {
        StoreConsumableStatus::Succeeded => Ok(()),
        StoreConsumableStatus::NetworkError => Err(StoreError::Network),
        _ => {
            check(result.ExtendedError())?;
            Err(StoreError::Failed("nothing is left to use up".into()))
        }
    }
}

#[derive(Default)]
struct Watch {
    context: Option<StoreContext>,
    listeners: Vec<Callback<Purchase>>,
}
static WATCH: Mutex<Watch> = Mutex::new(Watch {
    context: None,
    listeners: Vec::new(),
});
fn watch() -> MutexGuard<'static, Watch> {
    WATCH.lock().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn listen(changed: Callback<Purchase>) {
    let mut watch = watch();
    watch.listeners.retain(|one| !one.is_closed());
    watch.listeners.push(changed);
    if watch.context.is_some() {
        return;
    }
    let started = || -> windows_core::Result<StoreContext> {
        let context = StoreContext::GetDefault()?;
        context.OfflineLicensesChanged(&TypedEventHandler::new(
            |context: windows_core::Ref<StoreContext>, _| {
                let Some(context) = context.as_ref() else {
                    return Ok(());
                };
                context.GetAppLicenseAsync()?.when(|license| {
                    let all = license
                        .and_then(|license| owned(&license))
                        .unwrap_or_default();
                    for one in all {
                        self::watch().listeners.retain(|to| to.call(one.clone()));
                    }
                })
            },
        ))?;
        Ok(context)
    };
    watch.context = started().ok();
}

pub(crate) async fn store_key(ticket: String, account: String) -> Answer<String> {
    let (ticket, account) = (
        HSTRING::from(ticket.as_str()),
        HSTRING::from(account.as_str()),
    );
    let key = context()?
        .GetCustomerCollectionsIdAsync(&ticket, &account)
        .map_err(failed)?
        .await
        .map_err(failed)?
        .to_string_lossy();
    if key.is_empty() {
        return Err(StoreError::Failed("the store refused the ticket".into()));
    }
    Ok(key)
}
