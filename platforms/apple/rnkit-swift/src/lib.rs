//! Swift-only APIs with a synchronous, typed Rust interface.
//! Enable `cryptokit` on iOS 13+ or macOS 10.15+ with Xcode installed.
#![cfg(any(target_os = "ios", target_os = "macos"))]

/// Update the accessible name, help and identifier without replacing a control.
///
/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
#[cfg(feature = "accessibility")]
pub unsafe fn accessibility(view: *mut std::ffi::c_void, info: &rnkit_core::Accessibility) {
    unsafe extern "C" {
        fn rnkit_accessibility(
            view: *mut std::ffi::c_void,
            level: u8,
            label: *const u8,
            label_length: usize,
            hint: *const u8,
            hint_length: usize,
            identifier: *const u8,
            identifier_length: usize,
        );
    }
    fn bytes(s: &Option<String>) -> (*const u8, usize) {
        s.as_ref()
            .map_or((std::ptr::null(), 0), |s| (s.as_ptr(), s.len()))
    }
    let (label, n) = bytes(&info.label);
    let (hint, m) = bytes(&info.hint);
    let (id, k) = bytes(&info.identifier);
    // SAFETY: All three optional strings stay borrowed until Swift finishes
    // copying their UTF-8 contents. No references escape this call.
    unsafe { rnkit_accessibility(view, info.heading, label, n, hint, m, id, k) }
}

/// Update the visual layers of a native container.
///
/// # Safety
/// The pointer must borrow a live NSView or UIView on the main thread.
#[cfg(feature = "decoration")]
pub unsafe fn decoration(view: *mut std::ffi::c_void, words: [u64; 3]) {
    let radius = words[1] >> 48;
    // SAFETY: Same synchronous view borrow and a uniform corner radius.
    unsafe { styled_decoration(view, words, [radius * 0x0001000100010001, 0, 0]) }
}

/// # Safety
/// The view must be live on the platform UI thread.
#[cfg(feature = "decoration")]
pub unsafe fn styled_decoration(
    view: *mut std::ffi::c_void,
    [colors, edge, options]: [u64; 3],
    [radii, shadow, offset]: [u64; 3],
) {
    unsafe extern "C" {
        fn rnkit_decoration(
            view: *mut std::ffi::c_void,
            colors: u64,
            edge: u64,
            options: u64,
            radii: u64,
            shadow: u64,
            offset: u64,
        );
    }
    // SAFETY: Only scalar options and the synchronous view borrow cross this boundary.
    unsafe { rnkit_decoration(view, colors, edge, options, radii, shadow, offset) }
}

/// # Safety
/// Supply a live native view on the main thread before mounting its children.
#[cfg(feature = "decoration")]
pub unsafe fn constrain(
    view: *mut std::ffi::c_void,
    max_width: i32,
    max_height: i32,
    aspect: (u16, u16),
    fit: (u16, u16),
    passive: bool,
) {
    unsafe extern "C" {
        fn rnkit_constrain(
            view: *mut std::ffi::c_void,
            w: i32,
            h: i32,
            x: u16,
            y: u16,
            a: u16,
            b: u16,
            passive: bool,
        );
    }
    // SAFETY: Swift installs native constraints and does not retain the pointer.
    unsafe {
        rnkit_constrain(
            view, max_width, max_height, aspect.0, aspect.1, fit.0, fit.1, passive,
        )
    }
}

/// Construct a native label that can align its text inside excess height.
///
/// # Safety
/// Call on the UI thread and take ownership of the returned +1 platform label.
#[cfg(feature = "typography")]
pub unsafe fn label_with_height() -> *mut std::ffi::c_void {
    unsafe extern "C" {
        fn rnkit_label_with_height() -> *mut std::ffi::c_void;
    }
    // SAFETY: The caller satisfies the UI thread precondition.
    unsafe { rnkit_label_with_height() }
}

/// Apply a complete, packed system label style.
///
/// # Safety
/// The pointer must borrow a live NSTextField on macOS or UILabel on iOS
/// for the current main-thread call.
#[cfg(feature = "typography")]
pub unsafe fn typography(view: *mut std::ffi::c_void, word: u64) {
    unsafe extern "C" {
        fn rnkit_label_type(view: *mut std::ffi::c_void, word: u64);
    }
    // SAFETY: The caller holds the label for this synchronous operation.
    unsafe { rnkit_label_type(view, word) }
}

