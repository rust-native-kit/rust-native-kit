use rnkit_core::LevelSpec;
use rnkit_platform::Registry;
use std::ffi::c_void;
type Listener = Box<dyn Fn(u16)>;
thread_local! {static LISTENERS: Registry<Listener> = Registry::default();}
unsafe extern "C" {
    fn rnkit_level_create(
        kind: u8,
        min: u16,
        max: u16,
        token: u64,
        report: extern "C" fn(u64, u16),
        owner: *mut *mut c_void,
    ) -> *mut c_void;
    fn rnkit_level_set(owner: *mut c_void, n: u16, max: u16);
    fn rnkit_level_enable(owner: *mut c_void, enabled: bool);
    fn rnkit_level_label(owner: *mut c_void, p: *const u8, len: usize);
    fn rnkit_level_release(owner: *mut c_void);
    fn rnkit_level_tint(owner: *mut c_void, argb: u32);
}
extern "C" fn report(token: u64, value: u16) {
    if let Some(f) = LISTENERS.with(|r| r.get(token)) {
        f(value)
    }
}
pub struct Binding {
    owner: *mut c_void,
    token: u64,
    max: u16,
}
impl Binding {
    /// # Safety
    /// Run on the main thread. Accept ownership of the returned platform view.
    pub unsafe fn create(spec: LevelSpec, listener: Listener) -> (*mut c_void, Self) {
        let kind = match spec {
            LevelSpec::Switch => 0,
            LevelSpec::Slider { .. } => 1,
            LevelSpec::Progress { .. } => 2,
            LevelSpec::Checkbox => 3,
            LevelSpec::Radio => 4,
            LevelSpec::Select { .. } => 5,
            LevelSpec::Date => 6,
            LevelSpec::Time => 7,
            LevelSpec::Busy { .. } => 8,
        };
        let token = if spec.interactive() {
            LISTENERS.with(|r| r.insert(listener))
        } else {
            0
        };
        let (min, max) = match spec {
            // The upper bound carries which of the two sizes to make.
            LevelSpec::Busy { large } => (0, u16::from(large)),
            _ => spec.bounds(),
        };
        let mut owner = std::ptr::null_mut();
        // SAFETY: Swift initializes the output slot synchronously and returns a +1 view.
        let view = unsafe { rnkit_level_create(kind, min, max, token, report, &mut owner) };
        (view, Self { owner, token, max })
    }
    pub fn set(&self, n: u16) {
        // SAFETY: This binding holds the Swift owner on the main thread.
        unsafe { rnkit_level_set(self.owner, n, self.max) }
    }
    pub fn tint(&self, argb: u32) {
        // SAFETY: This binding holds the Swift owner on the main thread.
        unsafe { rnkit_level_tint(self.owner, argb) }
    }
    pub fn enable(&self, enabled: bool) {
        // SAFETY: The Swift owner is retained until drop on the main thread.
        unsafe { rnkit_level_enable(self.owner, enabled) }
    }
    pub fn label(&self, label: &str) {
        // SAFETY: Swift copies this borrowed buffer before returning.
        unsafe { rnkit_level_label(self.owner, label.as_ptr(), label.len()) }
    }
}
impl Drop for Binding {
    fn drop(&mut self) {
        if self.token != 0 {
            LISTENERS.with(|r| r.remove(self.token));
        }
        // SAFETY: Transfer our single retained owner to Swift on its UI thread.
        unsafe { rnkit_level_release(self.owner) }
    }
}
