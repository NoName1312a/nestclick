//! Key names as they appear in macros, scripts and hotkeys, and the hotkeys themselves.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, VkKeyScanW, MAPVK_VK_TO_CHAR,
};

use crate::lang::tr;
use crate::model::Button;

/// A Windows virtual-key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key(pub u16);

pub const CTRL: Key = Key(0xA2);
pub const SHIFT: Key = Key(0xA0);
pub const ALT: Key = Key(0xA4);
pub const WIN: Key = Key(0x5B);

/// The first name of a code is the one the app writes; the others are accepted too.
const NAMES: &[(&str, u16)] = &[
    ("ctrl", 0xA2),
    ("strg", 0xA2),
    ("ctrl", 0x11),
    ("shift", 0xA0),
    ("umschalt", 0xA0),
    ("shift", 0x10),
    ("alt", 0xA4),
    ("alt", 0x12),
    ("win", 0x5B),
    ("rctrl", 0xA3),
    ("rshift", 0xA1),
    ("altgr", 0xA5),
    ("rwin", 0x5C),
    ("enter", 0x0D),
    ("eingabe", 0x0D),
    ("esc", 0x1B),
    ("tab", 0x09),
    ("space", 0x20),
    ("leertaste", 0x20),
    ("backspace", 0x08),
    ("rücktaste", 0x08),
    ("delete", 0x2E),
    ("entf", 0x2E),
    ("insert", 0x2D),
    ("einfg", 0x2D),
    ("home", 0x24),
    ("pos1", 0x24),
    ("end", 0x23),
    ("ende", 0x23),
    ("pageup", 0x21),
    ("bildauf", 0x21),
    ("pagedown", 0x22),
    ("bildab", 0x22),
    ("up", 0x26),
    ("hoch", 0x26),
    ("down", 0x28),
    ("runter", 0x28),
    ("left", 0x25),
    ("links", 0x25),
    ("right", 0x27),
    ("rechts", 0x27),
    ("capslock", 0x14),
    ("numlock", 0x90),
    ("scrolllock", 0x91),
    ("print", 0x2C),
    ("druck", 0x2C),
    ("pause", 0x13),
    ("menu", 0x5D),
    ("nummal", 0x6A),
    ("numplus", 0x6B),
    ("numminus", 0x6D),
    ("numkomma", 0x6E),
    ("numgeteilt", 0x6F),
    ("nummultiply", 0x6A),
    ("numdecimal", 0x6E),
    ("numdivide", 0x6F),
];

impl Key {
    pub fn parse(name: &str) -> Result<Key, String> {
        let name = name.trim().to_lowercase();
        if let Some((_, code)) = NAMES.iter().find(|(n, _)| *n == name) {
            return Ok(Key(*code));
        }
        let number = |prefix: &str| name.strip_prefix(prefix).and_then(|n| n.parse::<u16>().ok());
        if let Some(n @ 1..=24) = number("f") {
            return Ok(Key(0x6F + n));
        }
        if let Some(n @ 0..=9) = number("num") {
            return Ok(Key(0x60 + n));
        }
        if let Some(n @ 1..=254) = number("vk") {
            return Ok(Key(n));
        }
        let mut chars = name.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return Err(tr!(
                "Die Taste „{name}“ kenne ich nicht.",
                "There is no key called “{name}”."
            ));
        };
        if c.is_ascii_alphanumeric() {
            return Ok(Key(c.to_ascii_uppercase() as u16));
        }
        // Everything else depends on the keyboard layout: low byte is the key, high byte the
        // modifiers the character needs.
        let scan = VkKeyScan(c);
        match scan {
            Some((code, 0)) => Ok(Key(code)),
            Some(_) => Err(tr!(
                "„{c}“ gibt es auf deiner Tastatur nur mit Umschalt oder AltGr. Nimm dafür type \"{c}\".",
                "On your keyboard, “{c}” needs Shift or AltGr. Use type \"{c}\" instead."
            )),
            None => Err(tr!(
                "„{c}“ gibt es auf deiner Tastatur nicht. Nimm dafür type \"{c}\".",
                "Your keyboard has no “{c}”. Use type \"{c}\" instead."
            )),
        }
    }

    pub fn name(self) -> String {
        if let Some((name, _)) = NAMES.iter().find(|(_, code)| *code == self.0) {
            return (*name).to_string();
        }
        match self.0 {
            0x70..=0x87 => format!("f{}", self.0 - 0x6F),
            0x60..=0x69 => format!("num{}", self.0 - 0x60),
            0x30..=0x39 | 0x41..=0x5A => ((self.0 as u8) as char).to_ascii_lowercase().to_string(),
            code => {
                // The top bit marks a dead key such as ^ or ´.
                let c = unsafe { MapVirtualKeyW(code as u32, MAPVK_VK_TO_CHAR) } & 0x7FFF_FFFF;
                match char::from_u32(c).filter(|c| !c.is_control() && !c.is_whitespace()) {
                    // Only names that lead back to the same key.
                    Some(c) if Key::parse(&c.to_string()) == Ok(self) => {
                        c.to_lowercase().to_string()
                    }
                    _ => format!("vk{code}"),
                }
            }
        }
    }

    pub fn is_modifier(self) -> bool {
        matches!(self.0, 0x10..=0x12 | 0xA0..=0xA5 | 0x5B | 0x5C)
    }
}

#[allow(non_snake_case)]
fn VkKeyScan(c: char) -> Option<(u16, u8)> {
    let mut units = [0u16; 2];
    let [unit] = c.encode_utf16(&mut units) else {
        return None;
    };
    let scan = unsafe { VkKeyScanW(*unit) };
    (scan != -1).then(|| ((scan & 0xFF) as u16, (scan >> 8) as u8))
}