/// Apply a font to an editor without changing its selection or marked text.
///
/// # Safety
/// The pointer must borrow a live text field or text area root on the main thread.
#[cfg(feature = "typography")]
pub unsafe fn editor_font(view: *mut std::ffi::c_void, word: u64, family: Option<&str>) {
    unsafe extern "C" {
        fn rnkit_editor_font(
            view: *mut std::ffi::c_void,
            word: u64,
            family: *const std::ffi::c_char,
        );
    }
    let name = family.and_then(|f| std::ffi::CString::new(f).ok());
    let pointer = name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr());
    // SAFETY: The editor and optional family live through this synchronous call.
    unsafe { rnkit_editor_font(view, word, pointer) }
}

/// Give a label a family, a line height, the space between its letters and
/// the lines under (1) and through (2) them.
/// Call it again after the text, style or color of the label changed.
///
/// # Safety
/// The pointer must borrow a live NSTextField on macOS or UILabel on iOS
/// for the current main-thread call.
#[cfg(feature = "typography")]
pub unsafe fn font(
    view: *mut std::ffi::c_void,
    family: Option<&str>,
    line_height: u16,
    letter_spacing: i16,
    lines: u8,
) {
    unsafe extern "C" {
        fn rnkit_label_font(
            view: *mut std::ffi::c_void,
            family: *const std::ffi::c_char,
            line_height: u16,
            letter_spacing: i16,
            lines: u8,
        );
    }
    let name = family.and_then(|family| std::ffi::CString::new(family).ok());
    let pointer = name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr());
    // SAFETY: The caller holds the label, and the name lives until the call returns.
    unsafe { rnkit_label_font(view, pointer, line_height, letter_spacing, lines) }
}

#[cfg(feature = "area")]
pub mod area;
#[cfg(feature = "canvas")]
pub mod canvas;
#[cfg(feature = "destination")]
pub mod destination;
#[cfg(feature = "device")]
pub mod device;
#[cfg(feature = "pointer")]
pub mod drawer;
#[cfg(feature = "environment")]
pub mod environment;
#[cfg(feature = "level")]
pub mod level;
#[cfg(feature = "motion")]
pub mod motion;
#[cfg(feature = "destination")]
pub mod page;
#[cfg(feature = "pointer")]
pub mod pointer;
#[cfg(feature = "press")]
pub mod press;
#[cfg(all(feature = "device", debug_assertions, not(doctest)))]
pub mod screen;

#[cfg(feature = "scroll")]
pub mod scroll;

#[cfg(feature = "image")]
pub mod image;

#[cfg(feature = "cryptokit")]
pub mod cryptokit {
    macro_rules! digest {
        ($name:ident,$native:ident,$len:literal) => {
            #[doc = concat!("Compute a ", stringify!($len), "-byte digest with Apple CryptoKit.")]
            pub fn $name(bytes: &[u8]) -> [u8; $len] {
                unsafe extern "C" {
                    fn $native(input: *const u8, len: usize, output: *mut u8);
                }
                let mut out = [0u8; $len];
                // SAFETY: both buffers live throughout the synchronous call.
                // The Swift function reads len bytes and writes exactly the
                // corresponding CryptoKit digest length without retaining pointers.
                unsafe { $native(bytes.as_ptr(), bytes.len(), out.as_mut_ptr()) };
                out
            }
        };
    }
    digest!(sha256, rnkit_swift_sha256, 32);
    digest!(sha384, rnkit_swift_sha384, 48);
    digest!(sha512, rnkit_swift_sha512, 64);
}

#[cfg(all(test, feature = "cryptokit"))]
mod tests {
    use super::cryptokit::*;

