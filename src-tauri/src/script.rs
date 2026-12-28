//! The small script language: reads a script into a flat list of operations and runs them.
//! The commands are described in `docs/skripte.md`.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::keys::{parse_combo, Key};
use crate::lang::{t, tr};
use crate::model::{Button, Kind, Rgb};
use crate::playback;
use crate::run::{Halt, Hit, Outcome, Run, CLICK_HOLD_MS};

/// What a script can call by name.
#[derive(Default)]
pub struct Names {
    pub images: Vec<(String, String)>,
    pub profiles: Vec<(Kind, String, String)>,
}

impl Names {
    fn image(&self, name: &str) -> Result<String, String> {
        self.images
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, id)| id.clone())
            .ok_or_else(|| {
                tr!(
                    "Es gibt kein Bild mit dem Namen „{name}“.",
                    "There is no image called “{name}”."
                )
            })
    }

    fn profile(&self, kind: Kind, name: &str) -> Result<String, String> {
        self.profiles
            .iter()
            .find(|(k, n, _)| *k == kind && n.eq_ignore_ascii_case(name))
            .map(|(_, _, id)| id.clone())
            .ok_or_else(|| {
                tr!(
                    "Es gibt kein Profil „{name}“ dieser Art.",
                    "There is no profile “{name}” of this kind."
                )
            })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Problem {
    /// Counted from 1, like in the editor.
    pub line: usize,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq)]
enum Test {
    Image(String),
    Pixel { x: i32, y: i32, color: Rgb, tolerance: u8 },
}

#[derive(Clone, Debug, PartialEq)]
enum Op {
    Click { button: Button, double: bool, at: Option<(i32, i32)> },
    ClickImage { button: Button, double: bool, image: String, timeout: f64 },
    Button { button: Button, down: bool },
    Move { x: i32, y: i32, ms: f64 },
    MoveBy { dx: i32, dy: i32 },
    Scroll { dx: f64, dy: f64 },
    Tap { keys: Vec<Key>, hold: f64 },
    Key { key: Key, down: bool },
    Type(String),
    Wait { min: f64, max: f64 },
    Await { test: Test, gone: bool, timeout: f64 },
    /// Jumps when the test does not turn out as wanted.
    Unless { test: Test, wanted: bool, to: usize },
    Jump { to: usize },
    LoopStart { slot: usize, count: Option<u32> },
    LoopNext { slot: usize, end: usize },
    RunMacro(String),
    Start { kind: Kind, id: String },
    StopOther { kind: Kind, id: String },
    Log(String),
    Stop,
}

#[derive(Debug)]
pub struct Program {
    ops: Vec<(usize, Op)>,
    slots: usize,
}

/// Clicking a picture gives up after this long unless the script says otherwise.
const DEFAULT_CLICK_TIMEOUT_MS: f64 = 5000.0;

const DEFAULT_PIXEL_TOLERANCE: u8 = 10;

enum Block {
    /// `jump` leaves the block when the test fails, `ends` leave it after the first half.
    If { line: usize, jump: usize, end: Option<usize> },
    Loop { line: usize, start: usize, breaks: Vec<usize> },
}

