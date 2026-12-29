//! Everything the app stores. The same shapes go to the window (`src/lib/types.ts`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::lang::{tr, Language};

pub const MIN_INTERVAL_MS: f64 = 1.0;
pub const MAX_INTERVAL_MS: f64 = 3_600_000.0;
/// Leaves room for holding the key and letting it go.
pub const MIN_AFK_INTERVAL_MS: f64 = 100.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    #[default]
    Left,
    Right,
    Middle,
    X1,
    X2,
}

/// Physical pixels on the virtual desktop. Monitors left of the main one have negative values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Rgb(pub [u8; 3]);

impl TryFrom<String> for Rgb {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let wrong = || {
            tr!(
                "„{text}“ ist keine Farbe. Richtig ist zum Beispiel #ff8800.",
                "“{text}” is not a color. A correct one is #ff8800, for example."
            )
        };
        let hex = text.strip_prefix('#').ok_or_else(wrong)?;
        if hex.len() != 6 {
            return Err(wrong());
        }
        let value = u32::from_str_radix(hex, 16).map_err(|_| wrong())?;
        Ok(Rgb([(value >> 16) as u8, (value >> 8) as u8, value as u8]))
    }
}

impl From<Rgb> for String {
    fn from(Rgb([r, g, b]): Rgb) -> String {
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}

impl Rgb {
    /// True when no channel is further away than `tolerance`.
    pub fn near(self, other: Rgb, tolerance: u8) -> bool {
        self.0
            .iter()
            .zip(other.0)
            .all(|(a, b)| a.abs_diff(b) <= tolerance)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Clicker {
    pub id: String,
    pub name: String,
    pub hotkey: Option<String>,
    pub interval_ms: f64,
    /// Set: every gap is random between `interval_ms` and this.
    pub interval_max_ms: Option<f64>,
    pub button: Button,
    pub double: bool,
    /// Not set: click wherever the cursor is.
    pub point: Option<Point>,
    /// Random distance from `point` in pixels.
    pub spread: u32,
    /// 0 = until stopped.
    pub limit: u64,
}

impl Default for Clicker {
    fn default() -> Self {
        Clicker {
            id: String::new(),
            name: String::new(),
            hotkey: None,
            interval_ms: 100.0,
            interval_max_ms: None,
            button: Button::Left,
            double: false,
            point: None,
            spread: 0,
            limit: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Macro {
    pub id: String,
    pub name: String,
    pub hotkey: Option<String>,
    pub steps: Vec<Step>,
    pub speed: f64,
    /// 0 = until stopped.
    pub repeat: u32,
}

impl Default for Macro {
    fn default() -> Self {
        Macro {
            id: String::new(),
            name: String::new(),
            hotkey: None,
            steps: Vec::new(),
            speed: 1.0,
            repeat: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// Milliseconds before the action.
    pub wait: f64,
    #[serde(flatten)]
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    /// Recorded movement: milliseconds since the previous point, x, y.
    Path { points: Vec<(f64, i32, i32)> },
    Move { x: i32, y: i32 },
    Click { button: Button, x: i32, y: i32, hold: f64 },
    Down { button: Button, x: i32, y: i32 },
    Up { button: Button, x: i32, y: i32 },
    /// In wheel notches; positive is up or right.
    Scroll { dx: f64, dy: f64, x: i32, y: i32 },
    Key { key: String, hold: f64 },
    KeyDown { key: String },
    KeyUp { key: String },
    Text { text: String },
    WaitImage { image: String, timeout: f64 },
    ClickImage { image: String, button: Button, timeout: f64 },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Script {
    pub id: String,
    pub name: String,
    pub hotkey: Option<String>,
    pub text: String,
}

/// A small picture to look for. The pixels are in `images/<id>.png`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Image {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// How far each colour channel may be off.
    pub tolerance: u8,
    /// Percent of the pixels that must match.
    pub min_match: f64,
    /// Not set: search all monitors.
    pub region: Option<Rect>,
    /// Click point inside the picture. Not set: the middle.
    pub click: Option<Point>,
}

impl Default for Image {
    fn default() -> Self {
        Image {
            id: String::new(),
            name: String::new(),
            width: 0,
            height: 0,
            tolerance: 20,
            min_match: 92.0,
            region: None,
            click: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Watch {
    Image { image: String },
    Pixel { x: i32, y: i32, color: Rgb, tolerance: u8 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Reaction {
    Click { button: Button },
    Run { kind: Kind, id: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Trigger {
    pub id: String,
    pub name: String,
    pub hotkey: Option<String>,
    pub watch: Watch,
    pub reaction: Reaction,
    pub cooldown_ms: f64,
    pub every_ms: f64,
}

impl Default for Trigger {
    fn default() -> Self {
        Trigger {
            id: String::new(),
            name: String::new(),
            hotkey: None,
            watch: Watch::Image { image: String::new() },
            reaction: Reaction::Click { button: Button::Left },
            cooldown_ms: 1000.0,
            every_ms: 150.0,
        }
    }
}

/// Presses a key now and then, so that a game or a page does not think nobody is there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Afk {
    pub id: String,
    pub name: String,
    pub hotkey: Option<String>,
    pub key: String,
    pub interval_ms: f64,
}

impl Default for Afk {
    fn default() -> Self {
        Afk {
            id: String::new(),
            name: String::new(),
            hotkey: None,
            key: "space".into(),
            interval_ms: 60_000.0,
        }
    }
}

/// The things that can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Clicker,
    Macro,
    Script,
    Afk,
    Trigger,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub language: Language,
    /// "system", "light" or "dark".
    pub theme: String,
    pub close_to_tray: bool,
    pub as_admin: bool,
    pub record_hotkey: Option<String>,
    pub pause_hotkey: Option<String>,
    pub panic_hotkey: Option<String>,
    pub capture_hotkey: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: Language::System,
            theme: "dark".into(),
            close_to_tray: true,
            as_admin: false,
            record_hotkey: Some("f7".into()),
            pause_hotkey: Some("f9".into()),
            panic_hotkey: Some("f10".into()),
            capture_hotkey: Some("ctrl+shift+f8".into()),
        }
    }
}

/// The test of the user's own click speed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClickTest {
    /// How long a test takes.
    pub seconds: u32,
    /// The most clicks so far, for each length in seconds.
    pub bests: BTreeMap<u32, u32>,
}

impl Default for ClickTest {
    fn default() -> Self {
        ClickTest { seconds: 5, bests: BTreeMap::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Data {
    pub clickers: Vec<Clicker>,
    pub macros: Vec<Macro>,
    pub scripts: Vec<Script>,
    pub afks: Vec<Afk>,
    pub images: Vec<Image>,
    pub triggers: Vec<Trigger>,
    pub click_test: ClickTest,
    pub settings: Settings,
}

/// One entry on its way between the window and the file.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "item", rename_all = "lowercase")]
pub enum Entry {
    Clicker(Clicker),
    Macro(Macro),
    Script(Script),
    Afk(Afk),
    Image(Image),
    Trigger(Trigger),
}

fn finite(value: f64, low: f64, high: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        low
    }
}

impl Entry {
    /// Brings every number into its allowed range, whatever the window or the file says.
    pub fn checked(mut self) -> Self {
        match &mut self {
            Entry::Clicker(c) => {
                c.interval_ms = finite(c.interval_ms, MIN_INTERVAL_MS, MAX_INTERVAL_MS);
                c.interval_max_ms = c
                    .interval_max_ms
                    .map(|max| finite(max, c.interval_ms, MAX_INTERVAL_MS));
                c.spread = c.spread.min(2000);
            }
            Entry::Macro(m) => {
                m.speed = finite(m.speed, 0.1, 10.0);
                for step in &mut m.steps {
                    step.wait = finite(step.wait, 0.0, MAX_INTERVAL_MS);
                }
            }
            Entry::Image(i) => i.min_match = finite(i.min_match, 50.0, 100.0),
            Entry::Trigger(t) => {
                t.cooldown_ms = finite(t.cooldown_ms, 0.0, MAX_INTERVAL_MS);
                t.every_ms = finite(t.every_ms, 50.0, 60_000.0);
            }
            Entry::Afk(a) => {
                a.interval_ms = finite(a.interval_ms, MIN_AFK_INTERVAL_MS, MAX_INTERVAL_MS);
            }
            Entry::Script(_) => {}
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_survives_saving() {
        let step = Step {
            wait: 12.5,
            action: Action::Click { button: Button::Right, x: -40, y: 7, hold: 30.0 },
        };
        let text = serde_json::to_string(&step).unwrap();
        assert_eq!(
            text,
            r#"{"wait":12.5,"type":"click","button":"right","x":-40,"y":7,"hold":30.0}"#
        );
        assert_eq!(serde_json::from_str::<Step>(&text).unwrap(), step);
    }

    #[test]
    fn old_files_without_new_fields_still_load() {
        let data: Data = serde_json::from_str(r#"{"clickers":[{"id":"a","name":"X"}]}"#).unwrap();
        assert_eq!(data.clickers[0].interval_ms, 100.0);
        assert_eq!(data.afks, []);
        assert_eq!(data.settings, Settings::default());
    }

    #[test]
    fn colours_are_hex_and_nothing_else() {
        assert_eq!(Rgb::try_from("#ff8800".to_string()).unwrap(), Rgb([255, 136, 0]));
        assert_eq!(String::from(Rgb([255, 136, 0])), "#ff8800");
        for wrong in ["ff8800", "#ff88", "#gg8800", ""] {
            assert!(Rgb::try_from(wrong.to_string()).is_err(), "{wrong}");
        }
        assert!(Rgb([10, 10, 10]).near(Rgb([12, 8, 10]), 2));
        assert!(!Rgb([10, 10, 10]).near(Rgb([13, 10, 10]), 2));
    }

    #[test]
    fn out_of_range_numbers_are_pulled_back() {
        let Entry::Clicker(c) = (Entry::Clicker(Clicker {
            interval_ms: 0.0,
            interval_max_ms: Some(0.5),
            ..Default::default()
        }))
        .checked() else {
            unreachable!()
        };
        assert_eq!((c.interval_ms, c.interval_max_ms), (1.0, Some(1.0)));
        let Entry::Macro(m) = (Entry::Macro(Macro { speed: f64::NAN, ..Default::default() })).checked()
        else {
            unreachable!()
        };
        assert_eq!(m.speed, 0.1);
        let Entry::Afk(a) = (Entry::Afk(Afk { interval_ms: 3.0, ..Default::default() })).checked()
        else {
            unreachable!()
        };
        assert_eq!(a.interval_ms, 100.0);
    }
}
