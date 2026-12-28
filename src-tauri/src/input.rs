//! Sends mouse and keyboard input to Windows.

use std::mem::{size_of, zeroed};

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_KEYBOARD, INPUT_MOUSE, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC_EX, MOUSEEVENTF_ABSOLUTE,
    MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::keys::Key;
use crate::model::{Button, Point};
use crate::screen::virtual_screen;

/// Marks input this app sent itself, so hotkeys and recording can leave it out.
pub const OWN_INPUT: usize = 0x4B4C_4943;

const WHEEL_NOTCH: f64 = 120.0;

/// Where input goes. The tests use one that only writes down what it was told.
pub trait Output: Send {
    fn cursor(&self) -> Point;
    fn move_to(&mut self, to: Point);
    fn move_by(&mut self, dx: i32, dy: i32);
    fn button(&mut self, button: Button, down: bool);
    fn scroll(&mut self, dx: f64, dy: f64);
    fn key(&mut self, key: Key, down: bool);
    fn text(&mut self, text: &str);
}

pub struct Windows;

fn send(inputs: &[INPUT]) {
    unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
}

fn mouse(flags: u32, dx: i32, dy: i32, data: i32) -> INPUT {
    let mut input: INPUT = unsafe { zeroed() };
    input.r#type = INPUT_MOUSE;
    input.Anonymous.mi.dx = dx;
    input.Anonymous.mi.dy = dy;
    input.Anonymous.mi.mouseData = data as u32;
    input.Anonymous.mi.dwFlags = flags;
    input.Anonymous.mi.dwExtraInfo = OWN_INPUT;
    input
}

fn keyboard(key: u16, scan: u16, flags: u32) -> INPUT {
    let mut input: INPUT = unsafe { zeroed() };
    input.r#type = INPUT_KEYBOARD;
    input.Anonymous.ki.wVk = key;
    input.Anonymous.ki.wScan = scan;
    input.Anonymous.ki.dwFlags = flags;
    input.Anonymous.ki.dwExtraInfo = OWN_INPUT;
    input
}

/// Windows spreads 65536 steps over the desktop and rounds down; rounding up here lands on the
/// exact pixel again.
fn absolute(pixel: i32, start: i32, size: i32) -> i32 {
    let size = size.max(1) as i64;
    let offset = (pixel as i64 - start as i64).clamp(0, size - 1);
    ((offset * 65536 + size - 1) / size) as i32
}

impl Output for Windows {
    fn cursor(&self) -> Point {
        let mut point = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut point) };
        Point { x: point.x, y: point.y }
    }

    fn move_to(&mut self, to: Point) {
        let desktop = virtual_screen();
        send(&[mouse(
            MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
            absolute(to.x, desktop.x, desktop.w),
            absolute(to.y, desktop.y, desktop.h),
            0,
        )]);
    }

    fn move_by(&mut self, dx: i32, dy: i32) {
        send(&[mouse(MOUSEEVENTF_MOVE, dx, dy, 0)]);
    }

    fn button(&mut self, button: Button, down: bool) {
        let (press, release, data) = match button {
            Button::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
            Button::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
            Button::Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
            Button::X1 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 1),
            Button::X2 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 2),
        };
        send(&[mouse(if down { press } else { release }, 0, 0, data)]);
    }

    fn scroll(&mut self, dx: f64, dy: f64) {
        if dy != 0.0 {
            send(&[mouse(MOUSEEVENTF_WHEEL, 0, 0, (dy * WHEEL_NOTCH).round() as i32)]);
        }
        if dx != 0.0 {
            send(&[mouse(MOUSEEVENTF_HWHEEL, 0, 0, (dx * WHEEL_NOTCH).round() as i32)]);
        }
    }

    fn key(&mut self, key: Key, down: bool) {
        // Many games read the scan code and ignore the key code, so both are filled in.
        let scan = unsafe { MapVirtualKeyW(key.0 as u32, MAPVK_VK_TO_VSC_EX) };
        let mut flags = if down { 0 } else { KEYEVENTF_KEYUP };
        if matches!(scan >> 8, 0xE0 | 0xE1) || is_extended(key) {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        send(&[keyboard(key.0, (scan & 0xFF) as u16, flags)]);
    }

    fn text(&mut self, text: &str) {
        for unit in text.replace("\r\n", "\n").encode_utf16() {
            if unit == '\n' as u16 {
                self.key(Key(0x0D), true);
                self.key(Key(0x0D), false);
                continue;
            }
            send(&[
                keyboard(0, unit, KEYEVENTF_UNICODE),
                keyboard(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
            ]);
        }
    }
}

/// Arrow and navigation keys share their codes with the number pad; without the flag Windows
/// takes them for the pad.
fn is_extended(key: Key) -> bool {
    matches!(key.0, 0x21..=0x28 | 0x2C..=0x2E | 0x5B..=0x5D | 0x6F | 0x90 | 0xA3 | 0xA5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pixel_maps_back_to_itself() {
        for (start, size) in [(-1920, 6400), (0, 1920), (-1080, 1502), (0, 1)] {
            for pixel in start..start + size {
                let step = absolute(pixel, start, size) as i64;
                assert_eq!(step * size as i64 / 65536 + start as i64, pixel as i64);
            }
        }
    }

    #[test]
    fn positions_outside_the_desktop_stop_at_its_edge() {
        assert_eq!(absolute(-5000, -1920, 6400), 0);
        assert_eq!(absolute(99999, -1920, 6400), absolute(4479, -1920, 6400));
    }
}
