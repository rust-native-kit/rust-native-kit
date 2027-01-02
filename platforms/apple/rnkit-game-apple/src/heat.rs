//! A hot phone.
use objc2_foundation::{NSProcessInfo, NSProcessInfoThermalState as State};

/// The system slows down an app in this state, and more so later.
pub fn overheating() -> bool {
    let state = NSProcessInfo::processInfo().thermalState();
    matches!(state, State::Serious | State::Critical)
}
