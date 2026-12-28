use crate::keys::Key;
use crate::model::{Action, Macro};
use crate::run::{Outcome, Run};

pub fn run(run: &mut Run, item: &Macro) -> Outcome {
    let mut round = 0;
    loop {
        once(run, item)?;
        run.control.add();
        round += 1;
        if item.repeat > 0 && round >= item.repeat {
            return Ok(());
        }
        // Keeps an endless macro without any waits from taking a whole processor core.
        run.wait(1.0)?;
    }
}

pub fn once(run: &mut Run, item: &Macro) -> Outcome {
    let speed = item.speed;
    for step in &item.steps {
        run.wait(step.wait / speed)?;
        match &step.action {
            Action::Path { points } => {
                for (wait, x, y) in points {
                    run.wait(wait / speed)?;
                    run.move_to(*x, *y);
                }
            }
            Action::Move { x, y } => run.move_to(*x, *y),
            Action::Click { button, x, y, hold } => {
                run.move_to(*x, *y);
                run.click(*button, hold / speed)?;
            }
            Action::Down { button, x, y } => {
                run.move_to(*x, *y);
                run.button(*button, true);
            }
            Action::Up { button, x, y } => {
                run.move_to(*x, *y);
                run.button(*button, false);
            }
            Action::Scroll { dx, dy, x, y } => {
                run.move_to(*x, *y);
                run.scroll(*dx, *dy);
            }
            Action::Key { key, hold } => run.tap(Key::parse(key)?, hold / speed)?,
            Action::KeyDown { key } => run.key(Key::parse(key)?, true),
            Action::KeyUp { key } => run.key(Key::parse(key)?, false),
            Action::Text { text } => run.text(text),
            // The picture takes as long as it takes, at any speed.
            Action::WaitImage { image, timeout } => {
                run.await_image(image, *timeout)?;
            }
            Action::ClickImage { image, button, timeout } => {
                let hit = run.await_image(image, *timeout)?;
                run.click_at(hit.click, *button)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Button, Step};
    use crate::run::testing::{run_on, Stage};
    use crate::run::Halt;
    use std::sync::Arc;
    use std::time::Instant;

    fn step(wait: f64, action: Action) -> Step {
        Step { wait, action }
    }

    #[test]
    fn plays_steps_in_order_at_the_chosen_speed() {
        let (mut r, notebook) = run_on(Arc::default());
        let item = Macro {
            speed: 2.0,
            repeat: 2,
            steps: vec![
                step(100.0, Action::Path { points: vec![(0.0, 1, 1), (100.0, 2, 2)] }),
                step(0.0, Action::Click { button: Button::Left, x: 3, y: 4, hold: 40.0 }),
                step(0.0, Action::Key { key: "a".into(), hold: 0.0 }),
                step(0.0, Action::Text { text: "Grüße".into() }),
            ],
            ..Default::default()
        };
        let start = Instant::now();
        run(&mut r, &item).unwrap();
        let ms = start.elapsed().as_millis();
        assert!((239..270).contains(&ms), "{ms} ms statt 241");
        let round = [
            "move 1 1", "move 2 2", "move 3 4", "Left down", "Left up", "a down", "a up",
            "text Grüße",
        ];
        assert_eq!(notebook.read(), [round, round].concat());
    }

    #[test]
    fn waits_for_a_picture_and_clicks_it() {
        let stage = Stage { appears_after: [("ok".to_string(), 2)].into(), ..Default::default() };
        let (mut r, notebook) = run_on(Arc::new(stage));
        let action =
            Action::ClickImage { image: "ok".into(), button: Button::Left, timeout: 2000.0 };
        run(&mut r, &Macro { steps: vec![step(0.0, action)], ..Default::default() }).unwrap();
        assert_eq!(notebook.read(), ["move 7 8", "Left down", "Left up"]);
    }

    #[test]
    fn an_unknown_key_ends_the_run_with_a_message() {
        let (mut r, notebook) = run_on(Arc::default());
        let steps = vec![
            step(0.0, Action::KeyDown { key: "shift".into() }),
            step(0.0, Action::KeyDown { key: "quatsch".into() }),
        ];
        let result = run(&mut r, &Macro { steps, ..Default::default() });
        assert!(matches!(result, Err(Halt::Failed(m)) if m.contains("quatsch")));
        drop(r);
        assert_eq!(notebook.read(), ["shift down", "shift up"]);
    }
}
