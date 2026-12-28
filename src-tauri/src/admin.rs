//! Runs NestClick as administrator if the user wants that. Windows asks at every start. That stays
//! so on purpose: a way around the question would hand administrator rights to any program that
//! starts or replaces our file.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, LocalFree, ERROR_CANCELLED};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::System::Com::{
    CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, OpenEventW, OpenProcess, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
    INFINITE, PROCESS_SYNCHRONIZE,
};
use windows_sys::Win32::UI::Shell::{
    IsUserAnAdmin, ShellExecuteExW, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, ASFW_ANY, SW_SHOWNORMAL,
};

use crate::lang::tr;

/// How long the new process waits for the old one to end.
const HANDOVER_MS: u32 = 10_000;

/// What the process without rights tells the one with rights. Environment variables do not get
/// across, and another account signing in has another %APPDATA%.
#[derive(Debug, Default, PartialEq)]
pub struct Handover {
    pub folder: Option<PathBuf>,
    after: Option<u32>,
}

impl Handover {
    pub fn read(args: impl Iterator<Item = OsString>) -> Handover {
        let mut handover = Handover::default();
        let mut args = args.skip(1);
        while let Some(arg) = args.next() {
            if arg == "--data" {
                handover.folder = args.next().map(PathBuf::from);
            } else if arg == "--after" {
                handover.after = args.next().and_then(|pid| pid.to_str()?.parse().ok());
            }
        }
        handover
    }

    /// NestClick started itself, so it must not do that again.
    pub fn happened(&self) -> bool {
        self.after.is_some()
    }

    /// Two NestClicks at once would both answer to the hotkeys.
    pub fn wait_for_the_old_one(&self) {
        let Some(pid) = self.after else { return };
        unsafe {
            let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if !process.is_null() {
                WaitForSingleObject(process, HANDOVER_MS);
                CloseHandle(process);
            }
        }
    }
}

/// Whether this process has the rights, not whether the account could get them.
pub fn is_admin() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

/// Asks Windows to start NestClick with administrator rights. Comes back once the user has
/// answered; after an `Ok` this process has to end.
pub fn start(folder: &Path) -> Result<(), u32> {
    let exe = std::env::current_exe().map_err(|e| e.raw_os_error().unwrap_or(0) as u32)?;
    // A backslash at the end would swallow the quote behind it.
    let folder = folder.components().collect::<PathBuf>();
    let mut args = OsString::from("--data \"");
    args.push(&folder);
    args.push(format!("\" --after {}", std::process::id()));
    let (verb, exe, args) = (wide("runas"), wide(exe), wide(args));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        lpVerb: verb.as_ptr(),
        lpFile: exe.as_ptr(),
        lpParameters: args.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    unsafe {
        // The shell asks for this. If it is already done, nothing happens.
        CoInitializeEx(null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32);
        if ShellExecuteExW(&mut info) != 0 {
            Ok(())
        } else {
            Err(GetLastError())
        }
    }
}

/// Why `start` did not work.
pub fn reason(error: u32) -> String {
    if error == ERROR_CANCELLED {
        tr!(
            "NestClick läuft ohne Administratorrechte, weil sie nicht erlaubt wurden.",
            "NestClick runs without administrator rights because they were not allowed."
        )
    } else {
        tr!(
            "NestClick läuft ohne Administratorrechte. Windows meldet Fehler {error}.",
            "NestClick runs without administrator rights. Windows reports error {error}."
        )
    }
}

fn show_event(app_id: &str) -> Vec<u16> {
    wide(format!("{app_id}-show"))
}

/// Shows the window of a NestClick that runs as administrator. False if there is none. The single
/// instance plugin cannot do this: Windows drops its message on the way to a program with more
/// rights.
pub fn show_running(app_id: &str) -> bool {
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, show_event(app_id).as_ptr());
        if event.is_null() {
            return false;
        }
        AllowSetForegroundWindow(ASFW_ANY);
        SetEvent(event);
        CloseHandle(event);
    }
    true
}

/// The other end of `show_running`: calls `show` every time.
pub fn listen(app_id: &str, show: impl Fn() + Send + 'static) {
    // Administrators may do everything, the signed-in user may only signal. The label at the end
    // lets programs with normal rights in.
    let rights = wide("D:(A;;GA;;;BA)(A;;GA;;;SY)(A;;0x2;;;IU)S:(ML;;NW;;;ME)");
    let name = show_event(app_id);
    let event = unsafe {
        let mut descriptor = null_mut();
        let read = ConvertStringSecurityDescriptorToSecurityDescriptorW(
            rights.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        );
        if read == 0 {
            return;
        }
        let attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let event = CreateEventW(&attributes, 0, 0, name.as_ptr());
        LocalFree(descriptor);
        event as usize
    };
    if event == 0 {
        return;
    }
    // Runs until the app ends, which also closes the event.
    std::thread::spawn(move || {
        while unsafe { WaitForSingleObject(event as _, INFINITE) } == 0 {
            show();
        }
    });
}

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    text.as_ref().encode_wide().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn the_handover_is_read() {
        let read = |args: &[&str]| Handover::read(args.iter().map(OsString::from));
        assert_eq!(read(&["nestclick.exe"]), Handover::default());
        assert_eq!(
            read(&["nestclick.exe", "--data", r"C:\Users\Jörg Test\kw", "--after", "42"]),
            Handover { folder: Some(r"C:\Users\Jörg Test\kw".into()), after: Some(42) }
        );
        // Nonsense must not keep the app from starting.
        assert_eq!(read(&["nestclick.exe", "--after", "x", "--data"]), Handover::default());
    }

    #[test]
    fn waiting_ends_with_the_old_process() {
        let mut child = std::process::Command::new("ping.exe")
            .args(["-n", "2", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        Handover { folder: None, after: Some(child.id()) }.wait_for_the_old_one();
        assert!(child.try_wait().unwrap().is_some());
        // One that is long gone.
        Handover { folder: None, after: Some(child.id()) }.wait_for_the_old_one();
    }

    #[test]
    fn a_second_start_reaches_the_first() {
        let id = format!("nestclick-test-{}", std::process::id());
        assert!(!show_running(&id));
        let (send, shown) = mpsc::channel();
        listen(&id, move || send.send(()).unwrap());
        for _ in 0..2 {
            assert!(show_running(&id));
            shown.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        assert!(shown.recv_timeout(Duration::from_millis(100)).is_err());
    }
}
