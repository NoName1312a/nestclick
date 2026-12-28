//! Freezes the screen and lets the user pick an area or a point on it, with a magnifier.
//! Also shows a short frame around a picture that was found.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Once;

use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreateSolidBrush,
    DeleteDC, DeleteObject, EndPaint, FillRect, FrameRect, GetMonitorInfoW, GetTextExtentPoint32W,
    InvalidateRect, MonitorFromPoint, SelectObject, SetBkMode, SetStretchBltMode, SetTextColor,
    StretchBlt, TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, COLORONCOLOR, DIB_RGB_COLORS, HDC,
    HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, VK_ESCAPE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetWindowLongPtrW, LoadCursorW, PostQuitMessage, RegisterClassW, SetForegroundWindow,
    SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, ShowWindow, GWLP_USERDATA, IDC_CROSS,
    LWA_COLORKEY, MSG, SW_SHOWNA, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WNDPROC, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::lang::tr;
use crate::model::{Rect, Rgb};
use crate::screen::{grab, intersect, virtual_screen, Picture};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Area,
    Point,
}

pub struct Pick {
    /// In desktop pixels; 1 x 1 for a point.
    pub rect: Rect,
    pub picture: Picture,
}

impl Pick {
    pub fn color(&self) -> Rgb {
        self.picture.pixel(0, 0)
    }
}

/// Smaller areas are taken for a slip of the hand.
const MIN_AREA: i32 = 5;

const ZOOM: i32 = 9;
/// Odd, so there is a middle pixel.
const ZOOM_PIXELS: i32 = 17;
const LENS: i32 = ZOOM * ZOOM_PIXELS;
const LABEL_HEIGHT: i32 = 30;
const LENS_DISTANCE: i32 = 26;

const YELLOW: u32 = colorref(0xF2B21B);
const PETROL: u32 = colorref(0x0E4C5C);
const WHITE: u32 = colorref(0xFFFFFF);
/// Shown as transparent in the frame window.
const KEY: u32 = colorref(0x010203);

/// Windows wants colours as 0x00BBGGRR.
const fn colorref(rgb: u32) -> u32 {
    (rgb & 0xFF) << 16 | (rgb & 0xFF00) | rgb >> 16
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A bitmap one can draw on.
struct Layer {
    dc: HDC,
    bitmap: HGDIOBJ,
    before: HGDIOBJ,
}

impl Layer {
    unsafe fn new(width: i32, height: i32, fill: impl Iterator<Item = u32>) -> Option<Layer> {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..zeroed()
        };
        let dc = CreateCompatibleDC(null_mut());
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() || bits.is_null() {
            DeleteDC(dc);
            return None;
        }
        let count = width as usize * height as usize;
        let target = std::slice::from_raw_parts_mut(bits as *mut u32, count);
        for (place, value) in target.iter_mut().zip(fill) {
            *place = value;
        }
        Some(Layer { dc, bitmap, before: SelectObject(dc, bitmap) })
    }
}

impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.before);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

struct Picker {
    mode: Mode,
    desktop: Rect,
    shot: Picture,
    bright: Layer,
    dim: Layer,
    canvas: Layer,
    font: HGDIOBJ,
    cursor: POINT,
    start: Option<POINT>,
    done: Option<Rect>,
    /// Esc was already down when the picker opened.
    esc_down: bool,
}

/// Blocks until the user has chosen or cancelled with Esc or the right button.
pub fn pick(mode: Mode) -> Result<Option<Pick>, String> {
    std::thread::spawn(move || unsafe { run_picker(mode) })
        .join()
        .unwrap_or_else(|_| Err(tr!("Die Auswahl ist abgestürzt.", "The selection crashed.")))
}

unsafe fn register(name: PCWSTR, procedure: WNDPROC) {
    let class = WNDCLASSW {
        lpfnWndProc: procedure,
        hInstance: GetModuleHandleW(null()),
        hCursor: LoadCursorW(null_mut(), IDC_CROSS),
        lpszClassName: name,
        ..zeroed()
    };
    RegisterClassW(&class);
}

unsafe fn message_loop() {
    let mut message: MSG = zeroed();
    while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
        DispatchMessageW(&message);
    }
}

