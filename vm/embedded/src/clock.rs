use rnkit_vm_engine::{Host, Trap, ValType::I64};

/// The screens have no clock of their own, so `SystemTime::now()` and
/// `Instant::now()` in them ask the app for Unix time and monotonic time in
/// nanoseconds. Adjusting the device clock must leave elapsed time alone.
pub(super) fn resolve(from: &str, name: &str) -> Option<Host> {
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as u64)
    }
    // A browser keeps the time in milliseconds.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn now() -> u64 {
        (web_sys::js_sys::Date::now() * 1_000_000.0) as u64
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    fn steady() -> Result<u64, Trap> {
        use std::{sync::OnceLock, time::Instant};
        static FIRST: OnceLock<Instant> = OnceLock::new();
        Ok(FIRST.get_or_init(Instant::now).elapsed().as_nanos() as u64)
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn steady() -> Result<u64, Trap> {
        let performance = web_sys::window()
            .and_then(|w| w.performance())
            .ok_or(Trap::Host)?;
        Ok((performance.now() * 1_000_000.0) as u64)
    }
    match (from, name) {
        ("rnkit_clock", "system") => Some(Host::new(from, name, &[], Some(I64), |_, _| Ok(now()))),
        ("rnkit_clock", "steady") => Some(Host::new(from, name, &[], Some(I64), |_, _| steady())),
        _ => None,
    }
}
