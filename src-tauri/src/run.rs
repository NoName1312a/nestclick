//! What every run shares: exact waiting, pause, stop, and letting go of held keys.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::input::Output;
use crate::keys::Key;
use crate::lang::tr;
use crate::model::{Button, Kind, Macro, Point, Rgb};

/// Why a run ended early.
#[derive(Debug, PartialEq)]
pub enum Halt {
    Stopped,
    Failed(String),
}

impl From<String> for Halt {
    fn from(message: String) -> Self {
        Halt::Failed(message)
    }
}

pub type Outcome = Result<(), Halt>;

/// Where a picture was found, and where to click on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub click: Point,
    pub score: f64,
}

/// What a run can see and use besides mouse and keyboard.
pub trait World: Send + Sync {
    fn find(&self, image: &str) -> Result<Option<Hit>, String>;
    fn pixel(&self, x: i32, y: i32) -> Result<Rgb, String>;
    fn image_name(&self, image: &str) -> String;
    fn find_macro(&self, id: &str) -> Result<Macro, String>;
    fn start(&self, kind: Kind, id: &str) -> Result<(), String>;
    fn stop(&self, kind: Kind, id: &str);
    /// Whether this app's own window is at this place.
    fn is_own_window(&self, _at: Point) -> bool {
        false
    }
    /// Whether keys would go to this app itself.
    fn is_own_window_in_front(&self) -> bool {
        false
    }
}

/// Counts what happens, one lane per kind of input. The window draws its paper roll from it.
#[derive(Default)]
pub struct Lanes([AtomicU32; 5]);

#[derive(Clone, Copy)]
pub enum Lane {
    Left,
    OtherButtons,
    Keys,
    Scroll,
    Picture,
}

impl Lanes {
    pub fn add(&self, lane: Lane) {
        self.0[lane as usize].fetch_add(1, Ordering::Relaxed);
    }

    pub fn add_button(&self, button: Button) {
        self.add(if button == Button::Left { Lane::Left } else { Lane::OtherButtons });
    }

    pub fn read(&self) -> [u32; 5] {
        std::array::from_fn(|i| self.0[i].load(Ordering::Relaxed))
    }
}

/// The outside handle of a run.
#[derive(Default)]
pub struct Control {
    stop: AtomicBool,
    paused: Mutex<bool>,
    changed: Condvar,
    /// Clicks, rounds, lines or matches, depending on the kind of run.
    pub count: AtomicU64,
    log: Mutex<Vec<LogLine>>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct LogLine {
    pub line: usize,
    pub text: String,
}

/// A script in a tight loop writes faster than anyone reads; between two updates of the window
/// only this many lines are kept.
const MAX_LOG: usize = 200;

impl Control {
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.changed.notify_all();
        // Takes the lock once, so a run that is just going to sleep cannot miss the call.
        drop(self.paused.lock().unwrap());
        self.changed.notify_all();
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    pub fn set_paused(&self, paused: bool) {
        *self.paused.lock().unwrap() = paused;
        self.changed.notify_all();
    }

    pub fn is_paused(&self) -> bool {
        *self.paused.lock().unwrap()
    }

