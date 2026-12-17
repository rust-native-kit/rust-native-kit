//! Check the precise function pointers behind the three metadata rows.
//! Type-checking does not require a WebView or an installed WebView2 runtime.
#![cfg(all(windows, feature = "Web_WebView2_Core"))]
use rnkit_windows_sdk::Microsoft::Web::WebView2::Core::{
    CoreWebView2BrowsingDataKinds as Kinds, CoreWebView2Profile as Profile,
};
use windows_time::DateTime;
type Action = windows_core::Result<windows_future::IAsyncAction>;

#[test]
fn clear_browsing_data_signatures_match_the_metadata_keys() {
    let _: fn(&Profile, Kinds, DateTime, DateTime) -> Action = Profile::ClearBrowsingDataAsync;
    let _: fn(&Profile) -> Action = Profile::ClearBrowsingDataAsync2;
    let _: fn(&Profile, Kinds) -> Action = Profile::ClearBrowsingDataAsync3;
}
