//! Calls what the generated bindings declare, on the system that the test
//! runs on. The check inside `rnkit-apple-sdk` asks the system whether each
//! declaration is there with the types that the crate gives it. This one
//! uses a few of them, one of each kind, and looks at what comes back.
#![cfg(any(target_os = "macos", target_os = "ios"))]

use block2::RcBlock;
use objc2::{
    AnyThread, ClassType,
    rc::Retained,
    runtime::{Bool, ProtocolObject},
    sel,
};
use objc2_av_foundation::{AVAsynchronousKeyValueLoading, AVKeyValueStatus, AVURLAsset};
use objc2_foundation::{NSNumber, NSString, NSURL, NSUUID};
use objc2_quartz_core::CAMediaTimingFunction;
use rnkit_apple::sdk::{
    AVFoundation::AVAsynchronousKeyValueLoadingExt,
    Accelerate, ArrayArgument, CoreFoundation,
    Foundation::{self, NSUUIDExt},
    Matter::{self, MTRCommissioningFlow, MTRSetupPayload},
    Network::{self, nw_txt_record_find_key_t, nw_txt_record_t},
    QuartzCore::CAMediaTimingFunctionExt,
    SystemConfiguration,
};
use std::{
    cell::RefCell,
    ffi::{CStr, c_double, c_int, c_uint, c_ulonglong},
    ptr::NonNull,
    rc::Rc,
};

/// The code that the examples of Matter print for a device on a desk. It
/// stands for the passcode 20202021 and the discriminator 3840 of a device
/// by the vendor that the standard keeps for tests.
const CODE: &str = "MT:Y.K9042C00KA0648G00";

/// No crate of `objc2` has Matter: the class, its methods and the enum are
/// all generated.
#[test]
fn a_class_of_a_framework_without_a_crate_reads_a_code() {
    // A system has what its version has: macOS 14.6 and iOS 17.6 brought
    // the first method that is called here, macOS 15.4 and iOS 18.4 the
    // last.
    let class = MTRSetupPayload::class();
    if class.instance_method(sel!(initWithPayload:)).is_none()
        || class.class_method(sel!(isValidSetupPasscode:)).is_none()
    {
        println!("Matter of this system does not read a code this way");
        return;
    }
    let code = NSString::from_str(CODE);
    // SAFETY: The method takes a string and gives a new object or nothing.
    let payload = unsafe { MTRSetupPayload::initWithPayload(MTRSetupPayload::alloc(), &code) }
        .expect("a payload for the code");
    // SAFETY: These read properties of an object that is whole.
    let (passcode, discriminator, vendor, short) = unsafe {
        (
            payload.setupPasscode(),
            payload.discriminator(),
            payload.vendorID(),
            payload.hasShortDiscriminator(),
        )
    };
    assert_eq!(passcode.as_u32(), 20_202_021);
    assert_eq!(discriminator.as_u32(), 3840);
    assert_eq!(vendor.as_u32(), 0xFFF1);
    assert!(!short);

    // An enum goes in as its number and comes back as the same case.
    // SAFETY: The property takes any case of the enum.
    let flow = unsafe {
        payload.setCommissioningFlow(MTRCommissioningFlow::Custom);
        payload.commissioningFlow()
    };
    assert_eq!(flow, MTRCommissioningFlow::Custom);
    assert_ne!(flow, MTRCommissioningFlow::Standard);

    // A method of the class itself, with a number that Matter does not
    // let a device have.
    // SAFETY: The method only looks at the number.
    let (real, refused) = unsafe {
        (
            MTRSetupPayload::isValidSetupPasscode(&NSNumber::new_u32(20_202_021)),
            MTRSetupPayload::isValidSetupPasscode(&NSNumber::new_u32(11_111_111)),
        )
    };
    assert!(real && !refused);

    // A constant that the framework gives out as a variable.
    // SAFETY: The framework sets the variable before any code runs.
    let domain = unsafe { Matter::MTRErrorDomain };
    assert_eq!(domain.to_string(), "MTRErrorDomain");
}