    #[test]
    fn crypto_kit_known_digests() {
        assert_eq!(
            sha256(b""),
            [
                227, 176, 196, 66, 152, 252, 28, 20, 154, 251, 244, 200, 153, 111, 185, 36, 39,
                174, 65, 228, 100, 155, 147, 76, 164, 149, 153, 27, 120, 82, 184, 85
            ]
        );
        assert_eq!(
            sha256(b"abc"),
            [
                186, 120, 22, 191, 143, 1, 207, 234, 65, 65, 64, 222, 93, 174, 34, 35, 176, 3, 97,
                163, 150, 23, 122, 156, 180, 16, 255, 97, 242, 0, 21, 173
            ]
        );
        assert_eq!(
            sha384(b""),
            [
                56, 176, 96, 167, 81, 172, 150, 56, 76, 217, 50, 126, 177, 177, 227, 106, 33, 253,
                183, 17, 20, 190, 7, 67, 76, 12, 199, 191, 99, 246, 225, 218, 39, 78, 222, 191,
                231, 111, 101, 251, 213, 26, 210, 241, 72, 152, 185, 91
            ]
        );
        assert_eq!(
            sha384(b"abc"),
            [
                203, 0, 117, 63, 69, 163, 94, 139, 181, 160, 61, 105, 154, 198, 80, 7, 39, 44, 50,
                171, 14, 222, 209, 99, 26, 139, 96, 90, 67, 255, 91, 237, 128, 134, 7, 43, 161,
                231, 204, 35, 88, 186, 236, 161, 52, 200, 37, 167
            ]
        );
        assert_eq!(
            sha512(b""),
            [
                207, 131, 225, 53, 126, 239, 184, 189, 241, 84, 40, 80, 214, 109, 128, 7, 214, 32,
                228, 5, 11, 87, 21, 220, 131, 244, 169, 33, 211, 108, 233, 206, 71, 208, 209, 60,
                93, 133, 242, 176, 255, 131, 24, 210, 135, 126, 236, 47, 99, 185, 49, 189, 71, 65,
                122, 129, 165, 56, 50, 122, 249, 39, 218, 62
            ]
        );
        assert_eq!(
            sha512(b"abc"),
            [
                221, 175, 53, 161, 147, 97, 122, 186, 204, 65, 115, 73, 174, 32, 65, 49, 18, 230,
                250, 78, 137, 169, 126, 162, 10, 158, 238, 230, 75, 85, 211, 154, 33, 146, 153, 42,
                39, 79, 193, 168, 54, 186, 60, 35, 163, 254, 235, 189, 69, 77, 68, 35, 100, 60,
                232, 14, 42, 154, 201, 79, 165, 76, 164, 159
            ]
        );
    }
}

#[cfg(feature = "list")]
pub mod list {
    use rnkit_list::{Mount, Source};
    use std::ffi::c_void;
    pub type BindRow = extern "C" fn(u64, i32, *mut c_void) -> u64;
    unsafe extern "C" {
        fn rnkit_swift_list(
            token: u64,
            width: u16,
            height: u16,
            bind: Option<BindRow>,
        ) -> *mut c_void;
        fn rnkit_swift_change(
            view: *mut c_void,
            kind: i32,
            index: i32,
            offset: i64,
            delta: i32,
            flag: bool,
        );
        fn rnkit_swift_list_refreshing(view: *mut c_void, on: bool);
    }
    /// Let the person pull the list down, and show work or end it. Only iOS
    /// has such a control.
    ///
    /// # Safety
    /// Call on the main thread with a live view that [`create`] returned.
    pub unsafe fn refreshing(view: *mut c_void, on: bool) {
        // SAFETY: Forwarded to the caller.
        unsafe { rnkit_swift_list_refreshing(view, on) }
    }
    /// # Safety
    /// Call on the main thread and keep the returned +1 view alive through
    /// the last update. Its listener is uninstalled when the mount drops.
    pub unsafe fn create(source: &Source, bind: BindRow) -> (*mut c_void, Mount) {
        let mut mount = source.mount();
        // SAFETY: The caller is on the main thread. Swift retains the new view.
        let view = unsafe {
            rnkit_swift_list(
                mount.token(),
                source.width,
                source.viewport_height,
                source.is_view().then_some(bind),
            )
        };
        mount.listen(move |change| {
            let (kind, index, offset, delta, flag) = rnkit_list_bridge::encode(change);
            // SAFETY: The caller keeps this view alive for the mount lifetime.
            unsafe {
                rnkit_swift_change(view, kind, index, offset, delta, flag);
            }
        });
        (view, mount)
    }
}

mod extensions;
pub use extensions::Extensions;
