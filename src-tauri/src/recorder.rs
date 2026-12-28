//! Turns raw mouse and keyboard events into macro steps a person can read and edit.

use std::time::Instant;

use crate::keys::Key;
use crate::model::{Action, Button, Step};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Raw {
    Move { x: i32, y: i32 },
    Button { button: Button, down: bool, x: i32, y: i32 },
    Scroll { dx: f64, dy: f64, x: i32, y: i32 },
    Key { key: Key, down: bool },
}

/// A mouse reports up to 1000 times a second; more than one point per this many milliseconds
/// cannot be seen.
const POINT_EVERY_MS: f64 = 8.0;

/// Movement up to this many pixels while a button is down is a shaky hand and not a drag.
const SHAKE: i32 = 4;

pub struct Recorder {
    last: Instant,
    steps: Vec<Step>,
    held_keys: Vec<Key>,
    held_buttons: Vec<Button>,
    /// Points of the movement going on, and one that came too soon after the last.
    path: Vec<(f64, i32, i32)>,
    path_wait: f64,
    skipped: Option<(Instant, i32, i32)>,
}

impl Recorder {
    pub fn new(start: Instant) -> Recorder {
        Recorder {
            last: start,
            steps: Vec::new(),
            held_keys: Vec::new(),
            held_buttons: Vec::new(),
            path: Vec::new(),
            path_wait: 0.0,
            skipped: None,
        }
    }

    /// Milliseconds since the last event that was kept.
    fn gap(&mut self, at: Instant) -> f64 {
        let ms = at.saturating_duration_since(self.last).as_secs_f64() * 1000.0;
        self.last = at.max(self.last);
        // Tenths are enough and keep the file readable.
        (ms * 10.0).round() / 10.0
    }

    pub fn push(&mut self, at: Instant, raw: Raw) {
        match raw {
            Raw::Move { x, y } => self.add_move(at, x, y),
            Raw::Button { button, down, x, y } => {
                let known = self.held_buttons.contains(&button);
                if known == down {
                    return; // The release of a click from before the recording.
                }
                self.end_path();
                let wait = self.gap(at);
                if down {
                    self.held_buttons.push(button);
                    self.steps.push(Step { wait, action: Action::Down { button, x, y } });
                } else {
                    self.held_buttons.retain(|b| *b != button);
                    self.release_button(wait, button, x, y);
                }
            }
            Raw::Scroll { dx, dy, x, y } => {
                self.end_path();
                let wait = self.gap(at);
                self.steps.push(Step { wait, action: Action::Scroll { dx, dy, x, y } });
            }
            Raw::Key { key, down } => {
                let known = self.held_keys.contains(&key);
                if known == down {
                    return; // Keyboard repeat, or a release from before the recording.
                }
                self.end_path();
                let wait = self.gap(at);
                if down {
                    self.held_keys.push(key);
                    self.steps.push(Step { wait, action: Action::KeyDown { key: key.name() } });
                } else {
                    self.held_keys.retain(|k| *k != key);
                    self.release_key(wait, key);
                }
            }
        }
    }

    fn add_move(&mut self, at: Instant, x: i32, y: i32) {
        let since = at.saturating_duration_since(self.last).as_secs_f64() * 1000.0;
        if !self.path.is_empty() && since < POINT_EVERY_MS {
            self.skipped = Some((at, x, y));
            return;
        }
        self.skipped = None;
        let wait = self.gap(at);
        if self.path.is_empty() {
            self.path_wait = wait;
            self.path.push((0.0, x, y));
        } else {
            self.path.push((wait, x, y));
        }
    }

    fn end_path(&mut self) {
        // The end point always counts, or the cursor would stop short of its target.
        if let Some((at, x, y)) = self.skipped.take() {
            let wait = self.gap(at);
            self.path.push((wait, x, y));
        }
        if !self.path.is_empty() {
            let points = std::mem::take(&mut self.path);
            self.steps.push(Step { wait: self.path_wait, action: Action::Path { points } });
        }
    }

    /// Press and release right after each other become one step.
    fn release_button(&mut self, wait: f64, button: Button, x: i32, y: i32) {
        let mut hold = wait;
        let mut from = self.steps.len();
        if let Some(Step { wait: before, action: Action::Path { points } }) = self.steps.last() {
            hold += before + points.iter().map(|p| p.0).sum::<f64>();
            from -= 1;
        }
        let shaky = |px: i32, py: i32| {
            self.steps[from..].iter().all(|step| match &step.action {
                Action::Path { points } => points
                    .iter()
                    .all(|p| (p.1 - px).abs() <= SHAKE && (p.2 - py).abs() <= SHAKE),
                _ => true,
            })
        };
        if let Some(Step { wait, action: Action::Down { button: b, x: px, y: py } }) =
            from.checked_sub(1).and_then(|i| self.steps.get(i))
        {
            let near = (x - px).abs() <= SHAKE && (y - py).abs() <= SHAKE;
            if *b == button && near && shaky(*px, *py) {
                let hold = (hold * 10.0).round() / 10.0;
                let step = Step { wait: *wait, action: Action::Click { button, x: *px, y: *py, hold } };
                self.steps.truncate(from - 1);
                self.steps.push(step);
                return;
            }
        }
        self.steps.push(Step { wait, action: Action::Up { button, x, y } });
    }

