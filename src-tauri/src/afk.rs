//! Anti-AFK: presses one key again and again, so that a game or a page sees somebody is there.

use crate::keys::Key;
use crate::model::Afk;
use crate::run::{Outcome, Run};

/// Long enough for games that look at the keyboard once per frame.
const KEY_HOLD_MS: f64 = 50.0;

/// The way from this app to the game often leads past the taskbar or another window.
const SETTLE_MS: f64 = 1000.0;

pub fn run(run: &mut Run, afk: &Afk) -> Outcome {
    let key = Key::parse(&afk.key)?;
    loop {
        if run.is_own_window_in_front() {
            // The key would land in this app, where the space bar presses the stop button.
            while run.is_own_window_in_front() {
                run.wait(100.0)?;
            }
            run.wait(SETTLE_MS)?;
            continue;
        }
        // A late press must not be a shorter one, or the game could miss it.
        run.restart_clock();
        run.tap(key, KEY_HOLD_MS)?;
        run.control.add();
        run.wait(afk.interval_ms - KEY_HOLD_MS)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::testing::{run_on, Stage};
    use crate::run::Halt;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    /// Runs until the key was pressed `presses` times. Returns what was sent, and when in ms.
    fn press(presses: usize, afk: Afk, stage: Stage) -> (Vec<String>, Vec<f64>) {
        let (mut r, notebook) = run_on(Arc::new(stage));
        let (control, lines) = (r.control.clone(), notebook.lines.clone());
        let stopper = std::thread::spawn(move || {
            while lines.lock().unwrap().len() < presses * 2 {
                std::thread::sleep(Duration::from_millis(1));
            }
            control.stop();
        });
        let start = Instant::now();
        assert_eq!(run(&mut r, &afk), Err(Halt::Stopped));
        stopper.join().unwrap();
        let ms = |t: &Instant| (*t - start).as_secs_f64() * 1000.0;
        let times = notebook.times.lock().unwrap().iter().map(ms).collect();
        (notebook.read(), times)
    }

    #[test]
    fn presses_the_key_at_the_set_interval_and_long_enough() {
        let afk = Afk { key: "w".into(), interval_ms: 200.0, ..Default::default() };
        let (lines, times) = press(4, afk, Stage::default());
        assert_eq!(lines, ["w down", "w up"].repeat(4));
        assert!(times.chunks(2).all(|t| t[1] - t[0] >= 49.0), "{times:?}");
        assert!(times.windows(3).step_by(2).all(|t| t[2] - t[0] >= 199.0), "{times:?}");
    }

    #[test]
    fn waits_while_this_app_is_in_front() {
        let stage = Stage { own_window_in_front_for: 3.into(), ..Default::default() };
        let (lines, times) = press(1, Afk::default(), stage);
        assert_eq!(lines, ["space down", "space up"]);
        assert!(times[0] >= 1190.0, "schon nach {} ms", times[0]);
    }

    #[test]
    fn an_unknown_key_ends_the_run_with_a_message() {
        let (mut r, _) = run_on(Arc::default());
        let afk = Afk { key: "quatsch".into(), ..Default::default() };
        assert!(matches!(run(&mut r, &afk), Err(Halt::Failed(_))));
    }
}
