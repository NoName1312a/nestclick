//! Reads keyboard and mouse system-wide: for hotkeys, for recording, and for picking a hotkey.

use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
};
use windows_sys::Win32::UI::HiDpi::{
    SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK,
    KBDLLHOOKSTRUCT, LLKHF_UP, MSG, MSLLHOOKSTRUCT, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_XBUTTONDOWN, WM_XBUTTONUP,
};

use crate::input::OWN_INPUT;
use crate::keys::{matching, Hotkey, Key, Main, Mods};
use crate::model::{Button, Kind};
use crate::recorder::Raw;

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Record,
    Pause,
    Panic,
    Capture,
    Profile(Kind, String),
}

struct Hub {
    thread: AtomicU32,
    bindings: RwLock<Vec<(Hotkey, Target)>>,
    fired: Sender<Target>,
    recording: Mutex<Option<Sender<(Instant, Raw)>>>,
    /// Someone is waiting for the user to press a new hotkey.
    asking: Mutex<Option<Sender<Option<Hotkey>>>>,
    running: AtomicBool,
    /// Pressed keys and buttons that were taken as a hotkey. Their release belongs to it too.
    taken_keys: [AtomicBool; 256],
    taken_buttons: [AtomicBool; 5],
}

static HUB: OnceLock<Hub> = OnceLock::new();

/// Tells the hook thread that the mouse hook may have to come or go.
const WM_CHECK_MOUSE: u32 = WM_APP + 1;

/// Fake Ctrl that Windows sends along with AltGr.
const ALTGR_CTRL_SCAN: u32 = 0x21D;

/// Keys typed as characters by other programs have no key code of their own.
const VK_PACKET: u32 = 0xE7;

fn hub() -> &'static Hub {
    HUB.get().expect("hooks::start runs first")
}

/// Starts the hook thread. The receiver gets every hotkey that is pressed.
pub fn start() -> Receiver<Target> {
    let (fired, receiver) = channel();
    let new = HUB.set(Hub {
        thread: AtomicU32::new(0),
        bindings: RwLock::default(),
        fired,
        recording: Mutex::default(),
        asking: Mutex::default(),
        running: AtomicBool::new(false),
        taken_keys: [const { AtomicBool::new(false) }; 256],
        taken_buttons: [const { AtomicBool::new(false) }; 5],
    });
    assert!(new.is_ok(), "hooks::start runs only once");
    std::thread::spawn(hook_thread);
    while hub().thread.load(Ordering::Acquire) == 0 {
        std::thread::sleep(Duration::from_millis(1));
    }
    receiver
}

fn hook_thread() {
    unsafe {
        // Every mouse move waits for this thread, so it must never wait for others.
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let module = GetModuleHandleW(std::ptr::null());
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_keyboard), module, 0);
        let mut mouse: HHOOK = null_mut();
        let mut message: MSG = std::mem::zeroed();
        hub().thread.store(GetCurrentThreadId(), Ordering::Release);
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            if message.message != WM_CHECK_MOUSE {
                continue;
            }
            let wanted = wants_mouse();
            if wanted && mouse.is_null() {
                mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), module, 0);
            } else if !wanted && !mouse.is_null() {
                UnhookWindowsHookEx(mouse);
                mouse = null_mut();
            }
        }
    }
}

/// The mouse hook only runs when needed: it sits in the way of every mouse movement.
fn wants_mouse() -> bool {
    let hub = hub();
    hub.recording.lock().unwrap().is_some()
        || hub.asking.lock().unwrap().is_some()
        || hub.bindings.read().unwrap().iter().any(|(h, _)| matches!(h.main, Main::Mouse(_)))
}

fn check_mouse() {
    unsafe { PostThreadMessageW(hub().thread.load(Ordering::Acquire), WM_CHECK_MOUSE, 0, 0) };
}

pub fn bind(bindings: Vec<(Hotkey, Target)>) {
    *hub().bindings.write().unwrap() = bindings;
    check_mouse();
}

/// While something runs, hotkeys also work with extra modifiers held (see `keys::matching`).
pub fn set_running(running: bool) {
    hub().running.store(running, Ordering::Relaxed);
}

pub fn record() -> Receiver<(Instant, Raw)> {
    let (sender, receiver) = channel();
    *hub().recording.lock().unwrap() = Some(sender);
    check_mouse();
    receiver
}

/// Ends the recording; the receiver finishes after the last event.
pub fn stop_recording() {
    *hub().recording.lock().unwrap() = None;
    check_mouse();
}