    fn release_key(&mut self, hold: f64, key: Key) {
        let name = key.name();
        if let Some(Step { wait, action: Action::KeyDown { key: pressed } }) = self.steps.last() {
            if *pressed == name {
                let step = Step { wait: *wait, action: Action::Key { key: name, hold } };
                self.steps.pop();
                self.steps.push(step);
                return;
            }
        }
        self.steps.push(Step { wait: hold, action: Action::KeyUp { key: name } });
    }

    pub fn count(&self) -> usize {
        self.steps.len() + usize::from(!self.path.is_empty())
    }

    pub fn finish(mut self) -> Vec<Step> {
        self.end_path();
        for key in std::mem::take(&mut self.held_keys) {
            let name = key.name();
            if key.is_modifier() {
                // Belongs to the hotkey that ended the recording.
                let last = self
                    .steps
                    .iter()
                    .rposition(|s| matches!(&s.action, Action::KeyDown { key } if *key == name));
                if let Some(last) = last {
                    self.steps.remove(last);
                }
            } else {
                self.steps.push(Step { wait: 0.0, action: Action::KeyUp { key: name } });
            }
        }
        self.steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn record(events: &[(u64, Raw)]) -> Vec<Step> {
        let start = Instant::now();
        let mut recorder = Recorder::new(start);
        for (ms, raw) in events {
            recorder.push(start + Duration::from_millis(*ms), *raw);
        }
        recorder.finish()
    }

    fn button(down: bool, x: i32, y: i32) -> Raw {
        Raw::Button { button: Button::Left, down, x, y }
    }

    fn key(name: &str, down: bool) -> Raw {
        Raw::Key { key: Key::parse(name).unwrap(), down }
    }

    #[test]
    fn a_shaky_click_is_one_step() {
        let steps = record(&[
            (100, button(true, 50, 60)),
            (120, Raw::Move { x: 51, y: 60 }),
            (150, button(false, 51, 61)),
        ]);
        let click = Action::Click { button: Button::Left, x: 50, y: 60, hold: 50.0 };
        assert_eq!(steps, [Step { wait: 100.0, action: click }]);
    }

    #[test]
    fn a_drag_stays_a_drag() {
        let steps = record(&[
            (0, button(true, 0, 0)),
            (20, Raw::Move { x: 100, y: 0 }),
            (40, Raw::Move { x: 200, y: 0 }),
            (60, button(false, 200, 0)),
        ]);
        assert!(matches!(steps[0].action, Action::Down { .. }));
        assert_eq!(
            steps[1],
            Step { wait: 20.0, action: Action::Path { points: vec![(0.0, 100, 0), (20.0, 200, 0)] } }
        );
        assert_eq!(
            steps[2],
            Step { wait: 20.0, action: Action::Up { button: Button::Left, x: 200, y: 0 } }
        );
    }

    #[test]
    fn movement_is_thinned_but_ends_on_the_last_point() {
        let events: Vec<_> = (0..100).map(|i| (i, Raw::Move { x: i as i32, y: 0 })).collect();
        let steps = record(&events);
        let [Step { action: Action::Path { points }, .. }] = &steps[..] else { panic!("{steps:?}") };
        assert!((12..=15).contains(&points.len()), "{}", points.len());
        assert_eq!(points.last().unwrap().1, 99);
        assert!((points.iter().map(|p| p.0).sum::<f64>() - 99.0).abs() < 0.5);
    }

    #[test]
    fn overlapping_keys_keep_their_order() {
        let steps = record(&[
            (0, key("shift", true)),
            (10, key("a", true)),
            (20, key("a", true)),
            (30, key("a", false)),
            (40, key("shift", false)),
            (90, key("b", true)),
            (95, key("b", false)),
        ]);
        let expected = [
            Step { wait: 0.0, action: Action::KeyDown { key: "shift".into() } },
            Step { wait: 10.0, action: Action::Key { key: "a".into(), hold: 20.0 } },
            Step { wait: 10.0, action: Action::KeyUp { key: "shift".into() } },
            Step { wait: 50.0, action: Action::Key { key: "b".into(), hold: 5.0 } },
        ];
        assert_eq!(steps, expected);
    }

    #[test]
    fn leftovers_of_the_hotkeys_are_dropped() {
        let steps = record(&[
            (0, key("ctrl", false)),
            (5, button(false, 0, 0)),
            (10, key("a", true)),
            (20, key("a", false)),
            (30, key("ctrl", true)),
        ]);
        assert_eq!(steps.len(), 1);
    }
}