/// A function of C that gives an object back, and one that calls a block
/// of Rust for each entry while it runs.
#[test]
fn a_function_of_c_calls_a_block() {
    // SAFETY: The function takes nothing and gives a record that the
    // caller owns, which is what `from_raw` takes over.
    let record: Retained<nw_txt_record_t> =
        unsafe { Retained::from_raw(Network::nw_txt_record_create_dictionary().as_ptr()) }
            .expect("a record");
    let text = |text: &'static CStr| NonNull::new(text.as_ptr().cast_mut()).expect("a string");
    for (key, value) in [(c"kit", "rust"), (c"side", "native")] {
        // SAFETY: The key ends with a zero, and the value is as long as
        // the length says. The record copies both.
        let set = unsafe {
            Network::nw_txt_record_set_key(&record, text(key), value.as_ptr(), value.len())
        };
        assert!(set);
    }
    // SAFETY: The record is alive.
    let keys = unsafe { Network::nw_txt_record_get_key_count(Some(&record)) };
    assert_eq!(keys, 2);

    let seen = Rc::new(RefCell::new(Vec::new()));
    let block = RcBlock::new({
        let seen = seen.clone();
        move |key: NonNull<std::ffi::c_char>,
              found: nw_txt_record_find_key_t,
              value: NonNull<u8>,
              len: usize| {
            // SAFETY: The record lends a key that ends with a zero and a
            // value of `len` bytes for as long as the block runs.
            let (key, value) = unsafe {
                (
                    CStr::from_ptr(key.as_ptr()),
                    std::slice::from_raw_parts(value.as_ptr(), len),
                )
            };
            seen.borrow_mut().push((
                key.to_string_lossy().into_owned(),
                String::from_utf8_lossy(value).into_owned(),
                found,
            ));
            // Go on with the next entry.
            Bool::YES
        }
    });
    // SAFETY: The function calls the block before it returns and does not
    // keep it.
    assert!(unsafe { Network::nw_txt_record_apply(&record, &block) });
    let mut seen = seen.borrow().clone();
    seen.sort_by(|a, b| a.0.cmp(&b.0));
    let found = nw_txt_record_find_key_t::nw_txt_record_find_key_non_empty_value;
    assert_eq!(
        seen,
        [
            ("kit".to_owned(), "rust".to_owned(), found),
            ("side".to_owned(), "native".to_owned(), found),
        ]
    );
}

/// A header can write what a method takes as an array, and the runtime
/// keeps it as one. The crates of `objc2` skip these methods.
#[test]
fn a_method_takes_an_array() {
    let bytes: [u8; 16] = [
        0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x0f, 0xed, 0xcb, 0xa9, 0x87, 0x65, 0x43,
        0x21,
    ];
    // The header writes an array of 16 bytes here. Every object of the
    // class is of a class below it that takes the pointer, and the crate
    // has the method as the object does.
    // SAFETY: The method copies the 16 bytes that the pointer leads to.
    let uuid = unsafe { NSUUID::initWithUUIDBytes(NSUUID::alloc(), bytes.as_ptr()) };
    assert_eq!(
        uuid.UUIDString().to_string(),
        "12345678-9ABC-DEF0-0FED-CBA987654321"
    );
    let mut read = [0_u8; 16];
    // SAFETY: The method writes 16 bytes, which `read` has room for.
    unsafe { uuid.getUUIDBytes(read.as_mut_ptr()) };
    assert_eq!(read, bytes);

    let curve = CAMediaTimingFunction::functionWithControlPoints(0.25, 0.5, 0.75, 1.0);
    let point = |index: usize| {
        let mut point = [0_f32; 2];
        // SAFETY: The method writes the two numbers of one point.
        unsafe { curve.getControlPointAtIndex_values(index, ArrayArgument(point.as_mut_ptr())) };
        point
    };
    assert_eq!(
        [point(0), point(1), point(2), point(3)],
        [[0.0, 0.0], [0.25, 0.5], [0.75, 1.0], [1.0, 1.0]]
    );
}

/// The functions of vDSP are in a library inside Accelerate, which only
/// lets itself be linked through the framework around it.
#[test]
fn a_function_of_a_library_inside_a_framework_is_called() {
    let (x, y) = ([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]);
    let mut dot = 0.0_f64;
    // SAFETY: Both arrays have the three numbers that the call asks for,
    // and the product has room for one.
    unsafe {
        Accelerate::vDSP_dotprD(
            NonNull::from(&x).cast(),
            1,
            NonNull::from(&y).cast(),
            1,
            NonNull::from(&mut dot),
            x.len() as _,
        );
    }
    assert_eq!(dot, 32.0);
    let mut sum = 0.0_f64;
    // SAFETY: The array has three numbers, and the sum has room for one.
    unsafe {
        Accelerate::vDSP_sveD(
            NonNull::from(&x).cast(),
            1,
            NonNull::from(&mut sum),
            x.len() as _,
        );
    }
    assert_eq!(sum, 6.0);
}