unsafe fn run_picker(mode: Mode) -> Result<Option<Pick>, String> {
    static CLASS: Once = Once::new();
    let class = wide("KlickwerkPicker");
    CLASS.call_once(|| register(class.as_ptr(), Some(picker_procedure)));

    SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let desktop = virtual_screen();
    let shot = grab(desktop)?;
    let failed = || {
        tr!("Für die Auswahl fehlt der Speicher.", "There is not enough memory for the selection.")
    };
    let (w, h) = (desktop.w, desktop.h);
    let bright = Layer::new(w, h, shot.pixels.iter().copied()).ok_or_else(failed)?;
    // Halves every channel at once.
    let dim = Layer::new(w, h, shot.pixels.iter().map(|p| (p >> 1) & 0x7F7F7F)).ok_or_else(failed)?;
    let canvas = Layer::new(w, h, std::iter::empty()).ok_or_else(failed)?;
    let face = wide("Bahnschrift");
    let font = CreateFontW(19, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
    let mut cursor = POINT { x: 0, y: 0 };
    GetCursorPos(&mut cursor);
    let mut picker = Box::new(Picker {
        mode,
        desktop,
        shot,
        bright,
        dim,
        canvas,
        font,
        cursor: POINT { x: cursor.x - desktop.x, y: cursor.y - desktop.y },
        start: None,
        done: None,
        esc_down: GetAsyncKeyState(VK_ESCAPE as i32) < 0,
    });

    let title = wide("Klickwerk Auswahl");
    let window = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        class.as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        desktop.x,
        desktop.y,
        desktop.w,
        desktop.h,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if window.is_null() {
        DeleteObject(font);
        return Err(tr!(
            "Windows hat die Auswahl nicht geöffnet.",
            "Windows did not open the selection."
        ));
    }
    SetWindowLongPtrW(window, GWLP_USERDATA, &mut *picker as *mut Picker as isize);
    ShowWindow(window, SW_SHOWNA);
    SetForegroundWindow(window);
    // Coming from a hotkey, Windows may keep the keyboard with the other program. So Esc is
    // looked up instead of waiting for a key message.
    SetTimer(window, 1, 30, None);
    message_loop();
    DeleteObject(font);

    Ok(picker.done.map(|area| Pick {
        rect: Rect { x: area.x + desktop.x, y: area.y + desktop.y, ..area },
        picture: picker.shot.cut(area),
    }))
}

impl Picker {
    fn selection(&self) -> Option<Rect> {
        let start = self.start?;
        let (x, y) = (start.x.min(self.cursor.x), start.y.min(self.cursor.y));
        Some(Rect {
            x,
            y,
            w: (start.x - self.cursor.x).abs() + 1,
            h: (start.y - self.cursor.y).abs() + 1,
        })
    }

    /// Next to the cursor, on the side where the monitor has room.
    unsafe fn lens(&self) -> Rect {
        let on_desktop =
            POINT { x: self.cursor.x + self.desktop.x, y: self.cursor.y + self.desktop.y };
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromPoint(on_desktop, MONITOR_DEFAULTTONEAREST), &mut info);
        let (w, h) = (LENS + 2, LENS + LABEL_HEIGHT + 2);
        let right = info.rcMonitor.right - self.desktop.x;
        let bottom = info.rcMonitor.bottom - self.desktop.y;
        let beside = |at: i32, size: i32, edge: i32| {
            if at + LENS_DISTANCE + size <= edge {
                at + LENS_DISTANCE
            } else {
                at - LENS_DISTANCE - size
            }
        };
        Rect { x: beside(self.cursor.x, w, right), y: beside(self.cursor.y, h, bottom), w, h }
    }

    unsafe fn invalidate(&self, window: HWND) {
        for area in [Some(self.lens()), self.selection()].into_iter().flatten() {
            let rect = RECT {
                left: area.x - 2,
                top: area.y - 2,
                right: area.x + area.w + 2,
                bottom: area.y + area.h + 2,
            };
            InvalidateRect(window, &rect, 0);
        }
    }

    fn label(&self) -> String {
        match self.selection().filter(|_| self.mode == Mode::Area) {
            Some(area) => format!("{} × {}", area.w, area.h),
            None if self.mode == Mode::Area => tr!("Rahmen ziehen", "Drag a frame"),
            None => {
                let color = self.shot.pixel(self.cursor.x as usize, self.cursor.y as usize);
                String::from(color)
            }
        }
    }

    unsafe fn paint(&self, window: HWND) {
        let mut info: PAINTSTRUCT = zeroed();
        let target = BeginPaint(window, &mut info);
        let dirty = info.rcPaint;
        let (w, h) = (dirty.right - dirty.left, dirty.bottom - dirty.top);
        let canvas = self.canvas.dc;
        let base = if self.mode == Mode::Area { self.dim.dc } else { self.bright.dc };
        BitBlt(canvas, dirty.left, dirty.top, w, h, base, dirty.left, dirty.top, SRCCOPY);
        let yellow = CreateSolidBrush(YELLOW);
        let petrol = CreateSolidBrush(PETROL);

        if let Some(area) = self.selection().filter(|_| self.mode == Mode::Area) {
            BitBlt(canvas, area.x, area.y, area.w, area.h, self.bright.dc, area.x, area.y, SRCCOPY);
            frame(canvas, Rect { x: area.x - 1, y: area.y - 1, w: area.w + 2, h: area.h + 2 }, yellow);
        }

        let lens = self.lens();
        let half = ZOOM_PIXELS / 2;
        SetStretchBltMode(canvas, COLORONCOLOR);
        fill(canvas, lens, petrol);
        StretchBlt(
            canvas,
            lens.x + 1,
            lens.y + 1,
            LENS,
            LENS,
            self.bright.dc,
            self.cursor.x - half,
            self.cursor.y - half,
            ZOOM_PIXELS,
            ZOOM_PIXELS,
            SRCCOPY,
        );
        let middle = half * ZOOM + 1;
        let spot = Rect { x: lens.x + middle, y: lens.y + middle, w: ZOOM, h: ZOOM };
        frame(canvas, spot, yellow);

        let text = wide(&self.label());
        let length = text.len() as i32 - 1;
        let font_before = SelectObject(canvas, self.font);
        SetBkMode(canvas, TRANSPARENT as i32);
        SetTextColor(canvas, WHITE);
        let mut size = SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(canvas, text.as_ptr(), length, &mut size);
        let x = lens.x + (lens.w - size.cx) / 2;
        let y = lens.y + LENS + 1 + (LABEL_HEIGHT - size.cy) / 2;
        TextOutW(canvas, x, y, text.as_ptr(), length);
        SelectObject(canvas, font_before);

        DeleteObject(yellow);
        DeleteObject(petrol);
        BitBlt(target, dirty.left, dirty.top, w, h, canvas, dirty.left, dirty.top, SRCCOPY);
        EndPaint(window, &info);
    }
}

