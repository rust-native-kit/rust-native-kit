//! UI-thread adapters. Native objects hold only a generation-checked token.
use rnkit_list::{Change, Follow, lookup};
#[cfg(target_os = "android")]
pub mod android;
#[cfg(any(target_os = "android", test))]
mod recycler;

/// The five fields shared by the native hosts. Inserts carry the new count
/// in the fourth field, removals carry the old key and height, and moves
/// carry the old top and final index. All indices fit in a signed 32-bit row.
pub fn encode(change: Change) -> (i32, i32, i64, i32, bool) {
    match change {
        Change::Prepend {
            count,
            extent,
            preserve,
        } => (1, count as i32, extent as i64, 0, preserve),
        // Keep existing append packets. The unused delta slot marks a
        // forced jump, so every host can update its rows and offset once.
        Change::Append { count, follow } => (
            2,
            count as i32,
            0,
            i32::from(follow == Follow::Always),
            follow == Follow::WhenAtEnd,
        ),
        Change::Insert {
            index,
            count,
            preserve,
        } => (5, index as i32, 0, count as i32, preserve),
        Change::Remove {
            index,
            key,
            height,
            preserve,
        } => (6, index as i32, key as i64, i32::from(height), preserve),
        Change::Move {
            from,
            to,
            old_top,
            preserve,
        } => (7, from as i32, old_top as i64, to as i32, preserve),
        Change::Clear => (8, 0, 0, 0, false),
        Change::Update {
            index,
            top,
            delta,
            preserve,
        } => (3, index as i32, top as i64, delta, preserve),
        Change::Scroll { index, end } => (4, index as i32, 0, 0, end),
    }
}

fn decode(kind: i32, index: i32, offset: i64, delta: i32, flag: bool) -> Option<Change> {
    let index = usize::try_from(index).ok()?;
    Some(match kind {
        1 => Change::Prepend {
            count: index,
            extent: offset.try_into().ok()?,
            preserve: flag,
        },
        2 => Change::Append {
            count: index,
            follow: match (delta, flag) {
                (0, false) => Follow::Never,
                (0, true) => Follow::WhenAtEnd,
                (1, false) => Follow::Always,
                _ => return None,
            },
        },
        3 => Change::Update {
            index,
            top: offset.try_into().ok()?,
            delta,
            preserve: flag,
        },
        4 => Change::Scroll { index, end: flag },
        5 => Change::Insert {
            index,
            count: delta.try_into().ok()?,
            preserve: flag,
        },
        6 => Change::Remove {
            index,
            key: offset as u64,
            height: delta.try_into().ok()?,
            preserve: flag,
        },
        7 => Change::Move {
            from: index,
            to: delta.try_into().ok()?,
            old_top: offset.try_into().ok()?,
            preserve: flag,
        },
        8 => Change::Clear,
        _ => return None,
    })
}

/// Pixel-independent scrolling for hosts that expose a logical content offset.
/// RecyclerView anchors by adapter position instead and keeps physical pixels.
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_offset(
    token: u64,
    kind: i32,
    index: i32,
    offset: i64,
    delta: i32,
    flag: u8,
    current: f64,
    viewport: f64,
) -> f64 {
    let Some(change) = decode(kind, index, offset, delta, flag != 0) else {
        return current;
    };
    lookup(token).map_or(current, |s| s.scroll_offset(change, current, viewport))
}

#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_index(token: u64, key: u64) -> i32 {
    lookup(token)
        .and_then(|s| s.index_of(key))
        .map_or(-1, |i| i as i32)
}

/// The person pulled the list down to load it again.
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_pulled(token: u64) {
    if let Some(source) = lookup(token) {
        source.pull()
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_count(token: u64) -> i32 {
    lookup(token).map_or(0, |s| s.len() as i32)
}
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_top(token: u64, i: i32) -> i64 {
    lookup(token).map_or(0, |s| s.top(i.max(0) as usize) as i64)
}
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_at(token: u64, y: i64) -> i32 {
    lookup(token).map_or(0, |s| s.at(y.max(0) as u64) as i32)
}
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_key(token: u64, i: i32) -> u64 {
    lookup(token)
        .and_then(|s| s.key(i as usize))
        .unwrap_or_default()
}

use std::ffi::{CString, c_char};
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_text(token: u64, i: i32) -> *mut c_char {
    let Some(text) = lookup(token).and_then(|s| s.text(i as usize)) else {
        return std::ptr::null_mut();
    };
    CString::new(text)
        .unwrap_or_else(|e| {
            let bytes = e.into_vec();
            CString::new(String::from_utf8_lossy(&bytes).replace('\0', "�")).unwrap()
        })
        .into_raw()
}
/// # Safety
/// Accepts null or an outstanding string returned by rnkit_list_text exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rnkit_list_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: The caller transfers ownership of a CString from rnkit_list_text.
        drop(unsafe { CString::from_raw(text) });
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_custom(token: u64) -> u8 {
    lookup(token).is_some_and(|s| s.is_view()).into()
}
#[unsafe(no_mangle)]
pub extern "C" fn rnkit_list_recycle(token: u64, slot: u64) {
    rnkit_list::unbind_row(token, slot);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observations_round_trip_across_the_native_abi() {
        for c in [
            Change::Prepend {
                count: 2,
                extent: 40,
                preserve: true,
            },
            Change::Append {
                count: 44,
                follow: Follow::Never,
            },
            Change::Append {
                count: 2,
                follow: Follow::WhenAtEnd,
            },
            Change::Append {
                count: 1,
                follow: Follow::Always,
            },
            Change::Insert {
                index: 152,
                count: 100,
                preserve: true,
            },
            Change::Remove {
                index: 9,
                key: u64::MAX - 3,
                height: u16::MAX,
                preserve: false,
            },
            Change::Move {
                from: 509,
                to: 88,
                old_top: 1 << 44,
                preserve: true,
            },
            Change::Update {
                index: 2,
                top: 837,
                delta: -33,
                preserve: false,
            },
            Change::Scroll {
                index: 230,
                end: true,
            },
            Change::Clear,
        ] {
            let (kind, index, offset, delta, flag) = encode(c);
            assert_eq!(decode(kind, index, offset, delta, flag), Some(c));
        }
        assert!(decode(2, 1, 0, 1, true).is_none());
        assert!(decode(2, 1, 0, -1, false).is_none());
        assert!(decode(0, 0, 0, 0, true).is_none());
        assert!(decode(5, 2, 10, -1, true).is_none());
        assert!(decode(6, -1, 0, 1, false).is_none());
    }
}
