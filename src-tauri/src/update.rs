//! Looks for a newer NestClick on GitHub and swaps the running exe for it.
//! Nothing here runs by itself: the app goes online only when somebody asks for it.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::Duration;

use serde::Deserialize;
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::admin;
use crate::lang::{t, tr};

const PAGE: &str = "https://github.com/NoName1312a/nestclick/releases/latest";

/// Set `NESTCLICK_UPDATE` while building to try an update with a server of your own.
const LATEST: &str = match option_env!("NESTCLICK_UPDATE") {
    Some(url) => url,
    None => "https://api.github.com/repos/NoName1312a/nestclick/releases/latest",
};
/// Files from anywhere else are refused.
const DOWNLOADS: &str = match option_env!("NESTCLICK_UPDATE") {
    Some(_) => "http://127.0.0.1:",
    None => "https://github.com/NoName1312a/nestclick/releases/download/",
};

const FILE: &str = "nestclick.exe";
/// GameNest Studio, the launcher, keeps what it installs in a folder with this name.
const LAUNCHER: &str = "cc.gamenest.studio";
const MAX_ANSWER: u64 = 4 << 20;
const MAX_FILE: u64 = 200 << 20;

#[derive(Debug, PartialEq)]
pub struct Release {
    pub version: String,
    url: String,
    size: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

/// Whether the launcher installed `exe`. It then also brings the updates; two updaters for one file
/// would get in each other's way.
pub fn from_launcher(exe: &Path) -> bool {
    exe.ancestors().skip(1).any(|folder| folder.file_name().is_some_and(|name| name == LAUNCHER))
}

/// The latest release if it is newer than `own`.
pub fn newer_than(own: &str) -> Result<Option<Release>, String> {
    read_answer(&get(LATEST, MAX_ANSWER, |_| ())?, own)
}

fn read_answer(answer: &[u8], own: &str) -> Result<Option<Release>, String> {
    let unclear = || {
        tr!(
            "Die Antwort von GitHub ist unvollständig. Versuch es später noch einmal.",
            "The answer from GitHub is incomplete. Try again later."
        )
    };
    let answer: Answer = serde_json::from_slice(answer).map_err(|_| unclear())?;
    let version = answer.tag_name.trim_start_matches('v').to_string();
    if numbers(&version).ok_or_else(unclear)? <= numbers(own).ok_or_else(unclear)? {
        return Ok(None);
    }
    let file = answer.assets.into_iter().find(|a| a.name == FILE).ok_or_else(unclear)?;
    let digest = file.digest.unwrap_or_default();
    let sha256 = digest.strip_prefix("sha256:").ok_or_else(unclear)?.to_lowercase();
    if !file.browser_download_url.starts_with(DOWNLOADS) || file.size > MAX_FILE {
        return Err(unclear());
    }
    Ok(Some(Release { version, url: file.browser_download_url, size: file.size, sha256 }))
}

/// "0.10.2" as numbers, so that it counts as newer than "0.9".
fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.');
    let mut numbers = [0; 3];
    for (i, number) in numbers.iter_mut().enumerate() {
        match parts.next() {
            Some(part) => *number = part.parse().ok()?,
            None if i > 0 => break,
            None => return None,
        }
    }
    parts.next().is_none().then_some(numbers)
}

/// Downloads the release and puts it in the place of `exe`. `progress` gets whole percents.
pub fn install(release: &Release, exe: &Path, mut progress: impl FnMut(u64)) -> Result<(), String> {
    let mut last = 0;
    let file = get(&release.url, release.size, |bytes| {
        let percent = bytes * 100 / release.size.max(1);
        if percent != last {
            last = percent;
            progress(percent);
        }
    })?;
    if file.len() as u64 != release.size || sha256(&file) != release.sha256 {
        return Err(tr!(
            "Die neue Version kam beschädigt an. Es wurde nichts geändert.",
            "The new version arrived damaged. Nothing was changed."
        ));
    }
    swap(exe, &file).map_err(|e| {
        tr!(
            "NestClick konnte seine Datei nicht ersetzen ({e}). Lade die neue Version von Hand herunter.",
            "NestClick could not replace its file ({e}). Download the new version by hand."
        )
    })
}

