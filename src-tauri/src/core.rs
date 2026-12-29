//! The heart of the app: starts and stops runs, records, looks for pictures and tells the window.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetForegroundWindow, IsWindowVisible, SetWindowDisplayAffinity, WindowFromPoint,
    GA_ROOT, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

use crate::hooks::{self, Target};
use crate::keys::Hotkey;
use crate::lang::{self, t, tr};
use crate::model::{
    ClickTest, Data, Entry, Image, Kind, Macro, Point, Reaction, Rect, Rgb, Settings, Step, Watch,
};
use crate::overlay::{self, Mode};
use crate::recorder::{Raw, Recorder};
use crate::run::{Control, Halt, Hit, Lane, Lanes, LogLine, Outcome, Run, World};
use crate::screen::{grab, intersect, pixel_at, virtual_screen, Needle, Picture};
use crate::script::{self, Names, Problem};
use crate::store::{new_id, Store};
use crate::{afk, clicker, input, playback, trigger};

struct Job {
    name: String,
    control: Arc<Control>,
    since: Instant,
}

struct Recording {
    steps: Arc<AtomicUsize>,
    worker: JoinHandle<Vec<Step>>,
}

pub struct Core {
    store: Mutex<Store>,
    jobs: Mutex<HashMap<(Kind, String), Job>>,
    /// Last lines of scripts that have ended, not yet shown.
    late_logs: Mutex<Vec<(String, Vec<LogLine>)>>,
    lanes: Arc<Lanes>,
    needles: Mutex<HashMap<String, (u8, Arc<Needle>)>>,
    recording: Mutex<Option<Recording>>,
    picking: AtomicBool,
    app: OnceLock<AppHandle>,
    window: OnceLock<usize>,
    /// Set while the window is left out of screen captures.
    last_search: Mutex<Option<Instant>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JobInfo {
    kind: Kind,
    id: String,
    name: String,
    count: u64,
    paused: bool,
    seconds: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    jobs: Vec<JobInfo>,
    /// Steps recorded so far, while recording.
    recording: Option<usize>,
    lanes: [u32; 5],
}

#[derive(Clone, Debug, Serialize)]
pub struct Notice {
    pub text: String,
    pub error: bool,
}

#[derive(Clone, Debug, Serialize)]
struct Log {
    id: String,
    lines: Vec<LogLine>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    found: bool,
    /// Percent; also given for the best place that was not good enough.
    score: Option<f64>,
    rect: Option<Rect>,
    ms: u64,
}

/// How long the window stays out of captures after the last search.
const HIDDEN_FOR: Duration = Duration::from_millis(1500);

/// Windows shows the change of `SetWindowDisplayAffinity` only a few frames later.
const HIDE_TAKES: Duration = Duration::from_millis(80);

/// Below this, the test calls a picture "not there" instead of naming a best place.
const TEST_FLOOR: f64 = 0.5;

type Work = Box<dyn FnOnce(&mut Run) -> Outcome + Send>;

impl Core {
    pub fn open(folder: &Path) -> Result<(Arc<Core>, Option<String>), String> {
        let (store, notice) = Store::open(folder)?;
        lang::choose(store.data.settings.language);
        let core = Core {
            store: Mutex::new(store),
            jobs: Mutex::default(),
            late_logs: Mutex::default(),
            lanes: Arc::default(),
            needles: Mutex::default(),
            recording: Mutex::default(),
            picking: AtomicBool::new(false),
            app: OnceLock::new(),
            window: OnceLock::new(),
            last_search: Mutex::default(),
        };
        Ok((Arc::new(core), notice))
    }

    /// Connects the core with its window, the hotkeys and the regular status updates.
    pub fn connect(self: &Arc<Self>, app: AppHandle, window: usize) {
        let _ = self.app.set(app);
        let _ = self.window.set(window);
        let fired = hooks::start();
        self.bind();
        let core = self.clone();
        std::thread::spawn(move || {
            for target in fired {
                core.on_hotkey(target);
            }
        });
        let core = self.clone();
        std::thread::spawn(move || core.report());
    }