/// "ctrl+c" as single keys, in the order they are pressed.
pub fn parse_combo(text: &str) -> Result<Vec<Key>, String> {
    split_combo(text).into_iter().map(Key::parse).collect()
}

/// Splits at "+", but keeps a "+" that is the key itself ("ctrl++").
fn split_combo(text: &str) -> Vec<&str> {
    let text = text.trim();
    if text == "+" {
        return vec!["+"];
    }
    match text.strip_suffix("++") {
        Some(rest) => rest.split('+').chain(["+"]).collect(),
        None => text.split('+').collect(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Main {
    Key(Key),
    Mouse(Button),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
}

impl Mods {
    fn contains(self, other: Mods) -> bool {
        (self.ctrl || !other.ctrl)
            && (self.shift || !other.shift)
            && (self.alt || !other.alt)
            && (self.win || !other.win)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub mods: Mods,
    pub main: Main,
}

impl Hotkey {
    pub fn parse(text: &str) -> Result<Hotkey, String> {
        let mut mods = Mods::default();
        let mut parts = split_combo(text);
        let last = parts.pop().unwrap_or_default();
        for part in parts {
            match Key::parse(part)? {
                CTRL => mods.ctrl = true,
                SHIFT => mods.shift = true,
                ALT => mods.alt = true,
                WIN => mods.win = true,
                _ => {
                    return Err(tr!(
                        "„{text}“ hat mehr als eine normale Taste.",
                        "“{text}” has more than one regular key."
                    ))
                }
            }
        }
        let main = match last.trim().to_lowercase().as_str() {
            "mouse3" => Main::Mouse(Button::Middle),
            "mouse4" => Main::Mouse(Button::X1),
            "mouse5" => Main::Mouse(Button::X2),
            name => Main::Key(Key::parse(name)?),
        };
        if matches!(main, Main::Key(key) if key.is_modifier()) {
            return Err(tr!(
                "Ein Hotkey braucht eine Taste neben Strg, Umschalt, Alt oder Win.",
                "A hotkey needs a key besides Ctrl, Shift, Alt or Win."
            ));
        }
        Ok(Hotkey { mods, main })
    }

    pub fn name(&self) -> String {
        let mut text = String::new();
        for (on, name) in [
            (self.mods.ctrl, "ctrl+"),
            (self.mods.shift, "shift+"),
            (self.mods.alt, "alt+"),
            (self.mods.win, "win+"),
        ] {
            if on {
                text.push_str(name);
            }
        }
        match self.main {
            Main::Mouse(Button::X1) => text.push_str("mouse4"),
            Main::Mouse(Button::X2) => text.push_str("mouse5"),
            Main::Mouse(_) => text.push_str("mouse3"),
            Main::Key(key) => text.push_str(&key.name()),
        }
        text
    }
}

/// Which binding a key press means. Extra modifiers count only while something runs: a macro that
/// holds Shift must still be stoppable with F6, but Alt+F4 must never be taken for F4.
pub fn matching<'a, T>(
    bindings: &'a [(Hotkey, T)],
    mods: Mods,
    main: Main,
    running: bool,
) -> Option<&'a T> {
    let same_key = || bindings.iter().filter(|(hotkey, _)| hotkey.main == main);
    same_key()
        .find(|(hotkey, _)| hotkey.mods == mods)
        .or_else(|| same_key().find(|(hotkey, _)| running && mods.contains(hotkey.mods)))
        .map(|(_, target)| target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lead_back_to_the_same_key() {
        for code in (0x08..=0xFEu16).filter(|c| !matches!(c, 0x10..=0x12)) {
            let name = Key(code).name();
            assert_eq!(Key::parse(&name), Ok(Key(code)), "{name}");
        }
    }

    #[test]
    fn german_names_work() {
        assert_eq!(Key::parse("Strg"), Ok(CTRL));
        assert_eq!(Key::parse("entf"), Key::parse("delete"));
        assert_eq!(Key::parse("numdivide"), Key::parse("numgeteilt"));
        assert_eq!(Key::parse("F12"), Ok(Key(0x7B)));
        assert!(Key::parse("quatsch").is_err());
        assert!(Key::parse("f25").is_err());
    }

    #[test]
    fn combos_split_at_plus_but_keep_the_plus_key() {
        assert_eq!(split_combo("ctrl+shift+a"), ["ctrl", "shift", "a"]);
        assert_eq!(split_combo("ctrl++"), ["ctrl", "+"]);
        assert_eq!(split_combo("+"), ["+"]);
    }

    #[test]
    fn hotkeys_round_trip() {
        for text in ["f6", "ctrl+shift+f8", "mouse4", "alt+mouse3", "ctrl+x"] {
            assert_eq!(Hotkey::parse(text).unwrap().name(), text);
        }
        assert!(Hotkey::parse("ctrl").is_err());
        assert!(Hotkey::parse("a+b").is_err());
        assert!(Hotkey::parse("").is_err());
    }

    #[test]
    fn extra_modifiers_match_only_while_something_runs() {
        let bindings = [
            (Hotkey::parse("f4").unwrap(), "plain"),
            (Hotkey::parse("shift+f4").unwrap(), "shift"),
        ];
        let main = Main::Key(Key::parse("f4").unwrap());
        let shift = Mods { shift: true, ..Default::default() };
        let alt = Mods { alt: true, ..Default::default() };
        assert_eq!(matching(&bindings, Mods::default(), main, false), Some(&"plain"));
        assert_eq!(matching(&bindings, shift, main, false), Some(&"shift"));
        assert_eq!(matching(&bindings, alt, main, false), None);
        assert_eq!(matching(&bindings, alt, main, true), Some(&"plain"));
    }
}