    pub fn add(&self) -> u64 {
        self.count.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn log(&self, line: usize, text: impl Into<String>) {
        let mut log = self.log.lock().unwrap();
        if log.len() == MAX_LOG {
            log.remove(0);
        }
        log.push(LogLine { line, text: text.into() });
    }

    pub fn take_log(&self) -> Vec<LogLine> {
        std::mem::take(&mut self.log.lock().unwrap())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Key(Key),
    Button(Button),
}

/// The inside of a run. Dropping it lets go of everything it still holds.
pub struct Run {
    pub control: Arc<Control>,
    pub world: Arc<dyn World>,
    lanes: Arc<Lanes>,
    out: Box<dyn Output>,
    held: Vec<Held>,
    /// When the next action is due. Waiting counts from here and not from "now", so small delays
    /// do not add up over thousands of clicks.
    due: Instant,
}

/// Windows wakes sleeping threads a little late; the last bit is waited out awake.
const AWAKE: Duration = Duration::from_micros(500);

/// Above this, sleeping can be interrupted at once. Below, it is over soon enough anyway.
const LONG: Duration = Duration::from_millis(45);

/// How far a run may lag before it gives up catching up. Without this, a hiccup would be followed
/// by a burst of clicks.
const MAX_LAG: Duration = Duration::from_millis(50);

/// A held key repeats like on a real keyboard: after this time, then this often.
const REPEAT_AFTER_MS: f64 = 500.0;
const REPEAT_EVERY_MS: f64 = 33.0;

/// Pause between two looks at the screen while waiting for something.
const LOOK_EVERY_MS: f64 = 80.0;

impl Run {
    pub fn new(
        control: Arc<Control>,
        world: Arc<dyn World>,
        lanes: Arc<Lanes>,
        out: Box<dyn Output>,
    ) -> Run {
        Run { control, world, lanes, out, held: Vec::new(), due: Instant::now() }
    }

    /// Returns when the run may go on. During a pause everything held is let go and pressed again
    /// afterwards, so the user has a free mouse and keyboard in between.
    pub fn check(&mut self) -> Outcome {
        if self.control.is_stopped() {
            return Err(Halt::Stopped);
        }
        if !self.control.is_paused() {
            return Ok(());
        }
        let start = Instant::now();
        let held = std::mem::take(&mut self.held);
        for item in held.iter().rev() {
            self.send_held(*item, false);
        }
        {
            let control = self.control.clone();
            let mut paused = control.paused.lock().unwrap();
            while *paused && !control.is_stopped() {
                paused = control.changed.wait(paused).unwrap();
            }
        }
        if self.control.is_stopped() {
            return Err(Halt::Stopped);
        }
        for item in &held {
            self.send_held(*item, true);
        }
        self.held = held;
        self.due += start.elapsed();
        Ok(())
    }

    pub fn wait(&mut self, ms: f64) -> Outcome {
        self.due += Duration::from_secs_f64(ms.max(0.0) / 1000.0);
        if self.due + MAX_LAG < Instant::now() {
            self.due = Instant::now();
        }
        loop {
            self.check()?;
            let left = self.due.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            if left > LONG {
                let guard = self.control.paused.lock().unwrap();
                if !*guard && !self.control.is_stopped() {
                    // Wakes up to 16 ms late, so it stops well before the end.
                    let _ = self.control.changed.wait_timeout(guard, left - LONG / 2).unwrap();
                }
            } else if left > AWAKE {
                std::thread::sleep(left - AWAKE);
            } else {
                std::hint::spin_loop();
            }
        }
    }

    /// Makes the next wait start now, after something that took as long as it took.
    pub fn restart_clock(&mut self) {
        self.due = Instant::now();
    }

    fn send_held(&mut self, item: Held, down: bool) {
        match item {
            Held::Key(key) => self.out.key(key, down),
            Held::Button(button) => self.out.button(button, down),
        }
    }

    fn set_held(&mut self, item: Held, down: bool) {
        self.send_held(item, down);
        self.held.retain(|h| *h != item);
        if down {
            self.held.push(item);
        }
    }

    pub fn button(&mut self, button: Button, down: bool) {
        if down {
            self.lanes.add_button(button);
        }
        self.set_held(Held::Button(button), down);
    }

    pub fn key(&mut self, key: Key, down: bool) {
        if down {
            self.lanes.add(Lane::Keys);
        }
        self.set_held(Held::Key(key), down);
    }

    pub fn click(&mut self, button: Button, hold: f64) -> Outcome {
        self.button(button, true);
        self.wait(hold)?;
        self.button(button, false);
        Ok(())
    }

    pub fn tap(&mut self, key: Key, hold: f64) -> Outcome {
        self.key(key, true);
        let mut left = hold;
        if hold > REPEAT_AFTER_MS && !key.is_modifier() {
            self.wait(REPEAT_AFTER_MS)?;
            left -= REPEAT_AFTER_MS;
            while left > REPEAT_EVERY_MS {
                self.out.key(key, true);
                self.wait(REPEAT_EVERY_MS)?;
                left -= REPEAT_EVERY_MS;
            }
        }
        self.wait(left)?;
        self.key(key, false);
        Ok(())
    }

    pub fn scroll(&mut self, dx: f64, dy: f64) {
        self.lanes.add(Lane::Scroll);
        self.out.scroll(dx, dy);
    }

    pub fn text(&mut self, text: &str) {
        self.lanes.add(Lane::Keys);
        self.out.text(text);
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        self.out.move_to(Point { x, y });
    }

    pub fn move_by(&mut self, dx: i32, dy: i32) {
        self.out.move_by(dx, dy);
    }

    /// Moves in a straight line, slower at both ends.
    pub fn glide(&mut self, x: i32, y: i32, ms: f64) -> Outcome {
        let from = self.out.cursor();
        let steps = (ms / 8.0).floor().max(1.0);
        for i in 1..=steps as u32 {
            self.wait(ms / steps)?;
            let t = i as f64 / steps;
            let eased = t * t * (3.0 - 2.0 * t);
            let between = |a: i32, b: i32| (a as f64 + (b - a) as f64 * eased).round() as i32;
            self.move_to(between(from.x, x), between(from.y, y));
        }
        Ok(())
    }

    pub fn cursor(&self) -> Point {
        self.out.cursor()
    }

    pub fn is_over_own_window(&self) -> bool {
        self.world.is_own_window(self.cursor())
    }

    pub fn is_own_window_in_front(&self) -> bool {
        self.world.is_own_window_in_front()
    }

    pub fn find(&mut self, image: &str) -> Result<Option<Hit>, Halt> {
        let hit = self.world.find(image)?;
        if hit.is_some() {
            self.lanes.add(Lane::Picture);
        }
        self.restart_clock();
        Ok(hit)
    }

    /// Asks `look` again and again until it has an answer. None when `timeout` (0 = never) is over.
    /// Time spent paused does not count.
    pub fn until<T>(
        &mut self,
        timeout: f64,
        mut look: impl FnMut(&mut Run) -> Result<Option<T>, Halt>,
    ) -> Result<Option<T>, Halt> {
        let mut spent = Duration::ZERO;
        loop {
            self.check()?;
            let start = Instant::now();
            if let Some(answer) = look(self)? {
                self.restart_clock();
                return Ok(Some(answer));
            }
            self.restart_clock();
            spent += start.elapsed();
            if timeout > 0.0 && spent.as_secs_f64() * 1000.0 >= timeout {
                return Ok(None);
            }
            self.wait(LOOK_EVERY_MS)?;
            spent += Duration::from_secs_f64(LOOK_EVERY_MS / 1000.0);
        }
    }

    /// Waits for a picture; running out of time ends the run with a message.
    pub fn await_image(&mut self, image: &str, timeout: f64) -> Result<Hit, Halt> {
        match self.until(timeout, |run| run.find(image))? {
            Some(hit) => Ok(hit),
            None => Err(Halt::Failed(tr!(
                "Das Bild „{}“ war nach {} s nicht zu sehen.",
                "The image “{}” did not show up within {} s.",
                self.world.image_name(image),
                (timeout / 100.0).round() / 10.0
            ))),
        }
    }

    pub fn click_at(&mut self, at: Point, button: Button) -> Outcome {
        self.move_to(at.x, at.y);
        // Many programs need a moment to notice that the cursor is over them.
        self.wait(15.0)?;
        self.click(button, CLICK_HOLD_MS)
    }
}

/// How long a single click is held. Games that look at the mouse once per frame miss shorter ones.
pub const CLICK_HOLD_MS: f64 = 20.0;

impl Drop for Run {
    fn drop(&mut self) {
        for item in std::mem::take(&mut self.held).into_iter().rev() {
            self.send_held(item, false);
        }
    }
}

#[cfg(test)]
pub mod testing {
    use super::*;
    use std::collections::HashMap;

    /// Writes down everything it is told to do.
    #[derive(Clone, Default)]
    pub struct Notebook {
        pub lines: Arc<Mutex<Vec<String>>>,
        pub times: Arc<Mutex<Vec<Instant>>>,
        pub cursor: Arc<Mutex<Point>>,
    }

    impl Notebook {
        fn note(&self, line: String) {
            self.times.lock().unwrap().push(Instant::now());
            self.lines.lock().unwrap().push(line);
        }

        pub fn read(&self) -> Vec<String> {
            self.lines.lock().unwrap().clone()
        }
    }

    fn arrow(down: bool) -> &'static str {
        if down { "down" } else { "up" }
    }

    impl Output for Notebook {
        fn cursor(&self) -> Point {
            *self.cursor.lock().unwrap()
        }
        fn move_to(&mut self, to: Point) {
            *self.cursor.lock().unwrap() = to;
            self.note(format!("move {} {}", to.x, to.y));
        }
        fn move_by(&mut self, dx: i32, dy: i32) {
            self.note(format!("moveby {dx} {dy}"));
        }
        fn button(&mut self, button: Button, down: bool) {
            self.note(format!("{button:?} {}", arrow(down)));
        }
        fn scroll(&mut self, dx: f64, dy: f64) {
            self.note(format!("scroll {dx} {dy}"));
        }
        fn key(&mut self, key: Key, down: bool) {
            self.note(format!("{} {}", key.name(), arrow(down)));
        }
        fn text(&mut self, text: &str) {
            self.note(format!("text {text}"));
        }
    }

    /// A screen on which pictures appear after a given number of looks.
    #[derive(Default)]
    pub struct Stage {
        pub appears_after: HashMap<String, u32>,
        pub looks: Mutex<HashMap<String, u32>>,
        pub pixel: Rgb,
        pub macros: Vec<Macro>,
        pub calls: Mutex<Vec<String>>,
        /// This app is in front for so many looks.
        pub own_window_in_front_for: AtomicU32,
    }

    impl World for Stage {
        fn is_own_window_in_front(&self) -> bool {
            let left = self.own_window_in_front_for.load(Ordering::Relaxed);
            self.own_window_in_front_for.store(left.saturating_sub(1), Ordering::Relaxed);
            left > 0
        }
        fn find(&self, image: &str) -> Result<Option<Hit>, String> {
            let mut looks = self.looks.lock().unwrap();
            let look = looks.entry(image.to_string()).or_default();
            *look += 1;
            Ok(self
                .appears_after
                .get(image)
                .filter(|after| *look > **after)
                .map(|_| Hit { click: Point { x: 7, y: 8 }, score: 0.97 }))
        }
        fn pixel(&self, _: i32, _: i32) -> Result<Rgb, String> {
            Ok(self.pixel)
        }
        fn image_name(&self, image: &str) -> String {
            image.to_uppercase()
        }
        fn find_macro(&self, id: &str) -> Result<Macro, String> {
            self.macros.iter().find(|m| m.id == id).cloned().ok_or("fehlt".into())
        }
        fn start(&self, kind: Kind, id: &str) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("start {kind:?} {id}"));
            Ok(())
        }
        fn stop(&self, kind: Kind, id: &str) {
            self.calls.lock().unwrap().push(format!("stop {kind:?} {id}"));
        }
    }