    fn emit(&self, name: &str, content: impl Serialize + Clone) {
        if let Some(app) = self.app.get() {
            let _ = app.emit(name, content);
        }
    }

    pub fn notice(&self, text: impl Into<String>, error: bool) {
        self.emit("notice", Notice { text: text.into(), error });
    }

    pub fn status(&self) -> Status {
        let mut jobs: Vec<JobInfo> = self
            .jobs
            .lock()
            .unwrap()
            .iter()
            .map(|((kind, id), job)| JobInfo {
                kind: *kind,
                id: id.clone(),
                name: job.name.clone(),
                count: job.control.count.load(Ordering::Relaxed),
                paused: job.control.is_paused(),
                seconds: job.since.elapsed().as_secs(),
            })
            .collect();
        jobs.sort_by(|a, b| a.id.cmp(&b.id));
        let recording = self.recording.lock().unwrap();
        Status {
            jobs,
            recording: recording.as_ref().map(|r| r.steps.load(Ordering::Relaxed)),
            lanes: self.lanes.read(),
        }
    }

    /// Ten times a second: what runs, new log lines, and whether the window may be captured again.
    fn report(&self) {
        let mut last = None;
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let status = self.status();
            hooks::set_running(!status.jobs.is_empty());
            let mut logs = std::mem::take(&mut *self.late_logs.lock().unwrap());
            for ((_, id), job) in self.jobs.lock().unwrap().iter() {
                logs.push((id.clone(), job.control.take_log()));
            }
            for (id, lines) in logs.into_iter().filter(|(_, lines)| !lines.is_empty()) {
                self.emit("log", Log { id, lines });
            }
            if last.as_ref() != Some(&status) {
                self.emit("status", status.clone());
                last = Some(status);
            }
            let mut searched = self.last_search.lock().unwrap();
            if searched.is_some_and(|at| at.elapsed() > HIDDEN_FOR) {
                self.set_affinity(WDA_NONE);
                *searched = None;
            }
        }
    }

    // --- Data ---

    pub fn data(&self) -> Data {
        self.store.lock().unwrap().data.clone()
    }

    pub fn save(&self, entry: Entry) -> Result<(), String> {
        self.store.lock().unwrap().put(entry)?;
        self.bind();
        Ok(())
    }

    pub fn save_settings(&self, settings: Settings) -> Result<(), String> {
        {
            let mut store = self.store.lock().unwrap();
            lang::choose(settings.language);
            store.data.settings = settings;
            store.save()?;
        }
        self.bind();
        Ok(())
    }

    pub fn save_click_test(&self, click_test: ClickTest) -> Result<(), String> {
        let mut store = self.store.lock().unwrap();
        store.data.click_test = click_test;
        store.save()
    }

    pub fn remove(&self, kind: Kind, id: &str) -> Result<(), String> {
        self.stop(kind, id);
        self.store.lock().unwrap().remove(kind, id)?;
        self.bind();
        Ok(())
    }

    pub fn remove_image(&self, id: &str) -> Result<(), String> {
        self.needles.lock().unwrap().remove(id);
        self.store.lock().unwrap().remove_image(id)
    }