/// "nestclick.exe" becomes "nestclick.old.exe".
fn beside(exe: &Path, word: &str) -> PathBuf {
    exe.with_extension(format!("{word}.exe"))
}

/// Windows does not overwrite a running program, but it lets us rename it.
fn swap(exe: &Path, file: &[u8]) -> std::io::Result<()> {
    let (new, old) = (beside(exe, "new"), beside(exe, "old"));
    let done = std::fs::write(&new, file).and_then(|_| std::fs::rename(exe, &old)).and_then(|_| {
        std::fs::rename(&new, exe).inspect_err(|_| {
            let _ = std::fs::rename(&old, exe);
        })
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// Removes what the last update left behind. True if there was one.
pub fn clean_up(exe: &Path) -> bool {
    let old = beside(exe, "old");
    if !old.exists() {
        return false;
    }
    std::thread::spawn(move || {
        // The old version may still be closing.
        for _ in 0..40 {
            if std::fs::remove_file(&old).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
    true
}

/// Opens the download page in the browser.
pub fn open_page() {
    // As administrator this goes through the desktop, so the browser does not get the rights too.
    if admin::is_admin() {
        if let Some(windows) = std::env::var_os("SystemRoot") {
            let explorer = PathBuf::from(windows).join("explorer.exe");
            let _ = std::process::Command::new(explorer).arg(PAGE).spawn();
        }
        return;
    }
    let (open, page) = (wide("open"), wide(PAGE));
    unsafe {
        ShellExecuteW(null_mut(), open.as_ptr(), page.as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

fn sha256(bytes: &[u8]) -> String {
    let mut hash = [0u8; 32];
    let status = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            bytes.as_ptr(),
            bytes.len() as u32,
            hash.as_mut_ptr(),
            hash.len() as u32,
        )
    };
    if status != 0 {
        return String::new(); // Matches no checksum, so nothing gets installed.
    }
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

struct Handle(*mut c_void);

impl Handle {
    fn new(raw: *mut c_void) -> Result<Handle, String> {
        if raw.is_null() {
            Err(offline())
        } else {
            Ok(Handle(raw))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn offline() -> String {
    let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
    tr!(
        "GitHub ist nicht erreichbar (Fehler {code}). Bist du mit dem Internet verbunden?",
        "GitHub cannot be reached (error {code}). Are you connected to the internet?"
    )
}

/// Splits a URL into: encrypted, host, port, path.
fn split(url: &str) -> Option<(bool, &str, u16, String)> {
    let (secure, rest) = match url.strip_prefix("https://") {
        Some(rest) => (true, rest),
        None => (false, url.strip_prefix("http://")?),
    };
    let (host, path) = rest.split_once('/')?;
    let (host, port) = match host.split_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (host, if secure { 443 } else { 80 }),
    };
    Some((secure, host, port, format!("/{path}")))
}

/// Fetches a file through Windows, which knows the proxy and checks the certificate.
fn get(url: &str, limit: u64, mut progress: impl FnMut(u64)) -> Result<Vec<u8>, String> {
    let (secure, host, port, path) = split(url).ok_or_else(offline)?;
    let ok = |result: i32| if result == 0 { Err(offline()) } else { Ok(()) };
    let too_much =
        || t("Die Datei ist größer als angekündigt.", "The file is larger than announced.");
    unsafe {
        let session = Handle::new(WinHttpOpen(
            wide("NestClick").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        ok(WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000))?;
        let server = Handle::new(WinHttpConnect(session.0, wide(host).as_ptr(), port, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            server.0,
            wide("GET").as_ptr(),
            wide(&path).as_ptr(),
            null(),
            null(),
            null(),
            if secure { WINHTTP_FLAG_SECURE } else { 0 },
        ))?;
        ok(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        ok(WinHttpReceiveResponse(request.0, null_mut()))?;

        let (mut status, mut size) = (0u32, 4u32);
        ok(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut size,
            null_mut(),
        ))?;
        if status != 200 {
            return Err(tr!(
                "GitHub antwortet mit Fehler {status}. Versuch es später noch einmal.",
                "GitHub answers with error {status}. Try again later."
            ));
        }

        let mut file = Vec::new();
        let mut part = vec![0u8; 64 << 10];
        loop {
            let mut read = 0;
            let room = part.len() as u32;
            ok(WinHttpReadData(request.0, part.as_mut_ptr().cast(), room, &mut read))?;
            if read == 0 {
                return Ok(file);
            }
            file.extend_from_slice(&part[..read as usize]);
            if file.len() as u64 > limit {
                return Err(too_much().into());
            }
            progress(file.len() as u64);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str =
        "https://github.com/NoName1312a/nestclick/releases/download/v0.10.0/nestclick.exe";

    #[test]
    fn the_launcher_is_recognised_by_its_folder() {
        let by = |exe: &str| from_launcher(Path::new(exe));
        assert!(by(r"C:\Users\a\AppData\Local\cc.gamenest.studio\tools\nestclick\nestclick.exe"));
        assert!(!by(r"C:\Users\a\Downloads\nestclick.exe"));
        assert!(!by(r"C:\Users\a\cc.gamenest.studio.old\nestclick.exe"));
        assert!(!by(r"C:\Users\a\cc.gamenest.studio"));
    }

    fn answer(tag: &str, url: &str, digest: &str) -> Vec<u8> {
        format!(
            r#"{{"tag_name":"{tag}","body":"x","assets":[
                {{"name":"other.txt","size":1,"digest":null,"browser_download_url":"x"}},
                {{"name":"nestclick.exe","size":5,"digest":{digest},"browser_download_url":"{url}"}}
            ]}}"#
        )
        .into_bytes()
    }

    #[test]
    fn only_a_higher_version_is_an_update() {
        let read = |tag, own| read_answer(&answer(tag, URL, r#""sha256:AB""#), own).unwrap();
        let found = read("v0.10.0", "0.9.5").unwrap();
        assert_eq!((found.version.as_str(), found.sha256.as_str()), ("0.10.0", "ab"));
        assert_eq!(read("v0.10.0", "0.10.0"), None);
        assert_eq!(read("v0.9.9", "0.10.0"), None);
        assert!(read("v2.5", "2.0.0").is_some());
    }

    #[test]
    fn doubtful_answers_are_refused() {
        let read = |answer: &[u8]| read_answer(answer, "0.1.0");
        assert!(read(b"<html>").is_err());
        assert!(read(&answer("latest", URL, r#""sha256:ab""#)).is_err());
        assert!(read(&answer("v0.10.0", URL, "null")).is_err());
        assert!(read(&answer("v0.10.0", "https://example.com/nestclick.exe", r#""sha256:ab""#))
            .is_err());
    }

    #[test]
    fn the_file_is_swapped_and_the_old_one_removed() {
        let folder = std::env::temp_dir().join(format!("nestclick-swap-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("nestclick.exe");
        std::fs::write(&exe, "old").unwrap();
        assert!(!clean_up(&exe));
        swap(&exe, b"new").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert_eq!(std::fs::read(beside(&exe, "old")).unwrap(), b"old");
        assert!(clean_up(&exe));
        // It is removed in the background, which can take a moment on a busy PC.
        let start = std::time::Instant::now();
        while beside(&exe, "old").exists() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);

        // Without the running file nothing changes and nothing is left over.
        std::fs::remove_file(&exe).unwrap();
        assert!(swap(&exe, b"new").is_err());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        std::fs::remove_dir(&folder).unwrap();
    }

    #[test]
    #[ignore = "goes online and downloads the latest release"]
    fn the_latest_release_can_be_installed() {
        let folder = std::env::temp_dir().join(format!("nestclick-online-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("nestclick.exe");
        std::fs::write(&exe, "old").unwrap();
        let release = newer_than("0.1.0").unwrap().unwrap();
        let mut seen = 0;
        install(&release, &exe, |percent| seen = percent).unwrap();
        assert_eq!((seen, exe.metadata().unwrap().len()), (100, release.size));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn checksums_and_addresses() {
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(split("https://a.b/c/d?e"), Some((true, "a.b", 443, "/c/d?e".into())));
        assert_eq!(split("http://127.0.0.1:80/x"), Some((false, "127.0.0.1", 80, "/x".into())));
        assert_eq!(split("ftp://a/b"), None);
    }
}
