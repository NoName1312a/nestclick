//! Reads the screen and looks for pictures on it.

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::Path;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering};

use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
    SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use crate::lang::tr;
use crate::model::{Rect, Rgb};

/// Pixels are 0xAARRGGBB. In a picture an alpha of 0 means: any colour will do.
const OPAQUE: u32 = 0xFF00_0000;

/// Pixels compared first at every position. Most positions fail within a few of them.
const PROBES: usize = 32;

/// More threads barely help and would take the time from the game being watched.
const MAX_THREADS: usize = 8;

pub fn virtual_screen() -> Rect {
    unsafe {
        Rect {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            w: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            h: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

pub fn intersect(a: Rect, b: Rect) -> Option<Rect> {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    let w = (a.x + a.w).min(b.x + b.w) - x;
    let h = (a.y + a.h).min(b.y + b.h) - y;
    (w > 0 && h > 0).then_some(Rect { x, y, w, h })
}

#[derive(Clone)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Picture {
    pub fn pixel(&self, x: usize, y: usize) -> Rgb {
        let value = self.pixels[y * self.width + x];
        Rgb([(value >> 16) as u8, (value >> 8) as u8, value as u8])
    }

    pub fn cut(&self, rect: Rect) -> Picture {
        let (x, y, w, h) = (rect.x as usize, rect.y as usize, rect.w as usize, rect.h as usize);
        let pixels = (y..y + h)
            .flat_map(|row| self.pixels[row * self.width + x..][..w].iter().copied())
            .collect();
        Picture { width: w, height: h, pixels }
    }

    pub fn from_png(bytes: &[u8]) -> Result<Picture, String> {
        let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .map_err(|e| {
                tr!("Das ist kein lesbares PNG ({e}).", "This is not a readable PNG ({e}).")
            })?
            .to_rgba8();
        let pixels = image
            .pixels()
            .map(|p| {
                let [r, g, b, a] = p.0;
                let colour = (r as u32) << 16 | (g as u32) << 8 | b as u32;
                if a >= 128 { OPAQUE | colour } else { colour }
            })
            .collect();
        Ok(Picture { width: image.width() as usize, height: image.height() as usize, pixels })
    }

    pub fn load(path: &Path) -> Result<Picture, String> {
        let bytes = std::fs::read(path).map_err(|e| {
            tr!(
                "Die Bilddatei {} fehlt ({e}).",
                "The image file {} is missing ({e}).",
                path.display()
            )
        })?;
        Picture::from_png(&bytes)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut image = image::RgbaImage::new(self.width as u32, self.height as u32);
        for (target, value) in image.pixels_mut().zip(&self.pixels) {
            let [b, g, r, a] = value.to_le_bytes();
            target.0 = [r, g, b, a];
        }
        image.save(path).map_err(|e| {
            tr!("Das Bild ließ sich nicht speichern: {e}", "The image could not be saved: {e}")
        })
    }
}

/// Copies a part of the screen. Works for the desktop, windows and borderless games; a game in
/// exclusive full screen only gives black.
pub fn grab(rect: Rect) -> Result<Picture, String> {
    let failed = || {
        tr!(
            "Windows hat den Bildschirm nicht herausgegeben.",
            "Windows did not hand over the screen."
        )
    };
    if rect.w <= 0 || rect.h <= 0 {
        return Err(tr!(
            "Der Bereich liegt außerhalb des Bildschirms.",
            "The area is outside the screen."
        ));
    }
    unsafe {
        let screen = GetDC(null_mut());
        if screen.is_null() {
            return Err(failed());
        }
        let memory = CreateCompatibleDC(screen);
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: rect.w,
            biHeight: -rect.h, // top row first
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..zeroed()
        };
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let mut result = Err(failed());
        if !bitmap.is_null() && !bits.is_null() {
            let before = SelectObject(memory, bitmap);
            if BitBlt(memory, 0, 0, rect.w, rect.h, screen, rect.x, rect.y, SRCCOPY) != 0 {
                let count = rect.w as usize * rect.h as usize;
                let pixels = std::slice::from_raw_parts(bits as *const u32, count)
                    .iter()
                    .map(|value| value | OPAQUE)
                    .collect();
                result = Ok(Picture { width: rect.w as usize, height: rect.h as usize, pixels });
            }
            SelectObject(memory, before);
            DeleteObject(bitmap);
        }
        DeleteDC(memory);
        ReleaseDC(null_mut(), screen);
        result
    }
}

pub fn pixel_at(x: i32, y: i32) -> Result<Rgb, String> {
    let spot = Rect { x, y, w: 1, h: 1 };
    let spot = intersect(spot, virtual_screen()).ok_or_else(|| {
        tr!("Der Punkt {x}, {y} liegt auf keinem Monitor.", "The point {x}, {y} is on no monitor.")
    })?;
    Ok(grab(spot)?.pixel(0, 0))
}

fn near(a: u32, b: u32, tolerance: u32) -> bool {
    let close = |shift: u32| ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF) <= tolerance;
    close(16) && close(8) && close(0)
}