/// Reads the script. Reports every faulty line, not just the first.
pub fn parse(text: &str, names: &Names) -> Result<Program, Vec<Problem>> {
    let mut ops: Vec<(usize, Op)> = Vec::new();
    let mut problems = Vec::new();
    let mut blocks: Vec<Block> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut gotos: Vec<(usize, usize, String)> = Vec::new();
    let mut slots = 0;

    for (index, source) in text.lines().enumerate() {
        let line = index + 1;
        let mut handle = || -> Result<(), String> {
            let mut words = Words::split(source)?;
            let Some(command) = words.next() else {
                return Ok(());
            };
            let command = command.plain()?;
            match command.as_str() {
                "loop" => {
                    let count =
                        words.next().map(|word| word.number::<u32>(t("eine Anzahl", "a number")));
                    // The block opens even with a mistake in this line. Otherwise its "end"
                    // would be reported as well.
                    let known = count.clone().and_then(Result::ok);
                    ops.push((line, Op::LoopStart { slot: slots, count: known }));
                    blocks.push(Block::Loop { line, start: ops.len(), breaks: vec![] });
                    ops.push((line, Op::LoopNext { slot: slots, end: 0 }));
                    slots += 1;
                    count.transpose()?;
                }
                "if" => {
                    let wanted = !words.take("not");
                    blocks.push(Block::If { line, jump: ops.len(), end: None });
                    // As above: with a mistake here, "else" and "end" still have their block.
                    ops.push((line, Op::Jump { to: 0 }));
                    let test = words.test(names)?;
                    *ops.last_mut().expect("just added") = (line, Op::Unless { test, wanted, to: 0 });
                }
                "else" => match blocks.last_mut() {
                    Some(Block::If { jump, end: end @ None, .. }) => {
                        *end = Some(ops.len());
                        ops.push((line, Op::Jump { to: 0 }));
                        let next = ops.len();
                        set_target(&mut ops[*jump].1, next);
                    }
                    _ => {
                        return Err(tr!(
                            "„else“ gehört zu keinem „if“.",
                            "This “else” belongs to no “if”."
                        ))
                    }
                },
                "end" => match blocks.pop() {
                    Some(Block::If { jump, end, .. }) => {
                        let next = ops.len();
                        set_target(&mut ops[end.unwrap_or(jump)].1, next);
                    }
                    Some(Block::Loop { start, breaks, .. }) => {
                        ops.push((line, Op::Jump { to: start }));
                        let next = ops.len();
                        for place in breaks.into_iter().chain([start]) {
                            set_target(&mut ops[place].1, next);
                        }
                    }
                    None => {
                        return Err(tr!("„end“ schließt nichts.", "This “end” closes nothing."))
                    }
                },
                "break" => {
                    let inner = blocks.iter_mut().rev().find_map(|block| match block {
                        Block::Loop { breaks, .. } => Some(breaks),
                        Block::If { .. } => None,
                    });
                    inner
                        .ok_or_else(|| {
                            tr!("„break“ steht in keiner Schleife.", "This “break” is in no loop.")
                        })?
                        .push(ops.len());
                    ops.push((line, Op::Jump { to: 0 }));
                }
                "label" => {
                    let name = words.expect(t("einen Namen", "a name"))?.plain()?;
                    if labels.insert(name.clone(), ops.len()).is_some() {
                        return Err(tr!(
                            "Die Marke „{name}“ gibt es schon.",
                            "The label “{name}” already exists."
                        ));
                    }
                }
                "goto" => {
                    let name =
                        words.expect(t("den Namen einer Marke", "the name of a label"))?.plain()?;
                    gotos.push((line, ops.len(), name));
                    ops.push((line, Op::Jump { to: 0 }));
                }
                _ => ops.push((line, words.simple_command(&command, names)?)),
            }
            words.done()
        };
        if let Err(message) = handle() {
            problems.push(Problem { line, message });
        }
    }

    for block in blocks {
        let (line, name) = match block {
            Block::If { line, .. } => (line, "if"),
            Block::Loop { line, .. } => (line, "loop"),
        };
        let message = tr!("Zu diesem „{name}“ fehlt das „end“.", "This “{name}” has no “end”.");
        problems.push(Problem { line, message });
    }
    for (line, place, name) in gotos {
        match labels.get(&name) {
            Some(target) => set_target(&mut ops[place].1, *target),
            None => {
                let message =
                    tr!("Die Marke „{name}“ gibt es nicht.", "There is no label “{name}”.");
                problems.push(Problem { line, message });
            }
        }
    }
    if problems.is_empty() {
        Ok(Program { ops, slots })
    } else {
        problems.sort_by_key(|p| p.line);
        Err(problems)
    }
}