    /// Hands the current hotkeys to the hook. Unreadable ones are left out; the window shows them.
    fn bind(&self) {
        if self.app.get().is_none() {
            return;
        }
        let data = self.data();
        let settings = &data.settings;
        let mut wanted = vec![
            (settings.panic_hotkey.clone(), Target::Panic),
            (settings.pause_hotkey.clone(), Target::Pause),
            (settings.record_hotkey.clone(), Target::Record),
            (settings.capture_hotkey.clone(), Target::Capture),
        ];
        let mut add = |kind: Kind, id: &str, hotkey: &Option<String>| {
            wanted.push((hotkey.clone(), Target::Profile(kind, id.to_string())));
        };
        data.clickers.iter().for_each(|i| add(Kind::Clicker, &i.id, &i.hotkey));
        data.macros.iter().for_each(|i| add(Kind::Macro, &i.id, &i.hotkey));
        data.scripts.iter().for_each(|i| add(Kind::Script, &i.id, &i.hotkey));
        data.afks.iter().for_each(|i| add(Kind::Afk, &i.id, &i.hotkey));
        data.triggers.iter().for_each(|i| add(Kind::Trigger, &i.id, &i.hotkey));
        hooks::bind(
            wanted
                .into_iter()
                .filter_map(|(text, target)| Some((Hotkey::parse(&text?).ok()?, target)))
                .collect(),
        );
    }

    fn on_hotkey(self: &Arc<Self>, target: Target) {
        let result = match target {
            Target::Panic => {
                self.stop_all();
                Ok(())
            }
            Target::Pause => {
                self.toggle_pause();
                Ok(())
            }
            Target::Record => self.toggle_recording(),
            Target::Capture => {
                // Takes as long as the user needs; the other hotkeys must keep working.
                let core = self.clone();
                std::thread::spawn(move || {
                    if let Err(message) = core.capture_image() {
                        core.notice(message, true);
                    }
                });
                Ok(())
            }
            Target::Profile(kind, id) => self.toggle(kind, &id),
        };
        if let Err(message) = result {
            self.notice(message, true);
        }
    }

    // --- Runs ---

    /// The work for one run, from the saved entry or from a draft that is not saved yet.
    fn prepare(&self, kind: Kind, id: &str, draft: Option<Entry>) -> Result<(String, Work), String> {
        let data = self.data();
        fn by_id<T: Clone>(list: &[T], same: impl Fn(&T) -> bool) -> Result<T, String> {
            list.iter().find(|i| same(i)).cloned().ok_or_else(|| {
                tr!("Dieses Profil gibt es nicht mehr.", "This profile no longer exists.")
            })
        }
        let entry = match (draft, kind) {
            (Some(draft), _) => draft,
            (None, Kind::Clicker) => Entry::Clicker(by_id(&data.clickers, |i| i.id == id)?),
            (None, Kind::Macro) => Entry::Macro(by_id(&data.macros, |i| i.id == id)?),
            (None, Kind::Script) => Entry::Script(by_id(&data.scripts, |i| i.id == id)?),
            (None, Kind::Afk) => Entry::Afk(by_id(&data.afks, |i| i.id == id)?),
            (None, Kind::Trigger) => Entry::Trigger(by_id(&data.triggers, |i| i.id == id)?),
        };
        Ok(match entry.checked() {
            Entry::Clicker(item) => {
                (item.name.clone(), Box::new(move |run: &mut Run| clicker::run(run, &item)))
            }
            Entry::Macro(item) => {
                if item.steps.is_empty() {
                    return Err(tr!(
                        "„{}“ hat noch keine Schritte.",
                        "“{}” has no steps yet.",
                        item.name
                    ));
                }
                (item.name.clone(), Box::new(move |run: &mut Run| playback::run(run, &item)))
            }
            Entry::Script(item) => {
                let program = script::parse(&item.text, &names(&data)).map_err(|problems| {
                    let first = &problems[0];
                    tr!(
                        "„{}“, Zeile {}: {}",
                        "“{}”, line {}: {}",
                        item.name,
                        first.line,
                        first.message
                    )
                })?;
                (item.name, Box::new(move |run: &mut Run| script::run(run, &program)))
            }
            Entry::Afk(item) => {
                (item.name.clone(), Box::new(move |run: &mut Run| afk::run(run, &item)))
            }
            Entry::Trigger(item) => {
                if let Watch::Image { image } = &item.watch {
                    if !data.images.iter().any(|i| i.id == *image) {
                        return Err(tr!(
                            "Wähle für „{}“ zuerst ein Bild aus.",
                            "Choose an image for “{}” first.",
                            item.name
                        ));
                    }
                }
                if let Reaction::Run { kind, id } = &item.reaction {
                    if *kind == Kind::Trigger {
                        return Err(tr!(
                            "Ein Auslöser kann keinen anderen Auslöser starten.",
                            "A trigger cannot start another trigger."
                        ));
                    }
                    // Finds out now what would otherwise only fail once the picture appears.
                    let _ready = self.prepare(*kind, id, None).map_err(|message| {
                        tr!(
                            "„{}“ kann sein Profil nicht starten: {message}",
                            "“{}” cannot start its profile: {message}",
                            item.name
                        )
                    })?;
                }
                (item.name.clone(), Box::new(move |run: &mut Run| trigger::run(run, &item)))
            }
            Entry::Image(_) => {
                return Err(tr!("Ein Bild kann man nicht starten.", "An image cannot be started."))
            }
        })
    }

