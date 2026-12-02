//! `ImGui::GetKeyName` and `ImGui::GetKeyChordName` (`imgui.cpp`): the untranslated key names and the chord
//! spelling, generated from the reference dump (`rust/tools/ranges/key_names.txt`).

/// `ImGuiKey_NamedKey_BEGIN`: where the named range starts.
pub const NAMED_KEY_BEGIN: u32 = 512;

/// `ImGuiKey_NamedKey_END`: one past the last named key.
pub const NAMED_KEY_END: u32 = 667;

/// The names of the named range, in `ImGuiKey` order.
pub const KEY_NAMES: [&str; 155] = [
    "Tab",
    "LeftArrow",
    "RightArrow",
    "UpArrow",
    "DownArrow",
    "PageUp",
    "PageDown",
    "Home",
    "End",
    "Insert",
    "Delete",
    "Backspace",
    "Space",
    "Enter",
    "Escape",
    "LeftCtrl",
    "LeftShift",
    "LeftAlt",
    "LeftSuper",
    "RightCtrl",
    "RightShift",
    "RightAlt",
    "RightSuper",
    "Menu",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "A",
    "B",
    "C",
    "D",
    "E",
    "F",
    "G",
    "H",
    "I",
    "J",
    "K",
    "L",
    "M",
    "N",
    "O",
    "P",
    "Q",
    "R",
    "S",
    "T",
    "U",
    "V",
    "W",
    "X",
    "Y",
    "Z",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "F16",
    "F17",
    "F18",
    "F19",
    "F20",
    "F21",
    "F22",
    "F23",
    "F24",
    "Apostrophe",
    "Comma",
    "Minus",
    "Period",
    "Slash",
    "Semicolon",
    "Equal",
    "LeftBracket",
    "Backslash",
    "RightBracket",
    "GraveAccent",
    "CapsLock",
    "ScrollLock",
    "NumLock",
    "PrintScreen",
    "Pause",
    "Keypad0",
    "Keypad1",
    "Keypad2",
    "Keypad3",
    "Keypad4",
    "Keypad5",
    "Keypad6",
    "Keypad7",
    "Keypad8",
    "Keypad9",
    "KeypadDecimal",
    "KeypadDivide",
    "KeypadMultiply",
    "KeypadSubtract",
    "KeypadAdd",
    "KeypadEnter",
    "KeypadEqual",
    "AppBack",
    "AppForward",
    "Oem102",
    "GamepadStart",
    "GamepadBack",
    "GamepadFaceLeft",
    "GamepadFaceRight",
    "GamepadFaceUp",
    "GamepadFaceDown",
    "GamepadDpadLeft",
    "GamepadDpadRight",
    "GamepadDpadUp",
    "GamepadDpadDown",
    "GamepadL1",
    "GamepadR1",
    "GamepadL2",
    "GamepadR2",
    "GamepadL3",
    "GamepadR3",
    "GamepadLStickLeft",
    "GamepadLStickRight",
    "GamepadLStickUp",
    "GamepadLStickDown",
    "GamepadRStickLeft",
    "GamepadRStickRight",
    "GamepadRStickUp",
    "GamepadRStickDown",
    "MouseLeft",
    "MouseRight",
    "MouseMiddle",
    "MouseX1",
    "MouseX2",
    "MouseWheelX",
    "MouseWheelY",
    "ModCtrl",
    "ModShift",
    "ModAlt",
    "ModSuper",
];

/// `ImGuiMod_Mask_`: the four modifier flags.
pub const MOD_MASK: u32 = 0xF000;

/// The modifiers a chord can carry, in the order the reference prints them.
pub const MOD_CTRL: u32 = 1 << 12;
pub const MOD_SHIFT: u32 = 1 << 13;
pub const MOD_ALT: u32 = 1 << 14;
pub const MOD_SUPER: u32 = 1 << 15;

/// `ConvertSingleModFlagToKey`: a lone modifier flag shows the left key of that pair.
pub(crate) fn convert_single_mod_flag_to_key(key: u32) -> u32 {
    match key {
        MOD_CTRL => 527,
        MOD_SHIFT => 528,
        MOD_ALT => 529,
        MOD_SUPER => 530,
        other => other,
    }
}

/// `FixupKeyChord`: a chord whose key is a left or right modifier also carries that modifier's flag,
/// so `LeftCtrl` and `Ctrl` name the same chord.
pub(crate) fn fixup_key_chord(key_chord: u32) -> u32 {
    let key = key_chord & !MOD_MASK;
    let flag = match key {
        527 | 531 => MOD_CTRL,
        528 | 532 => MOD_SHIFT,
        529 | 533 => MOD_ALT,
        530 | 534 => MOD_SUPER,
        _ => 0,
    };
    key_chord | flag
}

/// `GetKeyName`: the untranslated name of a key.
pub fn key_name(mut key: u32) -> &'static str {
    if key == 0 {
        return "None";
    }
    if key & MOD_MASK != 0 {
        key = convert_single_mod_flag_to_key(key);
    }
    if !(NAMED_KEY_BEGIN..NAMED_KEY_END).contains(&key) {
        return "Unknown";
    }
    KEY_NAMES[(key - NAMED_KEY_BEGIN) as usize]
}

/// `GetKeyChordName`: the chord spelled as `Ctrl+Shift+Alt+Super+` plus the key, without a trailing `+`
/// when the chord is only modifiers.
pub fn key_chord_name(chord: u32) -> String {
    let mut chord = chord;
    let key = chord & !MOD_MASK;
    // A left or right modifier paired with its own flag would print twice.
    if (527..=530).contains(&key) {
        let flag = match key {
            527 => MOD_CTRL,
            528 => MOD_SHIFT,
            529 => MOD_ALT,
            _ => MOD_SUPER,
        };
        chord &= !flag;
    }
    let mut out = String::new();
    if chord & MOD_CTRL != 0 {
        out.push_str("Ctrl+");
    }
    if chord & MOD_SHIFT != 0 {
        out.push_str("Shift+");
    }
    if chord & MOD_ALT != 0 {
        out.push_str("Alt+");
    }
    if chord & MOD_SUPER != 0 {
        out.push_str("Super+");
    }
    if key != 0 || chord == 0 {
        out.push_str(key_name(key));
    }
    if key == 0 && chord != 0 && out.ends_with('+') {
        out.pop();
    }
    out
}
