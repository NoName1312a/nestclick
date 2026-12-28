use std::time::Instant;

use crate::model::{Point, Reaction, Trigger, Watch};
use crate::run::{Outcome, Run};

/// Watches until stopped. Reacts once when the picture or colour appears, and again only after it
/// was gone in between.
pub fn run(run: &mut Run, trigger: &Trigger) -> Outcome {
    let mut armed = true;
    let mut last: Option<Instant> = None;
    loop {
        run.check()?;
        let place = match &trigger.watch {
            Watch::Image { image } => run.find(image)?.map(|hit| hit.click),
            Watch::Pixel { x, y, color, tolerance } => run
                .world
                .pixel(*x, *y)?
                .near(*color, *tolerance)
                .then_some(Point { x: *x, y: *y }),
        };
        match place {
            None => armed = true,
            Some(place) if armed => {
                let rested = last
                    .is_none_or(|t| t.elapsed().as_secs_f64() * 1000.0 >= trigger.cooldown_ms);
                if rested {
                    armed = false;
                    last = Some(Instant::now());
                    run.control.add();
                    match &trigger.reaction {
                        Reaction::Click { button } => run.click_at(place, *button)?,
                        Reaction::Run { kind, id } => run.world.clone().start(*kind, id)?,
                    }
                }
            }
            Some(_) => {}
        }
        run.wait(trigger.every_ms)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Output;
    use crate::model::{Button, Kind, Macro, Rgb};
    use crate::run::testing::Notebook;
    use crate::run::{Halt, Hit, World};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    /// Shows its picture at every look marked with x.
    struct Film {
        frames: &'static str,
        at: Mutex<usize>,
        started: Mutex<u32>,
    }

    impl World for Film {
        fn find(&self, _: &str) -> Result<Option<Hit>, String> {
            let mut at = self.at.lock().unwrap();
            let shown = self.frames.as_bytes().get(*at) == Some(&b'x');
            *at += 1;
            Ok(shown.then_some(Hit { click: Point { x: 1, y: 2 }, score: 1.0 }))
        }
        fn pixel(&self, _: i32, _: i32) -> Result<Rgb, String> {
            Err("Der Punkt liegt auf keinem Monitor.".into())
        }
        fn image_name(&self, image: &str) -> String {
            image.into()
        }
        fn find_macro(&self, _: &str) -> Result<Macro, String> {
            Err("fehlt".into())
        }
        fn start(&self, _: Kind, _: &str) -> Result<(), String> {
            *self.started.lock().unwrap() += 1;
            Ok(())
        }
        fn stop(&self, _: Kind, _: &str) {}
    }

    fn starts(frames: &'static str, cooldown_ms: f64) -> u32 {
        let film = Arc::new(Film { frames, at: Mutex::new(0), started: Mutex::new(0) });
        let out: Box<dyn Output> = Box::new(Notebook::default());
        let mut r = Run::new(Arc::default(), film.clone(), Arc::default(), out);
        let control = r.control.clone();
        let trigger = Trigger {
            reaction: Reaction::Run { kind: Kind::Macro, id: "m".into() },
            every_ms: 10.0,
            cooldown_ms,
            ..Default::default()
        };
        let watching = std::thread::spawn(move || run(&mut r, &trigger));
        while *film.at.lock().unwrap() < frames.len() + 2 {
            std::thread::sleep(Duration::from_millis(5));
        }
        control.stop();
        assert_eq!(watching.join().unwrap(), Err(Halt::Stopped));
        let started = *film.started.lock().unwrap();
        started
    }

    #[test]
    fn reacts_once_per_appearance() {
        assert_eq!(starts("..xxxxxx..", 0.0), 1);
        assert_eq!(starts(".xx..xx..x.", 0.0), 3);
        assert_eq!(starts("........", 0.0), 0);
    }

    #[test]
    fn a_picture_that_came_back_too_early_counts_after_the_rest() {
        assert_eq!(starts("x.xxxxxxxxxxxxxxxxxxxx", 100.0), 2);
        assert_eq!(starts("x.xx..........", 1000.0), 1);
    }

    #[test]
    fn a_point_outside_the_screen_ends_with_a_message() {
        let film = Arc::new(Film { frames: "", at: Mutex::new(0), started: Mutex::new(0) });
        let mut r = Run::new(Arc::default(), film, Arc::default(), Box::new(Notebook::default()));
        let trigger = Trigger {
            watch: Watch::Pixel { x: 0, y: 0, color: Rgb::default(), tolerance: 0 },
            reaction: Reaction::Click { button: Button::Left },
            ..Default::default()
        };
        assert!(matches!(run(&mut r, &trigger), Err(Halt::Failed(_))));
    }
}