    pub fn start(self: &Arc<Self>, kind: Kind, id: &str, draft: Option<Entry>) -> Result<(), String> {
        let (name, work) = self.prepare(kind, id, draft)?;
        let key = (kind, id.to_string());
        let control = Arc::new(Control::default());
        {
            let mut jobs = self.jobs.lock().unwrap();
            if jobs.contains_key(&key) {
                return Ok(());
            }
            let job = Job { name: name.clone(), control: control.clone(), since: Instant::now() };
            jobs.insert(key.clone(), job);
        }
        hooks::set_running(true);
        let core = self.clone();
        std::thread::spawn(move || {
            let world = Arc::new(Eyes(core.clone()));
            let out = Box::new(input::Windows);
            // Dropping the run lets go of held keys, so it happens before the job is removed.
            let outcome = catch_unwind(AssertUnwindSafe(|| {
                work(&mut Run::new(control.clone(), world, core.lanes.clone(), out))
            }))
            .unwrap_or_else(|_| {
                Err(Halt::Failed(tr!(
                    "Interner Fehler, der Lauf ist beendet.",
                    "Internal error, the run has ended."
                )))
            });
            if let Err(Halt::Failed(message)) = &outcome {
                control.log(0, message.clone());
                core.notice(tr!("„{name}“: {message}", "“{name}”: {message}"), true);
            }
            core.late_logs.lock().unwrap().push((key.1.clone(), control.take_log()));
            core.jobs.lock().unwrap().remove(&key);
        });
        Ok(())
    }

    pub fn stop(&self, kind: Kind, id: &str) {
        if let Some(job) = self.jobs.lock().unwrap().get(&(kind, id.to_string())) {
            job.control.stop();
        }
    }

    pub fn toggle(self: &Arc<Self>, kind: Kind, id: &str) -> Result<(), String> {
        let running = self.jobs.lock().unwrap().contains_key(&(kind, id.to_string()));
        if running {
            self.stop(kind, id);
            return Ok(());
        }
        self.start(kind, id, None)
    }

    /// Pauses everything, or resumes when everything is paused already.
    pub fn toggle_pause(&self) {
        let jobs = self.jobs.lock().unwrap();
        let pause = jobs.values().any(|job| !job.control.is_paused());
        for job in jobs.values() {
            job.control.set_paused(pause);
        }
    }

    pub fn stop_all(self: &Arc<Self>) {
        for job in self.jobs.lock().unwrap().values() {
            job.control.stop();
        }
        if self.recording.lock().unwrap().is_some() {
            if let Err(message) = self.toggle_recording() {
                self.notice(message, true);
            }
        }
    }

