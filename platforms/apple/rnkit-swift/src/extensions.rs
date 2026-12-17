//! One registration per native root. Nested recycled rows have no registration.
use std::ffi::c_void;

/// No storage or native call when no Swift extension requests registration.
#[derive(Default)]
pub struct Extensions {
    #[cfg(rnkit_extensions)]
    scope: Option<std::ptr::NonNull<c_void>>,
}
impl Extensions {
    /// # Safety
    /// The pointer borrows the active AppKit NSView or UIKit UIView root
    /// from its main thread. Keep this guard within the root's lifetime.
    pub unsafe fn attach(root: *mut c_void) -> Self {
        #[cfg(rnkit_extensions)]
        {
            unsafe extern "C" {
                fn rnkit_extensions_attach(root: *mut c_void) -> *mut c_void;
            }
            // SAFETY: forwarded live root, and the generated Swift registry
            // returns an owned cleanup scope for this call.
            let scope = unsafe { rnkit_extensions_attach(root) };
            Self {
                scope: Some(std::ptr::NonNull::new(scope).expect("native extension scope")),
            }
        }
        #[cfg(not(rnkit_extensions))]
        {
            let _ = root;
            Self::default()
        }
    }
}
#[cfg(rnkit_extensions)]
impl Drop for Extensions {
    fn drop(&mut self) {
        unsafe extern "C" {
            fn rnkit_extensions_close(scope: *mut c_void);
        }
        if let Some(scope) = self.scope.take() {
            // SAFETY: the non-Send scope came from attach and is released once.
            unsafe { rnkit_extensions_close(scope.as_ptr()) }
        }
    }
}