    pub fn run_on(stage: Arc<Stage>) -> (Run, Notebook) {
        let notebook = Notebook::default();
        let out = Box::new(notebook.clone());
        (Run::new(Arc::default(), stage, Arc::default(), out), notebook)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn waiting_is_exact_and_does_not_drift() {
        let (mut run, _) = run_on(Arc::default());
        let start = Instant::now();
        for _ in 0..200 {
            run.wait(1.0).unwrap();
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        assert!((199.0..215.0).contains(&ms), "{ms} ms statt 200");
    }

    #[test]
    fn stopping_ends_a_long_wait_at_once() {
        let (mut run, notebook) = run_on(Arc::default());
        let control = run.control.clone();
        let waiting = std::thread::spawn(move || {
            run.button(Button::Left, true);
            run.wait(60_000.0)
        });
        std::thread::sleep(Duration::from_millis(50));
        let start = Instant::now();
        control.stop();
        assert_eq!(waiting.join().unwrap(), Err(Halt::Stopped));
        assert!(start.elapsed() < Duration::from_millis(40));
        assert_eq!(notebook.read(), ["Left down", "Left up"], "nothing stays pressed");
    }

    #[test]
    fn a_pause_frees_the_mouse_and_resumes_where_it_was() {
        let (mut run, notebook) = run_on(Arc::default());
        let control = run.control.clone();
        let start = Instant::now();
        let waiting = std::thread::spawn(move || {
            run.button(Button::Left, true);
            run.wait(100.0).unwrap();
            run.button(Button::Left, false);
        });
        std::thread::sleep(Duration::from_millis(30));
        control.set_paused(true);
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(notebook.read(), ["Left down", "Left up"]);
        control.set_paused(false);
        waiting.join().unwrap();
        assert_eq!(notebook.read(), ["Left down", "Left up", "Left down", "Left up"]);
        let ms = start.elapsed().as_millis();
        assert!((245..300).contains(&ms), "{ms} ms statt 250");
    }

    #[test]
    fn a_hiccup_is_not_followed_by_a_burst() {
        let (mut run, _) = run_on(Arc::default());
        std::thread::sleep(Duration::from_millis(120));
        let start = Instant::now();
        for _ in 0..5 {
            run.wait(10.0).unwrap();
        }
        assert!(start.elapsed() >= Duration::from_millis(38));
    }

    #[test]
    fn a_long_key_press_repeats() {
        let (mut run, notebook) = run_on(Arc::default());
        run.tap(Key::parse("a").unwrap(), 640.0).unwrap();
        let lines = notebook.read();
        assert!(lines.len() >= 5, "{lines:?}");
        assert_eq!(lines.last().unwrap(), "a up");
    }

    #[test]
    fn running_out_of_time_names_the_picture() {
        let (mut run, _) = run_on(Arc::default());
        let Err(Halt::Failed(message)) = run.await_image("ok", 200.0) else { panic!() };
        assert_eq!(message, "Das Bild „OK“ war nach 0.2 s nicht zu sehen.");
    }
}