    /// Before the app ends: nothing may stay pressed.
    pub fn stop_all_and_wait(self: &Arc<Self>) {
        self.stop_all();
        for _ in 0..100 {
            if self.jobs.lock().unwrap().is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    // --- Recording ---

    /// Starts a recording, or ends it and saves it as a new macro.
    pub fn toggle_recording(self: &Arc<Self>) -> Result<(), String> {
        let mut recording = self.recording.lock().unwrap();
        let Some(ended) = recording.take() else {
            let steps = Arc::new(AtomicUsize::new(0));
            let (core, count) = (self.clone(), steps.clone());
            // Asked for here and not in the thread, so ending at once finds something to end.
            let events = hooks::record();
            let worker = std::thread::spawn(move || core.record(events, &count));
            *recording = Some(Recording { steps, worker });
            return Ok(());
        };
        drop(recording);
        hooks::stop_recording();
        let steps = ended
            .worker
            .join()
            .map_err(|_| tr!("Die Aufnahme ist abgestürzt.", "The recording crashed."))?;
        if steps.is_empty() {
            return Err(tr!(
                "Die Aufnahme ist leer. Klicks im Fenster von NestClick zählen nicht mit.",
                "The recording is empty. Clicks in the NestClick window do not count."
            ));
        }
        let name = numbered(t("Aufnahme", "Recording"), self.data().macros.iter().map(|m| &m.name));
        self.add(Entry::Macro(Macro { id: new_id(), name, steps, ..Default::default() }))
    }

    fn record(&self, events: Receiver<(Instant, Raw)>, count: &AtomicUsize) -> Vec<Step> {
        let mut recorder = Recorder::new(Instant::now());
        let mut buttons = 0;
        for (at, raw) in events {
            // What happens on our own window is operating it, not part of the macro. A drag that
            // merely passes over it still counts.
            let own = |x, y| self.is_own_window(Point { x, y });
            let skip = match raw {
                Raw::Move { x, y } => buttons == 0 && own(x, y),
                Raw::Button { down: true, x, y, .. } | Raw::Scroll { x, y, .. } => own(x, y),
                Raw::Button { down: false, .. } | Raw::Key { .. } => false,
            };
            if skip {
                continue;
            }
            match raw {
                Raw::Button { button, down, .. } => {
                    if down {
                        buttons += 1;
                        self.lanes.add_button(button);
                    } else {
                        buttons = (buttons - 1).max(0);
                    }
                }
                Raw::Key { down: true, .. } => self.lanes.add(Lane::Keys),
                Raw::Scroll { .. } => self.lanes.add(Lane::Scroll),
                _ => {}
            }
            recorder.push(at, raw);
            count.store(recorder.count(), Ordering::Relaxed);
        }
        recorder.finish()
    }

    /// Saves something that was made outside the window and tells the window about it.
    fn add(&self, entry: Entry) -> Result<(), String> {
        self.save(entry.clone())?;
        self.emit("added", entry);
        Ok(())
    }

    fn is_own_window(&self, at: Point) -> bool {
        self.window.get().is_some_and(|own| unsafe {
            let window = WindowFromPoint(POINT { x: at.x, y: at.y });
            GetAncestor(window, GA_ROOT) as usize == *own
        })
    }

    fn is_in_front(&self) -> bool {
        self.window.get().is_some_and(|own| unsafe { GetForegroundWindow() } as usize == *own)
    }

    // --- Screen ---

    fn set_affinity(&self, affinity: u32) {
        if let Some(window) = self.window.get() {
            unsafe { SetWindowDisplayAffinity(*window as HWND, affinity) };
        }
    }

    /// Leaves our own window out of captures for a while. It shows the very pictures the search is
    /// looking for.
    fn hide_from_search(&self) {
        let mut searched = self.last_search.lock().unwrap();
        if searched.is_none() {
            self.set_affinity(WDA_EXCLUDEFROMCAPTURE);
            let visible = self
                .window
                .get()
                .is_some_and(|window| unsafe { IsWindowVisible(*window as HWND) } != 0);
            if visible {
                std::thread::sleep(HIDE_TAKES);
            }
        }
        *searched = Some(Instant::now());
    }

    fn image(&self, id: &str) -> Result<Image, String> {
        let store = self.store.lock().unwrap();
        let image = store.data.images.iter().find(|i| i.id == id);
        image.cloned().ok_or_else(|| {
            tr!("Das gesuchte Bild gibt es nicht mehr.", "The image to look for no longer exists.")
        })
    }

    fn needle(&self, image: &Image) -> Result<Arc<Needle>, String> {
        let mut needles = self.needles.lock().unwrap();
        if let Some((tolerance, needle)) = needles.get(&image.id) {
            if *tolerance == image.tolerance {
                return Ok(needle.clone());
            }
        }
        let path = self.store.lock().unwrap().image_path(&image.id)?;
        let needle = Arc::new(Needle::new(&Picture::load(&path)?, image.tolerance)?);
        needles.insert(image.id.clone(), (image.tolerance, needle.clone()));
        Ok(needle)
    }

    /// The best place for the picture on the screen right now, with its share of matching pixels.
    fn search(&self, image: &Image, min: f64) -> Result<Option<(Rect, f64)>, String> {
        let needle = self.needle(image)?;
        let desktop = virtual_screen();
        let area = match image.region {
            Some(region) => intersect(region, desktop).ok_or_else(|| {
                tr!(
                    "Der Suchbereich von „{}“ liegt auf keinem Monitor.",
                    "The search area of “{}” is on no monitor.",
                    image.name
                )
            })?,
            None => desktop,
        };
        self.hide_from_search();
        let screen = grab(area)?;
        Ok(needle.find(&screen, min).map(|found| {
            let rect = Rect {
                x: area.x + found.x as i32,
                y: area.y + found.y as i32,
                w: image.width as i32,
                h: image.height as i32,
            };
            (rect, found.score)
        }))
    }

    pub fn test_image(&self, id: &str) -> Result<TestResult, String> {
        let image = self.image(id)?;
        self.needle(&image)?;
        self.hide_from_search();
        let start = Instant::now();
        let min = image.min_match / 100.0;
        // First as strict as in real use, which is fast. Only then look for a near miss.
        let mut best = self.search(&image, min)?;
        let ms = start.elapsed().as_millis() as u64;
        let found = best.is_some();
        if !found && min > TEST_FLOOR {
            best = self.search(&image, TEST_FLOOR)?;
        }
        if let (true, Some((rect, _))) = (found, best) {
            overlay::flash(rect);
        }
        Ok(TestResult {
            found,
            score: best.map(|b| (b.1 * 1000.0).floor() / 10.0),
            rect: best.map(|b| b.0),
            ms,
        })
    }

    pub fn pick(&self, mode: Mode) -> Result<Option<overlay::Pick>, String> {
        if self.picking.swap(true, Ordering::SeqCst) {
            return Ok(None);
        }
        self.hide_from_search();
        let result = overlay::pick(mode);
        self.picking.store(false, Ordering::SeqCst);
        result
    }

    pub fn capture_image(&self) -> Result<(), String> {
        match self.pick(Mode::Area)? {
            Some(pick) => self.add_picture(&pick.picture, None),
            None => Ok(()),
        }
    }

    pub fn import_image(&self, name: &str, png: &[u8]) -> Result<(), String> {
        self.add_picture(&Picture::from_png(png)?, Some(name))
    }

    fn add_picture(&self, picture: &Picture, name: Option<&str>) -> Result<(), String> {
        let id = new_id();
        let path = {
            let store = self.store.lock().unwrap();
            store.image_path(&id)?
        };
        let default = Image::default();
        let plain = Needle::new(picture, default.tolerance)?.is_plain();
        picture.save(&path)?;
        let data = self.data();
        let taken = data.images.iter().map(|i| &i.name);
        let name = match name.filter(|n| !n.trim().is_empty()) {
            Some(name) if !taken.clone().any(|t| t == name) => name.to_string(),
            Some(name) => numbered(name, taken),
            None => numbered(t("Bild", "Image"), taken),
        };
        let (width, height) = (picture.width as u32, picture.height as u32);
        self.add(Entry::Image(Image { id, name, width, height, ..default }))?;
        if plain {
            self.notice(
                tr!(
                    "Das Bild ist einfarbig und passt auf jede Fläche dieser Farbe. Nimm einen \
                     Ausschnitt mit Rand oder Schrift.",
                    "The image has only one color and matches every area of that color. Capture a \
                     part with an edge or some text."
                ),
                true,
            );
        }
        Ok(())
    }

    pub fn image_file(&self, id: &str) -> Result<Vec<u8>, String> {
        let path = self.store.lock().unwrap().image_path(id)?;
        std::fs::read(path).map_err(|_| tr!("Die Bilddatei fehlt.", "The image file is missing."))
    }

    pub fn check_script(&self, text: &str) -> Vec<Problem> {
        script::parse(text, &names(&self.data())).err().unwrap_or_default()
    }
}

fn names(data: &Data) -> Names {
    let mut profiles = Vec::new();
    let mut add = |kind: Kind, name: &str, id: &str| {
        profiles.push((kind, name.to_string(), id.to_string()));
    };
    data.clickers.iter().for_each(|i| add(Kind::Clicker, &i.name, &i.id));
    data.macros.iter().for_each(|i| add(Kind::Macro, &i.name, &i.id));
    data.scripts.iter().for_each(|i| add(Kind::Script, &i.name, &i.id));
    data.afks.iter().for_each(|i| add(Kind::Afk, &i.name, &i.id));
    data.triggers.iter().for_each(|i| add(Kind::Trigger, &i.name, &i.id));
    let images = data.images.iter().map(|i| (i.name.clone(), i.id.clone())).collect();
    Names { images, profiles }
}

/// "Bild 1", "Bild 2" and so on: the first one that is still free.
fn numbered<'a>(base: &str, taken: impl Iterator<Item = &'a String>) -> String {
    let taken: Vec<&String> = taken.collect();
    (1..)
        .map(|n| format!("{base} {n}"))
        .find(|name| !taken.contains(&name))
        .expect("there is always another number")
}

/// What runs see of the core.
struct Eyes(Arc<Core>);

impl World for Eyes {
    fn find(&self, id: &str) -> Result<Option<Hit>, String> {
        let image = self.0.image(id)?;
        Ok(self.0.search(&image, image.min_match / 100.0)?.map(|(rect, score)| {
            let inside = image.click.unwrap_or(Point { x: rect.w / 2, y: rect.h / 2 });
            Hit { click: Point { x: rect.x + inside.x, y: rect.y + inside.y }, score }
        }))
    }

    fn pixel(&self, x: i32, y: i32) -> Result<Rgb, String> {
        self.0.hide_from_search();
        pixel_at(x, y)
    }

    fn image_name(&self, id: &str) -> String {
        self.0.image(id).map_or_else(|_| "?".into(), |image| image.name)
    }

    fn find_macro(&self, id: &str) -> Result<Macro, String> {
        let data = self.0.data();
        let item = data.macros.into_iter().find(|m| m.id == id);
        item.ok_or_else(|| tr!("Das Makro gibt es nicht mehr.", "The macro no longer exists."))
    }

    fn start(&self, kind: Kind, id: &str) -> Result<(), String> {
        self.0.start(kind, id, None)
    }

    fn stop(&self, kind: Kind, id: &str) {
        self.0.stop(kind, id);
    }

    fn is_own_window(&self, at: Point) -> bool {
        self.0.is_own_window(at)
    }
    fn is_own_window_in_front(&self) -> bool {
        self.0.is_in_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_names_do_not_repeat() {
        let taken = ["Bild 1".to_string(), "Knopf".to_string()];
        assert_eq!(numbered("Bild", taken.iter()), "Bild 2");
        assert_eq!(numbered("Knopf", taken.iter()), "Knopf 1");
    }
}