fn set_target(op: &mut Op, target: usize) {
    match op {
        Op::Jump { to } | Op::Unless { to, .. } | Op::LoopNext { end: to, .. } => *to = target,
        _ => unreachable!("only jumps have targets"),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Word {
    text: String,
    quoted: bool,
}

impl Word {
    fn plain(&self) -> Result<String, String> {
        if self.quoted {
            Err(tr!("Vor \"{}\" fehlt etwas.", "Something is missing before \"{}\".", self.text))
        } else {
            Ok(self.text.to_lowercase())
        }
    }

    fn number<T: std::str::FromStr>(&self, what: &str) -> Result<T, String> {
        let number = self.text.replace(',', ".");
        number.parse().map_err(|_| {
            tr!("Hier fehlt {what}, da steht „{}“.", "Expected {what} here, not “{}”.", self.text)
        })
    }
}

struct Words(std::iter::Peekable<std::vec::IntoIter<Word>>);

impl Words {
    fn split(line: &str) -> Result<Words, String> {
        let mut words = Vec::new();
        let mut rest = line.trim();
        if rest.starts_with('#') {
            rest = "";
        }
        while let Some(first) = rest.chars().next() {
            if rest.starts_with("//") {
                break;
            }
            if matches!(first, '"' | '„' | '“') {
                let inner = &rest[first.len_utf8()..];
                let end = inner.find(['"', '“', '”']).ok_or_else(|| {
                    tr!(
                        "Hier fehlt das schließende Anführungszeichen.",
                        "The closing quotation mark is missing."
                    )
                })?;
                words.push(Word { text: inner[..end].to_string(), quoted: true });
                let closing = inner[end..].chars().next().map_or(1, char::len_utf8);
                rest = inner[end + closing..].trim_start();
            } else {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                words.push(Word { text: rest[..end].to_string(), quoted: false });
                rest = rest[end..].trim_start();
            }
        }
        Ok(Words(words.into_iter().peekable()))
    }

    fn next(&mut self) -> Option<Word> {
        self.0.next()
    }

    fn expect(&mut self, what: &str) -> Result<Word, String> {
        self.next().ok_or_else(|| tr!("Hier fehlt {what}.", "Expected {what} here."))
    }

    fn take(&mut self, word: &str) -> bool {
        self.0.next_if(|w| !w.quoted && w.text.eq_ignore_ascii_case(word)).is_some()
    }

    fn done(&mut self) -> Result<(), String> {
        match self.next() {
            Some(word) => {
                Err(tr!("„{}“ ist hier zu viel.", "“{}” does not belong here.", word.text))
            }
            None => Ok(()),
        }
    }

    fn quoted(&mut self, what: &str) -> Result<String, String> {
        let word = self.expect(&tr!("{what} in Anführungszeichen", "{what} in quotation marks"))?;
        if word.quoted {
            Ok(word.text)
        } else {
            Err(tr!(
                "Schreibe {what} in Anführungszeichen: \"{}\"",
                "Put {what} in quotation marks: \"{}\"",
                word.text
            ))
        }
    }

    fn image(&mut self, names: &Names) -> Result<String, String> {
        names.image(&self.quoted(t("den Namen eines Bildes", "the name of an image"))?)
    }

    fn point(&mut self) -> Result<(i32, i32), String> {
        let x = self.expect("x")?.number(t("eine ganze Zahl für x", "a whole number for x"))?;
        let y = self.expect("y")?.number(t("eine ganze Zahl für y", "a whole number for y"))?;
        Ok((x, y))
    }

    fn maybe_point(&mut self) -> Result<Option<(i32, i32)>, String> {
        match self.0.peek() {
            Some(_) => self.point().map(Some),
            None => Ok(None),
        }
    }

    fn button(&mut self) -> Option<Button> {
        let button = match self.0.peek()?.text.to_lowercase().as_str() {
            "left" => Button::Left,
            "right" => Button::Right,
            "middle" => Button::Middle,
            "mouse4" => Button::X1,
            "mouse5" => Button::X2,
            _ => return None,
        };
        self.next();
        Some(button)
    }

    fn timeout(&mut self, default: f64) -> Result<f64, String> {
        if self.take("timeout") {
            Ok(time(&self.expect(t("eine Zeit", "a time"))?.text)?.0)
        } else {
            Ok(default)
        }
    }

    fn test(&mut self, names: &Names) -> Result<Test, String> {
        if self.take("image") {
            return Ok(Test::Image(self.image(names)?));
        }
        if !self.take("pixel") {
            return Err(tr!(
                "Hier fehlt image \"Name\" oder pixel x y #farbe.",
                "Expected image \"Name\" or pixel x y #color here."
            ));
        }
        let (x, y) = self.point()?;
        let color = Rgb::try_from(
            self.expect(t("eine Farbe wie #ff8800", "a color such as #ff8800"))?.text,
        )?;
        let tolerance = if self.take("tolerance") {
            self.expect(t("eine Toleranz", "a tolerance"))?
                .number(t("eine Toleranz von 0 bis 255", "a tolerance from 0 to 255"))?
        } else {
            DEFAULT_PIXEL_TOLERANCE
        };
        Ok(Test::Pixel { x, y, color, tolerance })
    }

    fn simple_command(&mut self, command: &str, names: &Names) -> Result<Op, String> {
        Ok(match command {
            "click" | "doubleclick" => {
                let button = self.button().unwrap_or_default();
                let double = command == "doubleclick" || self.take("double");
                if self.take("image") {
                    let image = self.image(names)?;
                    let timeout = self.timeout(DEFAULT_CLICK_TIMEOUT_MS)?;
                    Op::ClickImage { button, double, image, timeout }
                } else {
                    Op::Click { button, double, at: self.maybe_point()? }
                }
            }
            "press" | "release" => Op::Button {
                button: self.button().ok_or_else(|| {
                    tr!(
                        "Hier fehlt left, right oder middle.",
                        "Expected left, right or middle here."
                    )
                })?,
                down: command == "press",
            },
            "move" => {
                let (x, y) = self.point()?;
                let ms = match self.next() {
                    Some(word) => time(&word.text)?.0,
                    None => 0.0,
                };
                Op::Move { x, y, ms }
            }
            "moveby" => {
                let (dx, dy) = self.point()?;
                Op::MoveBy { dx, dy }
            }
            "scroll" => {
                let direction = self
                    .expect(t("up, down, left oder right", "up, down, left or right"))?
                    .plain()?;
                let notches: f64 = match self.next() {
                    Some(word) => word.number(t("eine Anzahl", "a number"))?,
                    None => 1.0,
                };
                match direction.as_str() {
                    "up" => Op::Scroll { dx: 0.0, dy: notches },
                    "down" => Op::Scroll { dx: 0.0, dy: -notches },
                    "right" => Op::Scroll { dx: notches, dy: 0.0 },
                    "left" => Op::Scroll { dx: -notches, dy: 0.0 },
                    other => {
                        return Err(tr!(
                            "„{other}“ ist keine Richtung: up, down, left, right.",
                            "“{other}” is not a direction: up, down, left, right."
                        ))
                    }
                }
            }
            "key" => {
                let keys = parse_combo(&self.expect(t("eine Taste", "a key"))?.text)?;
                let hold = match self.next() {
                    Some(word) => time(&word.text)?.0,
                    None => CLICK_HOLD_MS,
                };
                Op::Tap { keys, hold }
            }
            "keydown" | "keyup" => Op::Key {
                key: Key::parse(&self.expect(t("eine Taste", "a key"))?.text)?,
                down: command == "keydown",
            },
            "type" => Op::Type(self.quoted(t("den Text", "the text"))?),
            "wait" => {
                let gone = self.take("no");
                let next = self.0.peek().map(|w| w.text.to_lowercase()).unwrap_or_default();
                if gone || next == "image" || next == "pixel" {
                    let test = self.test(names)?;
                    Op::Await { test, gone, timeout: self.timeout(0.0)? }
                } else {
                    let (min, max) = time(
                        &self
                            .expect(t("eine Zeit wie 250ms oder 2s", "a time such as 250ms or 2s"))?
                            .text,
                    )?;
                    Op::Wait { min, max }
                }
            }
            "run" | "start" | "stop" => {
                let kind = match self.next() {
                    None if command == "stop" => return Ok(Op::Stop),
                    None => {
                        return Err(tr!(
                            "Hier fehlt zum Beispiel macro \"Name\".",
                            "Expected something like macro \"Name\" here."
                        ))
                    }
                    Some(word) => match word.plain()?.as_str() {
                        "clicker" => Kind::Clicker,
                        "macro" => Kind::Macro,
                        "script" => Kind::Script,
                        "afk" => Kind::Afk,
                        "trigger" => Kind::Trigger,
                        other => {
                            return Err(tr!(
                                "„{other}“ kenne ich nicht. Möglich sind clicker, macro, script, afk und trigger.",
                                "“{other}” is unknown. Possible are clicker, macro, script, afk and trigger."
                            ))
                        }
                    },
                };
                let id = names.profile(
                    kind,
                    &self.quoted(t("den Namen des Profils", "the name of the profile"))?,
                )?;
                match command {
                    "run" if kind == Kind::Macro => Op::RunMacro(id),
                    "run" => {
                        return Err(tr!(
                            "„run“ geht nur mit macro. Nimm hier start.",
                            "“run” only works with macro. Use start here."
                        ))
                    }
                    "start" => Op::Start { kind, id },
                    _ => Op::StopOther { kind, id },
                }
            }
            "log" => Op::Log(self.quoted(t("den Text", "the text"))?),
            other => {
                return Err(tr!(
                    "Den Befehl „{other}“ gibt es nicht.",
                    "There is no command “{other}”."
                ))
            }
        })
    }
}

/// "250", "250ms", "1.5s", "2m" or a range such as "100-300ms". Without a unit: milliseconds.
fn time(text: &str) -> Result<(f64, f64), String> {
    let wrong = || {
        tr!(
            "„{text}“ ist keine Zeit. Richtig sind 250ms, 1.5s, 2m oder 100-300ms.",
            "“{text}” is not a time. Correct are 250ms, 1.5s, 2m or 100-300ms."
        )
    };
    let split = |part: &str| -> Option<(f64, Option<f64>)> {
        let part = part.trim().to_lowercase().replace(',', ".");
        let unit = part.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let factor = match unit {
            "" => None,
            "ms" => Some(1.0),
            "s" => Some(1000.0),
            "m" | "min" => Some(60_000.0),
            _ => return None,
        };
        Some((part[..part.len() - unit.len()].parse().ok()?, factor))
    };
    let (first, second) = match text.split_once('-') {
        Some((a, b)) => (split(a).ok_or_else(wrong)?, Some(split(b).ok_or_else(wrong)?)),
        None => (split(text).ok_or_else(wrong)?, None),
    };
    let Some((max, max_unit)) = second else {
        let ms = first.0 * first.1.unwrap_or(1.0);
        return Ok((ms, ms));
    };
    let max_unit = max_unit.unwrap_or(1.0);
    let (min, max) = (first.0 * first.1.unwrap_or(max_unit), max * max_unit);
    if min > max {
        return Err(tr!(
            "In „{text}“ ist der erste Wert größer als der zweite.",
            "In “{text}” the first value is larger than the second."
        ));
    }
    Ok((min, max))
}

impl Test {
    fn describe(&self, run: &Run) -> String {
        match self {
            Test::Image(id) => {
                tr!("Bild „{}“", "Image “{}”", run.world.image_name(id))
            }
            Test::Pixel { x, y, color, .. } => {
                tr!("Farbe {} bei {x}, {y}", "Color {} at {x}, {y}", String::from(*color))
            }
        }
    }

    /// Whether it is true now, and what the log should say about it.
    fn look(&self, run: &mut Run) -> Result<(bool, Option<Hit>, String), Halt> {
        match self {
            Test::Image(id) => {
                let hit = run.find(id)?;
                let seen = match hit {
                    Some(h) => tr!(
                        "{} % bei {}, {}",
                        "{}% at {}, {}",
                        (h.score * 100.0).round(),
                        h.click.x,
                        h.click.y
                    ),
                    None => tr!("nicht zu sehen", "not visible"),
                };
                Ok((hit.is_some(), hit, seen))
            }
            Test::Pixel { x, y, color, tolerance } => {
                let actual = run.world.pixel(*x, *y)?;
                let seen = tr!("dort ist {}", "{} is there", String::from(actual));
                Ok((actual.near(*color, *tolerance), None, seen))
            }
        }
    }
}

pub fn run(run: &mut Run, program: &Program) -> Outcome {
    let mut counters: Vec<Option<u32>> = vec![Some(0); program.slots];
    let mut at = 0;
    let mut last_jump: Option<Instant> = None;
    while let Some((line, op)) = program.ops.get(at) {
        run.check()?;
        run.control.add();
        let next = step(run, *line, op, at, &mut counters).map_err(|halt| match halt {
            Halt::Failed(message) => {
                Halt::Failed(tr!("Zeile {line}: {message}", "Line {line}: {message}"))
            }
            Halt::Stopped => Halt::Stopped,
        })?;
        if next <= at {
            // Keeps a loop without any waits from taking a whole processor core.
            if last_jump.is_some_and(|t| t.elapsed() < Duration::from_millis(1)) {
                run.wait(1.0)?;
            }
            last_jump = Some(Instant::now());
        }
        at = next;
    }
    Ok(())
}

/// Runs one operation and returns the place of the next.
fn step(
    run: &mut Run,
    line: usize,
    op: &Op,
    at: usize,
    counters: &mut [Option<u32>],
) -> Result<usize, Halt> {
    let clicks = |run: &mut Run, button: Button, double: bool| -> Outcome {
        run.click(button, CLICK_HOLD_MS)?;
        if double {
            run.wait(CLICK_HOLD_MS)?;
            run.click(button, CLICK_HOLD_MS)?;
        }
        Ok(())
    };
    match op {
        Op::Click { button, double, at } => {
            if let Some((x, y)) = at {
                run.move_to(*x, *y);
            }
            clicks(run, *button, *double)?;
        }
        Op::ClickImage { button, double, image, timeout } => {
            let hit = run.await_image(image, *timeout)?;
            let name = run.world.image_name(image);
            run.control.log(
                line,
                tr!(
                    "Bild „{name}“ angeklickt bei {}, {}",
                    "Clicked image “{name}” at {}, {}",
                    hit.click.x,
                    hit.click.y
                ),
            );
            run.click_at(hit.click, *button)?;
            if *double {
                run.wait(CLICK_HOLD_MS)?;
                run.click(*button, CLICK_HOLD_MS)?;
            }
        }
        Op::Button { button, down } => run.button(*button, *down),
        Op::Move { x, y, ms } if *ms > 0.0 => run.glide(*x, *y, *ms)?,
        Op::Move { x, y, .. } => run.move_to(*x, *y),
        Op::MoveBy { dx, dy } => run.move_by(*dx, *dy),
        Op::Scroll { dx, dy } => run.scroll(*dx, *dy),
        Op::Tap { keys, hold } => {
            let (last, before) = keys.split_last().expect("the parser wants at least one key");
            for key in before {
                run.key(*key, true);
            }
            run.tap(*last, *hold)?;
            for key in before.iter().rev() {
                run.key(*key, false);
            }
        }
        Op::Key { key, down } => run.key(*key, *down),
        Op::Type(text) => run.text(text),
        Op::Wait { min, max } => run.wait(min + fastrand::f64() * (max - min))?,
        Op::Await { test, gone, timeout } => {
            let seen = run.until(*timeout, |run| {
                let (is, _, seen) = test.look(run)?;
                Ok((is != *gone).then_some(seen))
            })?;
            let what = test.describe(run);
            match seen {
                Some(seen) => run.control.log(line, format!("{what}: {seen}")),
                None => {
                    let seconds = (timeout / 100.0).round() / 10.0;
                    return Err(Halt::Failed(if *gone {
                        tr!(
                            "{what} ist nach {seconds} s immer noch da.",
                            "{what} is still there after {seconds} s."
                        )
                    } else {
                        tr!(
                            "{what} ist nach {seconds} s nicht erschienen.",
                            "{what} did not appear within {seconds} s."
                        )
                    }));
                }
            }
        }
        Op::Unless { test, wanted, to } => {
            let (is, _, seen) = test.look(run)?;
            let what = test.describe(run);
            run.control.log(line, format!("{what}: {seen}"));
            if is != *wanted {
                return Ok(*to);
            }
        }
        Op::Jump { to } => return Ok(*to),
        Op::LoopStart { slot, count } => counters[*slot] = *count,
        Op::LoopNext { slot, end } => match &mut counters[*slot] {
            None => {}
            Some(0) => return Ok(*end),
            Some(left) => *left -= 1,
        },
        Op::RunMacro(id) => {
            let item = run.world.find_macro(id)?;
            for _ in 0..item.repeat.max(1) {
                playback::once(run, &item)?;
            }
        }
        Op::Start { kind, id } => run.world.clone().start(*kind, id)?,
        Op::StopOther { kind, id } => run.world.stop(*kind, id),
        Op::Log(text) => run.control.log(line, text.clone()),
        Op::Stop => return Err(Halt::Stopped),
    }
    Ok(at + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Action, Macro, Step};
    use crate::run::testing::{run_on, Stage};
    use std::sync::Arc;

    fn names() -> Names {
        Names {
            images: vec![("OK-Knopf".into(), "ok".into()), ("Nie".into(), "never".into())],
            profiles: vec![
                (Kind::Macro, "Gruß".into(), "m1".into()),
                (Kind::Clicker, "Schnell".into(), "c1".into()),
                (Kind::Afk, "Wach".into(), "a1".into()),
            ],
        }
    }

    fn stage() -> Stage {
        let steps = vec![Step { wait: 0.0, action: Action::Text { text: "Hallo".into() } }];
        Stage {
            appears_after: [("ok".to_string(), 1)].into(),
            pixel: Rgb([200, 0, 0]),
            macros: vec![Macro { id: "m1".into(), steps, ..Default::default() }],
            ..Default::default()
        }
    }

    fn execute(text: &str) -> (Outcome, Vec<String>, Vec<String>, Arc<Stage>) {
        let stage = Arc::new(stage());
        let (mut r, notebook) = run_on(stage.clone());
        let program = parse(text, &names()).expect("script is fine");
        let outcome = run(&mut r, &program);
        let log = r.control.take_log().into_iter().map(|l| format!("{} {}", l.line, l.text)).collect();
        drop(r);
        (outcome, notebook.read(), log, stage)
    }

    fn problems(text: &str) -> Vec<(usize, String)> {
        parse(text, &names()).unwrap_err().into_iter().map(|p| (p.line, p.message)).collect()
    }

    #[test]
    fn a_mistake_in_the_first_line_of_a_block_is_reported_once() {
        for text in ["if image \"Fehlt\"\n  click\nelse\n  stop\nend", "loop zwei\n  break\nend"] {
            let problems = parse(text, &Names::default()).unwrap_err();
            assert_eq!(problems.iter().map(|p| p.line).collect::<Vec<_>>(), [1], "{text}");
        }
    }

    #[test]
    fn simple_commands() {
        let (outcome, did, _, _) = execute(
            "# Kommentar\n\
             click right 10 -20   // hinten geht auch\n\
             key ctrl+c\n\
             type \"Hallo // Welt\"\n\
             scroll down 3\n\
             moveby 5 -5\n\
             press left\n\
             move 1 2\n\
             release left",
        );
        assert_eq!(outcome, Ok(()));
        let expected = [
            "move 10 -20", "Right down", "Right up", "ctrl down", "c down", "c up", "ctrl up",
            "text Hallo // Welt", "scroll 0 -3", "moveby 5 -5", "Left down", "move 1 2", "Left up",
        ];
        assert_eq!(did, expected);
    }

    #[test]
    fn loops_nest_and_restart() {
        let (_, did, _, _) =
            execute("loop 2\n type \"a\"\n loop 3\n  type \"b\"\n end\nend\ntype \"c\"");
        assert_eq!(did.join(","), "text a,text b,text b,text b,text a,text b,text b,text b,text c");
        let (_, did, _, _) = execute("loop 0\n type \"a\"\nend\ntype \"c\"");
        assert_eq!(did, ["text c"]);
    }

    #[test]
    fn break_leaves_only_the_inner_loop() {
        let (_, did, _, _) = execute(
            "loop 2\n loop\n  type \"a\"\n  if pixel 0 0 #c80000\n   break\n  end\n end\n type \"b\"\nend",
        );
        assert_eq!(did, ["text a", "text b", "text a", "text b"]);
    }

    #[test]
    fn conditions_take_the_right_branch() {
        // The first look does not see the picture yet, the second does.
        let script = "if image \"ok-knopf\"\n type \"da\"\nelse\n type \"weg\"\nend\n";
        let (_, did, log, _) = execute(&script.repeat(2));
        assert_eq!(did, ["text weg", "text da"]);
        assert_eq!(log, ["1 Bild „OK“: nicht zu sehen", "6 Bild „OK“: 97 % bei 7, 8"]);

        let (_, did, _, _) = execute("if not pixel 0 0 #ff0000 tolerance 60\n type \"x\"\nend\ntype \"y\"");
        assert_eq!(did, ["text y"]);
    }

    #[test]
    fn goto_jumps_both_ways() {
        let (_, did, _, _) = execute(
            "goto los\nlabel zurück\ntype \"zurück\"\nstop\ntype \"nie\"\nlabel los\ntype \"los\"\ngoto zurück",
        );
        assert_eq!(did, ["text los", "text zurück"]);
    }

    #[test]
    fn pictures_are_awaited_and_clicked() {
        let (outcome, did, log, _) = execute("click image \"OK-Knopf\" timeout 1s");
        assert_eq!(outcome, Ok(()));
        assert_eq!(did, ["move 7 8", "Left down", "Left up"]);
        assert_eq!(log, ["1 Bild „OK“ angeklickt bei 7, 8"]);

        let (outcome, _, _, _) = execute("wait 1ms\nwait image \"Nie\" timeout 100ms");
        let message = "Zeile 2: Bild „NEVER“ ist nach 0.1 s nicht erschienen.";
        assert_eq!(outcome, Err(Halt::Failed(message.into())));
        assert_eq!(execute("wait no image \"Nie\"").0, Ok(()));
    }

    #[test]
    fn other_profiles_can_be_used() {
        let (_, did, _, stage) =
            execute("run macro \"Gruß\"\nstart clicker \"Schnell\"\nstop clicker \"schnell\"");
        assert_eq!(did, ["text Hallo"]);
        assert_eq!(*stage.calls.lock().unwrap(), ["start Clicker c1", "stop Clicker c1"]);
        let (_, _, _, stage) = execute("start afk \"Wach\"\nstop afk \"Wach\"");
        assert_eq!(*stage.calls.lock().unwrap(), ["start Afk a1", "stop Afk a1"]);
    }

    #[test]
    fn an_empty_endless_loop_does_not_burn_the_processor() {
        let (mut r, _) = run_on(Arc::default());
        let control = r.control.clone();
        let program = parse("loop\nend", &names()).unwrap();
        let running = std::thread::spawn(move || run(&mut r, &program));
        std::thread::sleep(Duration::from_millis(200));
        control.stop();
        assert_eq!(running.join().unwrap(), Err(Halt::Stopped));
        let count = control.count.load(std::sync::atomic::Ordering::Relaxed);
        assert!(count < 1000, "{count} Schritte in 200 ms");
    }

    #[test]
    fn every_faulty_line_is_reported() {
        let found = problems("klick\nclick 5\nloop\nwait bald\ntype hallo\nclick image \"Fehlt\"\ngoto x\nend\nend");
        let lines: Vec<usize> = found.iter().map(|p| p.0).collect();
        assert_eq!(lines, [1, 2, 4, 5, 6, 7, 9], "{found:?}");
        assert_eq!(found[0].1, "Den Befehl „klick“ gibt es nicht.");
        assert_eq!(found[3].1, "Schreibe den Text in Anführungszeichen: \"hallo\"");
        assert_eq!(problems("if image \"OK-Knopf\""), [(1, "Zu diesem „if“ fehlt das „end“.".into())]);
        assert_eq!(problems("else").len(), 1);
        assert_eq!(problems("break").len(), 1);
        assert_eq!(problems("click 1 2 3"), [(1, "„3“ ist hier zu viel.".into())]);
        assert_eq!(problems("type \"offen").len(), 1);
    }

    #[test]
    fn everything_is_also_said_in_english() {
        crate::lang::choose(crate::lang::Language::En);
        let found = problems("klick\nclick 5\nwait soon\ntype hello\nclick 1 2 3\nloop");
        let messages: Vec<&str> = found.iter().map(|p| p.1.as_str()).collect();
        assert_eq!(
            messages,
            [
                "There is no command “klick”.",
                "Expected y here.",
                "“soon” is not a time. Correct are 250ms, 1.5s, 2m or 100-300ms.",
                "Put the text in quotation marks: \"hello\"",
                "“3” does not belong here.",
                "This “loop” has no “end”.",
            ]
        );
        let (outcome, _, log, _) =
            execute("click image “OK-Knopf”\nwait image \"Nie\" timeout 100ms");
        assert_eq!(log, ["1 Clicked image “OK” at 7, 8"]);
        let message = "Line 2: Image “NEVER” did not appear within 0.1 s.";
        assert_eq!(outcome, Err(Halt::Failed(message.into())));
    }

    #[test]
    fn times() {
        assert_eq!(time("250"), Ok((250.0, 250.0)));
        assert_eq!(time("1,5s"), Ok((1500.0, 1500.0)));
        assert_eq!(time("100-300"), Ok((100.0, 300.0)));
        assert_eq!(time("1-2s"), Ok((1000.0, 2000.0)));
        assert_eq!(time("500ms-1s"), Ok((500.0, 1000.0)));
        for wrong in ["", "s", "1h", "300-100", "-5", "1.2.3"] {
            assert!(time(wrong).is_err(), "{wrong}");
        }
    }
}
