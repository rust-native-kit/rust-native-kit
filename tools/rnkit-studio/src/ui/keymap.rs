//! Shared profile, platform-specific physical keycodes.
use super::platform;
pub(super) use rnkit_studio::keymap::{
    ALT, Action, CTRL, Profile, SHIFT, Shortcut, bindings, hint, lookup,
};

#[cfg(target_os = "macos")]
pub(super) use rnkit_studio::keymap::CMD;
const PROFILE: &str = "org.rnkit.studio.keymap";
pub(super) fn load() -> Profile {
    if platform::read(PROFILE) == 1 {
        Profile::Blender
    } else {
        Profile::Unity
    }
}
pub(super) fn store(profile: Profile) {
    platform::write(PROFILE, u16::from(profile == Profile::Blender));
}
// Physical controls go to the project's existing Bindings and ActionMap.
// Keep navigation, text entry and system combinations out of this table.
pub(super) fn game_key(name: &str) -> Option<rnkit_game::bevy::prelude::KeyCode> {
    use rnkit_game::bevy::prelude::KeyCode::*;
    Some(match name {
        "A" => KeyA,
        "B" => KeyB,
        "C" => KeyC,
        "D" => KeyD,
        "E" => KeyE,
        "F" => KeyF,
        "G" => KeyG,
        "H" => KeyH,
        "I" => KeyI,
        "J" => KeyJ,
        "K" => KeyK,
        "L" => KeyL,
        "M" => KeyM,
        "N" => KeyN,
        "O" => KeyO,
        "P" => KeyP,
        "Q" => KeyQ,
        "R" => KeyR,
        "S" => KeyS,
        "T" => KeyT,
        "U" => KeyU,
        "V" => KeyV,
        "W" => KeyW,
        "X" => KeyX,
        "Y" => KeyY,
        "Z" => KeyZ,
        "0" => Digit0,
        "Num 0" => Numpad0,
        "1" => Digit1,
        "Num 1" => Numpad1,
        "2" => Digit2,
        "Num 2" => Numpad2,
        "3" => Digit3,
        "Num 3" => Numpad3,
        "4" => Digit4,
        "Num 4" => Numpad4,
        "5" => Digit5,
        "Num 5" => Numpad5,
        "6" => Digit6,
        "Num 6" => Numpad6,
        "7" => Digit7,
        "Num 7" => Numpad7,
        "8" => Digit8,
        "Num 8" => Numpad8,
        "9" => Digit9,
        "Num 9" => Numpad9,
        "Esc" => Escape,
        "Space" => Space,
        "↩" => Enter,
        "Shift" => ShiftLeft,
        "Right Shift" => ShiftRight,
        "Backspace" => Backspace,
        "Delete" => Delete,
        "Left" => ArrowLeft,
        "Right" => ArrowRight,
        "Up" => ArrowUp,
        "Down" => ArrowDown,
        "F2" => F2,
        "F3" => F3,
        "F5" => F5,
        "Home" => Home,
        "Num ." => NumpadDecimal,
        "." => Period,
        "-" => Minus,
        _ => return None,
    })
}

// Physical letter positions keep navigation working with a Korean input
// source. Native text editing is filtered before this function is called.
#[cfg(target_os = "macos")]
pub(super) fn physical(code: u16) -> &'static str {
    match code {
        0 => "A",
        1 => "S",
        2 => "D",
        3 => "F",
        4 => "H",
        5 => "G",
        6 => "Z",
        7 => "X",
        8 => "C",
        9 => "V",
        11 => "B",
        12 => "Q",
        13 => "W",
        14 => "E",
        15 => "R",
        16 => "Y",
        17 => "T",
        18 => "1",
        19 => "2",
        20 => "3",
        21 => "4",
        22 => "6",
        23 => "5",
        25 => "9",
        26 => "7",
        27 => "-",
        28 => "8",
        29 => "0",
        31 => "O",
        32 => "U",
        34 => "I",
        35 => "P",
        36 | 76 => "↩",
        37 => "L",
        38 => "J",
        40 => "K",
        45 => "N",
        46 => "M",
        47 => ".",
        48 => "Tab",
        49 => "Space",
        51 => "Backspace",
        53 => "Esc",
        65 => "Num .",
        78 => "-",
        82 => "Num 0",
        83 => "Num 1",
        84 => "Num 2",
        85 => "Num 3",
        86 => "Num 4",
        87 => "Num 5",
        88 => "Num 6",
        89 => "Num 7",
        91 => "Num 8",
        92 => "Num 9",
        96 => "F5",
        99 => "F3",
        115 => "Home",
        117 => "Delete",
        120 => "F2",
        123 => "Left",
        124 => "Right",
        125 => "Down",
        126 => "Up",
        _ => "",
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    #[test]
    fn shortcuts_have_a_matching_physical_key() {
        for profile in [Profile::Unity, Profile::Blender] {
            for b in bindings(profile).filter(|b| !b.key.is_empty()) {
                assert!(
                    (0..128).any(|code| physical(code) == b.key),
                    "unreachable {}",
                    b.hint()
                );
            }
        }
    }
}

// Letters are VK codes, not translated characters from the active IME.
// Keep the keypad distinct for the three orthographic view commands.
#[cfg(any(windows, test))]
pub(super) fn virtual_key(code: i32) -> &'static str {
    const LETTERS: [&str; 26] = [
        "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
        "S", "T", "U", "V", "W", "X", "Y", "Z",
    ];
    const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    const NUMPAD: [&str; 10] = [
        "Num 0", "Num 1", "Num 2", "Num 3", "Num 4", "Num 5", "Num 6", "Num 7", "Num 8", "Num 9",
    ];
    match code {
        0x41..=0x5a => LETTERS[(code - 0x41) as usize],
        0x30..=0x39 => DIGITS[(code - 0x30) as usize],
        0x60..=0x69 => NUMPAD[(code - 0x60) as usize],
        0x08 => "Backspace",
        0x09 => "Tab",
        0x0d => "↩",
        0x1b => "Esc",
        0x20 => "Space",
        0x24 => "Home",
        0x25 => "Left",
        0x26 => "Up",
        0x27 => "Right",
        0x28 => "Down",
        0x2e => "Delete",
        0x6d | 0xbd => "-",
        0x6e => "Num .",
        0xbe => ".",
        0x71 => "F2",
        0x72 => "F3",
        0x74 => "F5",
        _ => "",
    }
}

#[test]
fn windows_key_codes_reach_both_profiles() {
    use rnkit_studio::keymap::{Keyboard, bindings_for, lookup_for};
    for profile in [Profile::Unity, Profile::Blender] {
        for b in bindings_for(profile, Keyboard::Windows).filter(|b| !b.key.is_empty()) {
            let vk = (0..=255)
                .find(|code| virtual_key(*code) == b.key)
                .expect(b.key);
            assert_eq!(
                lookup_for(profile, Keyboard::Windows, virtual_key(vk), b.modifiers),
                Some(b.action)
            );
        }
    }
    assert_eq!(virtual_key(0x31), "1");
    assert_eq!(virtual_key(0x61), "Num 1");
    assert_eq!(virtual_key(0xe5), "");
}
