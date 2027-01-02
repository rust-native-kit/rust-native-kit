//! RNKit starts its own Java Activity. Bevy also links android-activity,
//! whose exported ANativeActivity_onCreate imports the Rust android_main
//! symbol even if the application never launches a NativeActivity. Android
//! resolves this at dlopen time, before the RNKit screen can be created.
//!
//! A standalone game can be linked into the very same app. Its strong
//! android_main must always win. The weak entry in activity.S tail-calls
//! this Rust function only if the game did not provide its own entry.

use bevy::android::android_activity::AndroidApp;

// Match android-activity's extern "Rust" signature exactly, including Drop.
// If an embedded-only library is launched as a NativeActivity by mistake,
// returning tells android-activity to finish that Activity. Never create a
// second event loop or touch the RNKit Activity here.
// SAFETY: The adapter owns this uniquely prefixed symbol. Its sole caller
// preserves the original Rust ABI, including the AndroidApp argument.
#[unsafe(no_mangle)]
fn rnkit_game_android_embedded_entry(_app: AndroidApp) {}