/// One part of the picture that has to match on its own.
struct Group {
    /// Column, row, colour. The first `PROBES` entries are spread over the whole group.
    pixels: Vec<(u32, u32, u32)>,
}

/// A picture prepared for searching.
///
/// If one colour fills much of it, its pixels are split into this background and the details, and
/// both must match by themselves. Otherwise a small icon on a plain button would "match" every plain area
/// of that colour, because most of its pixels are just the button.
pub struct Needle {
    width: usize,
    height: usize,
    tolerance: u32,
    groups: Vec<Group>,
}

/// Fewer detail pixels than this are not told apart from noise.
const MIN_DETAILS: usize = 4;

/// Only a colour that fills at least this share of the picture is a background. In a photo no
/// colour does, and the few pixels sharing the most common one must not decide on their own.
const MIN_BACKGROUND: f64 = 0.4;

impl Needle {
    pub fn new(picture: &Picture, tolerance: u8) -> Result<Needle, String> {
        let tolerance = tolerance as u32;
        let solid: Vec<(u32, u32, u32)> = picture
            .pixels
            .iter()
            .enumerate()
            .filter(|(_, value)| **value & OPAQUE != 0)
            .map(|(i, value)| ((i % picture.width) as u32, (i / picture.width) as u32, *value))
            .collect();
        if solid.is_empty() {
            return Err(tr!(
                "Das Bild ist leer oder ganz durchsichtig.",
                "The image is empty or fully transparent."
            ));
        }
        let common = most_common(&solid);
        let (background, details): (Vec<_>, Vec<_>) =
            solid.iter().copied().partition(|p| near(p.2, common, tolerance.max(24)));
        let share = background.len() as f64 / solid.len() as f64;
        let groups = if details.len() < MIN_DETAILS || share < MIN_BACKGROUND {
            vec![solid]
        } else {
            // Details first: they rule out plain areas at once.
            vec![details, background]
        };
        Ok(Needle {
            width: picture.width,
            height: picture.height,
            tolerance,
            groups: groups.into_iter().map(|pixels| Group { pixels: spread(pixels) }).collect(),
        })
    }

    /// True for a picture of a single colour. It would match any area of that colour.
    pub fn is_plain(&self) -> bool {
        self.groups.len() == 1 && {
            let pixels = &self.groups[0].pixels;
            let first = pixels[0].2;
            pixels.iter().filter(|p| !near(p.2, first, 24)).count() < MIN_DETAILS
        }
    }

    /// The share of matching pixels at this position, or None when it stays under `floor`.
    fn score(&self, screen: &Picture, left: usize, top: usize, floor: f64) -> Option<f64> {
        let origin = top * screen.width + left;
        let hit = |p: &(u32, u32, u32)| {
            let at = origin + p.1 as usize * screen.width + p.0 as usize;
            near(screen.pixels[at], p.2, self.tolerance)
        };
        for group in &self.groups {
            let probes = &group.pixels[..group.pixels.len().min(PROBES)];
            // The sample may be unlucky; three standard deviations leave room for that.
            let n = probes.len() as f64;
            let allowed = n * (1.0 - floor) + 3.0 * (n * floor * (1.0 - floor)).sqrt();
            let mut misses = 0.0;
            for probe in probes {
                if !hit(probe) {
                    misses += 1.0;
                    if misses > allowed {
                        return None;
                    }
                }
            }
        }
        let mut worst: f64 = 1.0;
        for group in &self.groups {
            let total = group.pixels.len() as f64;
            let allowed = total * (1.0 - floor) + 1e-9;
            let mut misses = 0.0;
            for pixel in &group.pixels {
                if !hit(pixel) {
                    misses += 1.0;
                    if misses > allowed {
                        return None;
                    }
                }
            }
            worst = worst.min(1.0 - misses / total);
        }
        Some(worst)
    }

