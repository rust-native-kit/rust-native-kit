#![cfg(target_os = "android")]

use rust_native::android::{activity, sdk::components};

components! {
    "dev.rnkit.__PACKAGE__.MainActivity" => |env| activity(env, rust_native::__private::host_entry(option_env!("RNKIT_LIVE_BUILD"), app::app)),
}