/// A crate has the protocol and not this method of it. Every type with the
/// protocol has the method through a trait: the class, and the object that
/// is only known by the protocol.
#[test]
fn a_method_that_a_protocol_of_a_crate_lacks_is_called() {
    let url = NSURL::fileURLWithPath(&NSString::from_str("/nowhere/at-all.mov"));
    // SAFETY: The method takes a URL and no options, and loads nothing.
    let asset = unsafe { AVURLAsset::URLAssetWithURL_options(&url, None) };
    let key = NSString::from_str("duration");
    // SAFETY: The method takes a key and, where it may leave an error, no
    // place for one. It does not wait for the value.
    let status = unsafe { asset.statusOfValueForKey_error(&key, std::ptr::null_mut()) };
    // Nothing has asked for the value.
    assert_eq!(status, AVKeyValueStatus::Unknown);

    let known: &ProtocolObject<dyn AVAsynchronousKeyValueLoading> =
        ProtocolObject::from_ref(&*asset);
    // SAFETY: As above, for the same object.
    let status = unsafe { known.statusOfValueForKey_error(&key, std::ptr::null_mut()) };
    assert_eq!(status, AVKeyValueStatus::Unknown);
}

/// A macro of a header that stands for a number or a text is a constant
/// with the type that C gives it. The crates of `objc2` have few of them.
#[test]
fn a_macro_is_the_constant_that_it_stands_for() {
    // `(8)`.
    let size: c_int = Foundation::NSDecimalMaxSize;
    assert_eq!(size, 8);
    // `UINT32_MAX` and `(~0ull)`.
    let most: c_uint = Network::NW_LISTENER_INFINITE_CONNECTION_LIMIT;
    assert_eq!(most, u32::MAX);
    let forever: c_ulonglong = Network::NW_FRAMER_WAKEUP_TIME_FOREVER;
    assert_eq!(forever, u64::MAX);
    // `((HRESULT)0x80000008L)`: the type that it is cast to has a sign.
    let failed: c_int = CoreFoundation::E_FAIL;
    assert_eq!(failed.cast_unsigned(), 0x8000_0008);
    // `DBL_MAX` and `DBL_EPSILON`, two macros of the library of C.
    let largest: c_double = CoreFoundation::CGFLOAT_MAX;
    assert_eq!(largest, f64::MAX);
    assert_eq!(CoreFoundation::CGFLOAT_EPSILON, f64::EPSILON);
    // `CFSTR("BytesIn")` makes a string object, which a constant of Rust
    // cannot be. The constant is its text.
    assert_eq!(SystemConfiguration::kSCNetworkConnectionBytesIn, "BytesIn");
    // A text of C keeps the zero at its end.
    #[cfg(target_os = "macos")]
    assert_eq!(
        rnkit_apple::sdk::DirectoryService::kDSStdRecordTypeUsers,
        c"dsRecTypeStandard:Users"
    );
}

/// Older systems return unsigned shorts for these getters. Both the
/// old and current ABI must produce the SDK enum for an empty asset.
#[test]
fn photos_getters_use_the_return_type_of_the_running_system() {
    use objc2_photos::PHAsset;
    use rnkit_apple::sdk::Photos::{PHAssetAdjustmentsState, PHAssetExt, PHAssetPlaybackVariation};

    if !objc2::available!(ios = 18.0, macos = 15.0) {
        return;
    }
    // SAFETY: A new in-memory asset needs no access to the photo library.
    // Both getters are public on the versions checked above.
    let (state, variation) = unsafe {
        let asset = PHAsset::new();
        (asset.adjustmentsState(), asset.playbackVariation())
    };
    assert_eq!(state, PHAssetAdjustmentsState::None);
    assert_eq!(variation, PHAssetPlaybackVariation::None);
}

