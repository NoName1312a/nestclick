use std::sync::atomic::Ordering;

use crate::model::{Clicker, Point};
use crate::run::{Outcome, Run, CLICK_HOLD_MS};

pub fn run(run: &mut Run, clicker: &Clicker) -> Outcome {
    loop {
        if let Some(point) = clicker.point {
            let (dx, dy) = offset(clicker.spread);
            let place = Point { x: point.x + dx, y: point.y + dy };
            // Every input Windows has to pass on costs time, which shows at the highest rates.
            if run.cursor() != place {
                run.move_to(place.x, place.y);
            }
        } else if run.is_over_own_window() {
            // Started with the mouse, the cursor is still on the start button. Clicking there
            // would stop the run again, so it begins once the cursor has left the window.
            run.wait(20.0)?;
            continue;
        }
        let gap = match clicker.interval_max_ms {
            Some(max) if max > clicker.interval_ms => {
                clicker.interval_ms + fastrand::f64() * (max - clicker.interval_ms)
            }
            _ => clicker.interval_ms,
        };
        // The clicks take part of the gap, so the rate stays what the user set.
        let clicks = if clicker.double { 2 } else { 1 };
        let hold = CLICK_HOLD_MS.min(gap * 0.4 / (clicks * 2 - 1) as f64);
        for i in 0..clicks {
            if i > 0 {
                run.wait(hold)?;
            }
            run.click(clicker.button, hold)?;
        }
        let done = run.control.count.fetch_add(1, Ordering::Relaxed) + 1;
        if clicker.limit > 0 && done >= clicker.limit {
            return Ok(());
        }
        run.wait(gap - hold * (clicks * 2 - 1) as f64)?;
    }
}

/// A random point in a circle, evenly spread.
fn offset(radius: u32) -> (i32, i32) {
    let distance = radius as f64 * fastrand::f64().sqrt();
    let angle = fastrand::f64() * std::f64::consts::TAU;
    ((distance * angle.cos()).round() as i32, (distance * angle.sin()).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Button;
    use crate::run::testing::run_on;
    use std::sync::Arc;
    use std::time::Instant;

    #[test]
    fn clicks_as_often_as_asked_and_at_the_set_rate() {
        let (mut r, notebook) = run_on(Arc::default());
        let start = Instant::now();
        run(&mut r, &Clicker { interval_ms: 5.0, limit: 41, ..Default::default() }).unwrap();
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        assert!((199.0..225.0).contains(&ms), "40 Abstände zu 5 ms dauerten {ms} ms");
        let lines = notebook.read();
        assert_eq!(lines.len(), 82);
        assert!(lines.chunks(2).all(|c| c == ["Left down", "Left up"]));
    }

    #[test]
    fn a_double_click_counts_once_and_keeps_the_rate() {
        let (mut r, notebook) = run_on(Arc::default());
        let start = Instant::now();
        let clicker = Clicker {
            interval_ms: 20.0,
            limit: 6,
            double: true,
            button: Button::Right,
            ..Default::default()
        };
        run(&mut r, &clicker).unwrap();
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        assert!((100.0..125.0).contains(&ms), "{ms} ms statt gut 100");
        assert_eq!(notebook.read().len(), 24);
    }

    #[test]
    fn a_fixed_position_scatters_only_within_its_radius() {
        let (mut r, notebook) = run_on(Arc::default());
        let clicker = Clicker {
            interval_ms: 1.0,
            limit: 100,
            point: Some(Point { x: -500, y: 300 }),
            spread: 10,
            ..Default::default()
        };
        run(&mut r, &clicker).unwrap();
        let mut places = std::collections::HashSet::new();
        for line in notebook.read().iter().filter(|l| l.starts_with("move")) {
            let n: Vec<i32> = line.split(' ').skip(1).map(|n| n.parse().unwrap()).collect();
            let distance = (((n[0] + 500).pow(2) + (n[1] - 300).pow(2)) as f64).sqrt();
            assert!(distance <= 10.8, "{line}");
            places.insert((n[0], n[1]));
        }
        assert!(places.len() > 30);
    }

    #[test]
    fn random_gaps_stay_in_their_range() {
        let (mut r, notebook) = run_on(Arc::default());
        let clicker = Clicker {
            interval_ms: 5.0,
            interval_max_ms: Some(15.0),
            limit: 30,
            ..Default::default()
        };
        run(&mut r, &clicker).unwrap();
        let times = notebook.times.lock().unwrap();
        let gaps: Vec<f64> = times
            .chunks(2)
            .map(|c| c[0])
            .collect::<Vec<_>>()
            .windows(2)
            .map(|w| (w[1] - w[0]).as_secs_f64() * 1000.0)
            .collect();
        assert!(gaps.iter().all(|g| (4.0..18.0).contains(g)), "{gaps:?}");
        assert!(gaps.iter().cloned().fold(0.0, f64::max) - gaps.iter().cloned().fold(99.0, f64::min) > 3.0);
    }
}
