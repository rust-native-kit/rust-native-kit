//! Verify instance methods on primitive values, including mutation. No raw
//! Swift object layouts are shared with Rust.
#![cfg(all(feature = "Swift", any(target_os = "ios", target_os = "macos")))]

use rnkit_swift_sdk::{Swift, SwiftHasher};

#[test]
fn empty_unicode_combining_scalar_and_embedded_null_preserve_bytes() {
    for (text, count) in [("", 0), ("애랑", 2), ("e\u{301}", 1), ("🧑‍💻\0a", 3)] {
        // SAFETY: The Swift receiver owns a valid UTF-8 copy on this thread.
        unsafe {
            let mut owned = String::from(text);
            let value = Swift::String::from_rust(&owned).unwrap();
            owned.clear();
            assert_eq!(value.to_rust().unwrap(), text);
            assert_eq!(value.count().unwrap(), count);
            assert_eq!(value.uppercased().unwrap(), text.to_uppercase());
            let mut first = SwiftHasher::begin();
            let mut second = Swift::Hasher::new().unwrap();
            value.hash_into(&mut first).unwrap();
            value.hash_into(&mut second).unwrap();
            assert_eq!(first.finish(), second.finalize().unwrap());
            assert_eq!(first.finish(), value.hash_value().unwrap());
        }
    }
}

#[test]
fn mutation_integer_bounds_and_float_bits() {
    // SAFETY: These standard library operations are total for all values
    // below, including Int.min.magnitude (an unsigned result).
    unsafe {
        let mut flag = Swift::Bool::from_rust(false).unwrap();
        flag.toggle().unwrap();
        assert!(flag.to_rust().unwrap());
        flag.toggle().unwrap();
        assert!(!flag.to_rust().unwrap());
        for number in [isize::MIN, -1, 0, 42, isize::MAX] {
            let value = Swift::Int::from_rust(number).unwrap();
            assert_eq!(value.to_rust().unwrap(), number);
            assert_eq!(
                value.nonzero_bit_count().unwrap(),
                number.count_ones() as isize
            );
            assert_eq!(value.magnitude().unwrap(), number.unsigned_abs());
        }
        for n in [
            -0.0,
            3.125,
            f64::NEG_INFINITY,
            f64::from_bits(0x7ff8_0000_0000_0123),
        ] {
            let value = Swift::Double::from_rust(n).unwrap();
            assert_eq!(value.to_rust().unwrap().to_bits(), n.to_bits());
            assert_eq!(value.is_na_n().unwrap(), n.is_nan());
        }
    }
}

#[cfg(feature = "Foundation")]
#[test]
fn foundation_initializers_return_live_receivers() {
    use rnkit_swift_sdk::Foundation::{Data, Date, UUID};
    // SAFETY: Valid bounded byte counts and indices, finite dates and
    // well-formed UTF-8. UUID's failable initializer accepts arbitrary text.
    unsafe {
        let mut data = Data::new_repeating_count(0xA5, 4).unwrap();
        data.insert_at(0, 2).unwrap();
        assert_eq!(data.to_rust().unwrap(), [0xa5, 0xa5, 0, 0xa5, 0xa5]);
        let mut date = Date::new_time_interval_since1970(1_800_000_000.25).unwrap();
        date.add_time_interval(3.5).unwrap();
        assert_eq!(date.to_rust().unwrap().0, 1_800_000_003.75);
        let uuid = UUID::new().unwrap();
        let text = uuid.uuid_string().unwrap();
        let again = UUID::new_uuid_string(&text).unwrap().unwrap();
        assert_eq!(uuid.to_rust().unwrap(), again.to_rust().unwrap());
        assert!(UUID::new_uuid_string("no-uuid").unwrap().is_none());
    }
}

#[cfg(feature = "CryptoKit")]
#[test]
fn cryptokit_value_survives_dropping_the_size() {
    use rnkit_swift_sdk::CryptoKit::{SymmetricKey, SymmetricKeySize};
    // SAFETY: The framework's standard size is valid for initialization.
    unsafe {
        let key = SymmetricKey::new_size(&SymmetricKeySize::bits256().unwrap()).unwrap();
        assert_eq!(key.bit_count().unwrap(), 256);
    }
}