/// The SDK marks this getter nullable. The upstream Rust method assumes
/// it always returns a date, even for an asset outside the photo library.
#[test]
fn a_missing_added_date_comes_back_as_none() {
    use objc2_photos::PHAsset;
    use rnkit_apple::sdk::Photos::PHAssetExt;

    if !objc2::available!(ios = 26.0, macos = 26.0) {
        return;
    }
    // SAFETY: The asset is initialized and retained during the read.
    // This reads only an in-memory object and never opens the library.
    let date = unsafe { PHAsset::new().addedDate_nullable() };
    assert!(date.is_none(), "an unsaved asset has no date of addition");
}

#[test]
fn nullable_initializer_and_dynamic_property_preserve_values() {
    use objc2_contacts::CNPhoneNumber;
    use objc2_game_kit::GKAchievement;
    use rnkit_apple::sdk::{Contacts::CNPhoneNumberExt, GameKit::GKAchievementExt};

    let digits = NSString::from_str("5550100");
    let identifier = NSString::from_str("dev.rnkit.offline-probe");
    // SAFETY: Both inputs are valid strings retained through initialization.
    // These are standalone objects. No contacts are read and no achievement
    // is submitted to Game Center.
    unsafe {
        let phone = CNPhoneNumber::initWithStringValue_nullable(CNPhoneNumber::alloc(), &digits)
            .expect("valid number");
        assert_eq!(phone.stringValue(), digits);
        let achievement = GKAchievement::initWithIdentifier(GKAchievement::alloc(), &identifier);
        assert_eq!(
            achievement.identifier_nullable().as_deref(),
            Some(&*identifier)
        );
    }
}

/// A selector can be absent, implemented as declared, or used by an unrelated
/// receiver with a different signature. Only the second is safe to dispatch.
#[cfg(target_os = "macos")]
#[allow(deprecated)]
#[test]
fn an_optional_editing_method_checks_its_real_receiver_before_dispatch() {
    use objc2::{define_class, msg_send, runtime::NSObject};
    use rnkit_apple::sdk::AppKit::NSObjectExt;
    use std::sync::atomic::{AtomicBool, Ordering};

    static CALLED: AtomicBool = AtomicBool::new(false);
    define_class!(
        // SAFETY: These subclasses inherit NSObject's thread safety and
        // initialization. They have no ivars or additional invariants.
        #[unsafe(super(NSObject))]
        #[name = "RNKitEditingReceiverForTests"]
        struct Editor;
        impl Editor {
            #[unsafe(method(commitEditing))]
            fn commit(&self) -> bool { true }
        }
    );
    define_class!(
        // SAFETY: NSObject has no implementation of this selector and the
        // receiver doesn't conform to an editing protocol. This models a
        // different API whose method happens to have the same name.
        #[unsafe(super(NSObject))]
        #[name = "RNKitUnrelatedReceiverForTests"]
        struct Other;
        impl Other {
            #[unsafe(method(commitEditing))]
            fn commit(&self) { CALLED.store(true, Ordering::Relaxed) }
        }
    );

    // SAFETY: Both subclasses inherit the plain NSObject initializer.
    let (editor, other): (Retained<Editor>, Retained<Other>) = unsafe {
        (
            msg_send![Editor::class(), new],
            msg_send![Other::class(), new],
        )
    };
    let available: &NSObject = &editor;
    let incompatible: &NSObject = &other;
    assert!(!NSObject::new().supports_commitEditing());
    assert!(available.supports_commitEditing());
    // SAFETY: Editor supplies this exact method.
    assert!(unsafe { available.commitEditing() });
    assert!(!incompatible.supports_commitEditing());
    let unexpected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // SAFETY: The generated entry point rejects incompatible receivers
        // before attempting to send the message, including in release.
        unsafe { incompatible.commitEditing() }
    }));
    assert!(unexpected.is_err());
    assert!(!CALLED.load(Ordering::Relaxed));
}

#[test]
fn optional_class_probe_does_not_load_an_unavailable_class() {
    use objc2::runtime::NSObject;
    use rnkit_apple::sdk::class_available;
    objc2::extern_class!(
        // SAFETY: This fictitious NSObject subclass is used only by name.
        // No instances are created and no messages sent.
        #[unsafe(super(NSObject))]
        #[name = "RNKitAbsentClassForSDKTests"]
        struct Absent;
    );
    assert!(class_available::<NSObject>());
    assert!(!class_available::<Absent>());
}
