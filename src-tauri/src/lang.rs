//! German or English. Both versions of a text stand next to each other where it is used.

#[cfg(not(test))]
use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    De,
    En,
    /// German on a German Windows, otherwise English.
    #[default]
    #[serde(other)]
    System,
}

#[cfg(not(test))]
static CHOSEN: AtomicU8 = AtomicU8::new(Language::System as u8);

#[cfg(not(test))]
pub fn choose(language: Language) {
    CHOSEN.store(language as u8, Ordering::Relaxed);
}

#[cfg(not(test))]
pub fn german() -> bool {
    match CHOSEN.load(Ordering::Relaxed) {
        chosen if chosen == Language::De as u8 => true,
        chosen if chosen == Language::En as u8 => false,
        _ => system_is_german(),
    }
}

pub fn system_is_german() -> bool {
    const LANG_GERMAN: u16 = 0x07;
    // The low ten bits are the language, the rest is the country.
    unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() & 0x3FF == LANG_GERMAN }
}

pub fn t(german: &'static str, english: &'static str) -> &'static str {
    if self::german() {
        german
    } else {
        english
    }
}

/// `format!` with a German and an English text.
macro_rules! tr {
    ($german:literal, $english:literal $(, $value:expr)* $(,)?) => {
        if $crate::lang::german() {
            format!($german $(, $value)*)
        } else {
            format!($english $(, $value)*)
        }
    };
}
pub(crate) use tr;

// Tests run side by side, so each has a language of its own. They start in German.
#[cfg(test)]
thread_local!(static GERMAN: std::cell::Cell<bool> = const { std::cell::Cell::new(true) });

#[cfg(test)]
pub fn choose(language: Language) {
    GERMAN.set(match language {
        Language::System => system_is_german(),
        chosen => chosen == Language::De,
    });
}

#[cfg(test)]
pub fn german() -> bool {
    GERMAN.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_follow_the_language() {
        let name = "OK";
        assert_eq!(tr!("„{name}“ fehlt {}.", "“{name}” is missing {}.", 1), "„OK“ fehlt 1.");
        choose(Language::En);
        assert_eq!(tr!("„{name}“ fehlt {}.", "“{name}” is missing {}.", 1), "“OK” is missing 1.");
        assert_eq!(t("ja", "yes"), "yes");
    }

    #[test]
    fn an_unknown_language_means_that_of_windows() {
        for (text, language) in
            [("\"de\"", Language::De), ("\"en\"", Language::En), ("\"fr\"", Language::System)]
        {
            assert_eq!(serde_json::from_str::<Language>(text).unwrap(), language);
        }
    }
}