    /// The best position with at least `min` (0 to 1) matching; the topmost one if several are
    /// equally good.
    pub fn find(&self, screen: &Picture, min: f64) -> Option<Found> {
        if self.width > screen.width || self.height > screen.height {
            return None;
        }
        let rows = screen.height - self.height + 1;
        let columns = screen.width - self.width + 1;
        let threads = std::thread::available_parallelism()
            .map_or(4, |n| n.get())
            .min(MAX_THREADS)
            .min(rows.div_ceil(16));
        let per_thread = rows.div_ceil(threads);
        // The first block with a perfect match. Later blocks cannot win any more and stop.
        let perfect = AtomicUsize::new(usize::MAX);

        let search = |block: usize| {
            let mut best: Option<Found> = None;
            for y in block * per_thread..rows.min((block + 1) * per_thread) {
                if perfect.load(Ordering::Relaxed) < block {
                    break;
                }
                for x in 0..columns {
                    let floor = best.map_or(min, |b| b.score);
                    let Some(score) = self.score(screen, x, y, floor) else {
                        continue;
                    };
                    if best.is_none_or(|b| score > b.score) {
                        best = Some(Found { x, y, score });
                        if score >= 1.0 {
                            perfect.fetch_min(block, Ordering::Relaxed);
                            return best;
                        }
                    }
                }
            }
            best
        };
        let results: Vec<Option<Found>> = std::thread::scope(|scope| {
            let handles: Vec<_> =
                (0..threads).map(|block| scope.spawn(move || search(block))).collect();
            handles.into_iter().map(|h| h.join().unwrap_or(None)).collect()
        });
        results.into_iter().flatten().fold(None, |best: Option<Found>, next| match best {
            Some(b) if b.score >= next.score => Some(b),
            _ => Some(next),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    pub x: usize,
    pub y: usize,
    pub score: f64,
}

fn most_common(pixels: &[(u32, u32, u32)]) -> u32 {
    // Rounded to 16 levels per channel, so slight noise still counts as one colour.
    let mut counts = std::collections::HashMap::new();
    for (_, _, value) in pixels {
        let entry = counts.entry(value & 0xF0F0F0).or_insert((0usize, *value));
        entry.0 += 1;
    }
    counts.into_values().max_by_key(|(count, value)| (*count, *value)).map_or(0, |(_, value)| value)
}

/// Moves `PROBES` evenly spaced pixels to the front.
fn spread(mut pixels: Vec<(u32, u32, u32)>) -> Vec<(u32, u32, u32)> {
    let len = pixels.len();
    if len > PROBES {
        for i in 0..PROBES {
            // Always at or behind i, so earlier picks are not moved again.
            pixels.swap(i, i.max(i * len / PROBES));
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(width: usize, height: usize, seed: u64) -> Picture {
        let mut rng = fastrand::Rng::with_seed(seed);
        let pixels = (0..width * height).map(|_| OPAQUE | rng.u32(0..0x100_0000)).collect();
        Picture { width, height, pixels }
    }

    fn plain(width: usize, height: usize, colour: u32) -> Picture {
        Picture { width, height, pixels: vec![OPAQUE | colour; width * height] }
    }

    fn paste(target: &mut Picture, source: &Picture, x: usize, y: usize) {
        for row in 0..source.height {
            for column in 0..source.width {
                target.pixels[(y + row) * target.width + x + column] =
                    source.pixels[row * source.width + column];
            }
        }
    }

    /// A button with a small cross on it: almost all of it is one colour.
    fn icon() -> Picture {
        let mut icon = plain(40, 40, 0x336699);
        for i in 15..25 {
            icon.pixels[i * 40 + i] = OPAQUE | 0xFFFFFF;
            icon.pixels[i * 40 + (39 - i)] = OPAQUE | 0xFFFFFF;
        }
        icon
    }

    #[test]
    fn finds_a_picture_exactly_where_it_is() {
        let mut screen = noise(700, 400, 1);
        let picture = noise(31, 17, 2);
        for (x, y) in [(0, 0), (669, 383), (333, 201)] {
            let mut shown = screen.clone();
            paste(&mut shown, &picture, x, y);
            let found = Needle::new(&picture, 0).unwrap().find(&shown, 1.0).unwrap();
            assert_eq!(found, Found { x, y, score: 1.0 });
        }
        paste(&mut screen, &picture, 400, 300);
        paste(&mut screen, &picture, 10, 20);
        let found = Needle::new(&picture, 0).unwrap().find(&screen, 0.9).unwrap();
        assert_eq!((found.x, found.y), (10, 20), "the topmost of two equal matches wins");
    }

    #[test]
    fn a_plain_area_is_not_mistaken_for_an_icon_on_it() {
        let mut screen = plain(600, 400, 0x336699);
        let needle = Needle::new(&icon(), 20).unwrap();
        assert_eq!(needle.find(&screen, 0.9), None);
        paste(&mut screen, &icon(), 321, 123);
        let found = needle.find(&screen, 0.9).unwrap();
        assert_eq!((found.x, found.y, found.score), (321, 123, 1.0));
    }

    #[test]
    fn tolerance_and_minimum_match_are_respected() {
        let picture = noise(40, 40, 3);
        let mut shifted = picture.clone();
        for value in &mut shifted.pixels {
            // Ten levels darker or brighter, whichever stays in range.
            let blue = *value & 0xFF;
            *value = (*value & !0xFF) | if blue > 128 { blue - 10 } else { blue + 10 };
        }
        let mut screen = noise(300, 200, 4);
        paste(&mut screen, &shifted, 50, 60);
        assert_eq!(Needle::new(&picture, 9).unwrap().find(&screen, 0.9), None);
        assert!(Needle::new(&picture, 10).unwrap().find(&screen, 0.9).is_some());

        // A fifth of the picture is covered.
        let mut covered = noise(300, 200, 5);
        paste(&mut covered, &picture, 50, 60);
        paste(&mut covered, &plain(40, 8, 0), 50, 60);
        let needle = Needle::new(&picture, 5).unwrap();
        assert_eq!(needle.find(&covered, 0.9), None);
        let found = needle.find(&covered, 0.7).unwrap();
        assert_eq!((found.x, found.y), (50, 60));
        assert!((found.score - 0.8).abs() < 0.01, "{}", found.score);
    }

    #[test]
    fn transparent_pixels_match_anything() {
        let mut picture = noise(20, 20, 6);
        let mut screen = noise(200, 100, 7);
        paste(&mut screen, &picture, 70, 30);
        for value in &mut picture.pixels[..200] {
            *value = 0x123456;
        }
        let found = Needle::new(&picture, 0).unwrap().find(&screen, 1.0).unwrap();
        assert_eq!((found.x, found.y), (70, 30));
        picture.pixels.fill(0);
        assert!(Needle::new(&picture, 0).is_err());
    }

    #[test]
    fn plain_pictures_are_noticed() {
        assert!(Needle::new(&plain(10, 10, 0x808080), 20).unwrap().is_plain());
        assert!(!Needle::new(&icon(), 20).unwrap().is_plain());
        assert!(!Needle::new(&noise(10, 10, 8), 20).unwrap().is_plain());
    }

    #[test]
    fn a_picture_larger_than_the_screen_is_simply_not_there() {
        assert_eq!(Needle::new(&noise(50, 50, 9), 0).unwrap().find(&noise(40, 90, 9), 0.5), None);
    }

    #[test]
    fn three_monitors_are_searched_quickly() {
        let mut screen = plain(6400, 1502, 0x336699);
        paste(&mut screen, &noise(2000, 1000, 10), 300, 200);
        paste(&mut screen, &icon(), 6300, 1400);
        let needle = Needle::new(&icon(), 20).unwrap();
        let start = std::time::Instant::now();
        let found = needle.find(&screen, 0.92).unwrap();
        assert_eq!((found.x, found.y), (6300, 1400));
        println!("6400 x 1502 searched in {:?}", start.elapsed());
        assert!(start.elapsed().as_millis() < 1500);
    }

    #[test]
    fn png_keeps_every_pixel() {
        let path = std::env::temp_dir().join(format!("klickwerk-{}.png", fastrand::u64(..)));
        let picture = noise(13, 7, 11);
        picture.save(&path).unwrap();
        let loaded = Picture::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!((loaded.width, loaded.height), (13, 7));
        assert_eq!(loaded.pixels, picture.pixels);
        assert!(Picture::from_png(b"kein bild").is_err());
    }
}