/// Waits for the next key or side button. None after Esc or when nothing comes.
pub fn ask(timeout: Duration) -> Option<Hotkey> {
    let (sender, receiver) = channel();
    *hub().asking.lock().unwrap() = Some(sender);
    check_mouse();
    let answer = receiver.recv_timeout(timeout).ok().flatten();
    *hub().asking.lock().unwrap() = None;
    check_mouse();
    answer
}

pub fn stop_asking() {
    if let Some(sender) = hub().asking.lock().unwrap().take() {
        let _ = sender.send(None);
    }
}

fn mods_now() -> Mods {
    let down = |code: i32| unsafe { GetAsyncKeyState(code) } < 0;
    Mods { ctrl: down(0x11), shift: down(0x10), alt: down(0x12), win: down(0x5B) || down(0x5C) }
}

/// Handles a press or release that could be a hotkey. True: nobody else gets to see it.
fn take(main: Main, down: bool, taken: &AtomicBool) -> bool {
    if !down {
        return taken.swap(false, Ordering::Relaxed);
    }
    if taken.load(Ordering::Relaxed) {
        return true; // Keyboard repeat.
    }
    let hub = hub();
    if let Some(sender) = hub.asking.lock().unwrap().take() {
        let answer = (main != Main::Key(Key(0x1B))).then(|| Hotkey { mods: mods_now(), main });
        let _ = sender.send(answer);
        taken.store(true, Ordering::Relaxed);
        return true;
    }
    let bindings = hub.bindings.read().unwrap();
    let running = hub.running.load(Ordering::Relaxed);
    match matching(&bindings, mods_now(), main, running) {
        Some(target) => {
            let _ = hub.fired.send(target.clone());
            taken.store(true, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

fn write_down(raw: Raw) {
    if let Some(sender) = &*hub().recording.lock().unwrap() {
        let _ = sender.send((Instant::now(), raw));
    }
}

unsafe extern "system" fn on_keyboard(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    let event = &*(data as *const KBDLLHOOKSTRUCT);
    let ours = event.dwExtraInfo == OWN_INPUT;
    if code == 0 && !ours && event.vkCode != VK_PACKET && event.scanCode != ALTGR_CTRL_SCAN {
        let key = Key((event.vkCode & 0xFF) as u16);
        let down = event.flags & LLKHF_UP == 0;
        if !key.is_modifier() && take(Main::Key(key), down, &hub().taken_keys[key.0 as usize]) {
            return 1;
        }
        write_down(Raw::Key { key, down });
    }
    CallNextHookEx(null_mut(), code, message, data)
}

unsafe extern "system" fn on_mouse(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    let event = &*(data as *const MSLLHOOKSTRUCT);
    if code == 0 && event.dwExtraInfo != OWN_INPUT && on_mouse_event(message as u32, event) {
        return 1;
    }
    CallNextHookEx(null_mut(), code, message, data)
}

fn on_mouse_event(message: u32, event: &MSLLHOOKSTRUCT) -> bool {
    let POINT { x, y } = event.pt;
    let high_word = (event.mouseData >> 16) as i16;
    let side = if high_word == 1 { Button::X1 } else { Button::X2 };
    let (button, down) = match message {
        WM_MOUSEMOVE => {
            write_down(Raw::Move { x, y });
            return false;
        }
        WM_MOUSEWHEEL => {
            write_down(Raw::Scroll { dx: 0.0, dy: high_word as f64 / 120.0, x, y });
            return false;
        }
        WM_MOUSEHWHEEL => {
            write_down(Raw::Scroll { dx: high_word as f64 / 120.0, dy: 0.0, x, y });
            return false;
        }
        WM_LBUTTONDOWN => (Button::Left, true),
        WM_LBUTTONUP => (Button::Left, false),
        WM_RBUTTONDOWN => (Button::Right, true),
        WM_RBUTTONUP => (Button::Right, false),
        WM_MBUTTONDOWN => (Button::Middle, true),
        WM_MBUTTONUP => (Button::Middle, false),
        WM_XBUTTONDOWN => (side, true),
        WM_XBUTTONUP => (side, false),
        _ => return false,
    };
    // The two main buttons are never hotkeys; without them the PC could not be used any more.
    let may_be_hotkey = !matches!(button, Button::Left | Button::Right);
    if may_be_hotkey && take(Main::Mouse(button), down, &hub().taken_buttons[button as usize]) {
        return true;
    }
    write_down(Raw::Button { button, down, x, y });
    false
}