unsafe fn fill(dc: HDC, area: Rect, brush: HGDIOBJ) {
    let rect =
        RECT { left: area.x, top: area.y, right: area.x + area.w, bottom: area.y + area.h };
    FillRect(dc, &rect, brush);
}

unsafe fn frame(dc: HDC, area: Rect, brush: HGDIOBJ) {
    let rect =
        RECT { left: area.x, top: area.y, right: area.x + area.w, bottom: area.y + area.h };
    FrameRect(dc, &rect, brush);
}

unsafe extern "system" fn picker_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let Some(picker) = (GetWindowLongPtrW(window, GWLP_USERDATA) as *mut Picker).as_mut() else {
        return DefWindowProcW(window, message, wparam, lparam);
    };
    let at = POINT {
        x: ((lparam & 0xFFFF) as i16 as i32).clamp(0, picker.desktop.w - 1),
        y: (((lparam >> 16) & 0xFFFF) as i16 as i32).clamp(0, picker.desktop.h - 1),
    };
    match message {
        WM_PAINT => picker.paint(window),
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => {
            picker.invalidate(window);
            picker.cursor = at;
            picker.invalidate(window);
        }
        WM_LBUTTONDOWN => {
            picker.cursor = at;
            picker.start = Some(at);
            SetCapture(window);
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            picker.invalidate(window);
            picker.cursor = at;
            let chosen = picker.selection().and_then(|area| match picker.mode {
                Mode::Point => Some(Rect { x: at.x, y: at.y, w: 1, h: 1 }),
                Mode::Area => (area.w >= MIN_AREA && area.h >= MIN_AREA).then_some(area),
            });
            picker.start = None;
            if chosen.is_some() {
                picker.done = chosen;
                DestroyWindow(window);
            }
        }
        WM_RBUTTONUP => {
            DestroyWindow(window);
        }
        WM_TIMER => {
            let down = GetAsyncKeyState(VK_ESCAPE as i32) < 0;
            if down && !picker.esc_down {
                DestroyWindow(window);
            } else {
                picker.esc_down = down;
            }
        }
        WM_DESTROY => {
            SetWindowLongPtrW(window, GWLP_USERDATA, 0);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}

const FRAME: i32 = 4;

/// Shows a frame around a place on the screen for a moment. Clicks go through it.
pub fn flash(area: Rect) {
    let around = Rect {
        x: area.x - FRAME,
        y: area.y - FRAME,
        w: area.w + 2 * FRAME,
        h: area.h + 2 * FRAME,
    };
    if intersect(around, virtual_screen()).is_none() {
        return;
    }
    std::thread::spawn(move || unsafe {
        static CLASS: Once = Once::new();
        let class = wide("KlickwerkFrame");
        CLASS.call_once(|| register(class.as_ptr(), Some(frame_procedure)));
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let window = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            around.x,
            around.y,
            around.w,
            around.h,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if window.is_null() {
            return;
        }
        SetLayeredWindowAttributes(window, KEY, 255, LWA_COLORKEY);
        ShowWindow(window, SW_SHOWNA);
        SetTimer(window, 1, 1800, None);
        message_loop();
    });
}

unsafe extern "system" fn frame_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_PAINT => {
            let mut info: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(window, &mut info);
            let mut rect: RECT = zeroed();
            windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(window, &mut rect);
            let whole = Rect { x: 0, y: 0, w: rect.right, h: rect.bottom };
            let yellow = CreateSolidBrush(YELLOW);
            let key = CreateSolidBrush(KEY);
            fill(dc, whole, yellow);
            let inner = Rect {
                x: FRAME,
                y: FRAME,
                w: whole.w - 2 * FRAME,
                h: whole.h - 2 * FRAME,
            };
            fill(dc, inner, key);
            DeleteObject(yellow);
            DeleteObject(key);
            EndPaint(window, &info);
        }
        WM_TIMER => {
            DestroyWindow(window);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    0
}
