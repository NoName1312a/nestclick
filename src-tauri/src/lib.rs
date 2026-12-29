mod admin;
mod afk;
mod clicker;
mod core;
mod hooks;
mod input;
mod keys;
mod lang;
mod model;
mod overlay;
mod playback;
mod recorder;
mod run;
mod screen;
mod script;
mod store;
mod trigger;
mod update;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use base64::prelude::{Engine, BASE64_STANDARD};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, Theme, WindowEvent, Wry};

use crate::admin::Handover;
use crate::core::{Core, Status, TestResult};
use crate::lang::{t, tr, Language};
use crate::model::{ClickTest, Data, Entry, Kind, Point, Rect, Rgb, Settings};
use crate::overlay::Mode;
use crate::script::Problem;
use crate::store::Store;

type Shared<'a> = State<'a, Arc<Core>>;

/// How long the window waits for a new hotkey.
const ASK_FOR: Duration = Duration::from_secs(10);

const TRAY: &str = "main";

/// The error code if NestClick should run as administrator but could not.
struct NotAdmin(u32);

/// Why the profiles from the time as Klickwerk are not here.
struct NotTakenOver(std::io::Error);

#[tauri::command]
fn load(core: Shared) -> (Data, Status, Language, bool, bool) {
    let system = if lang::system_is_german() { Language::De } else { Language::En };
    let from_launcher = std::env::current_exe().is_ok_and(|exe| update::from_launcher(&exe));
    (core.data(), core.status(), system, admin::is_admin(), from_launcher)
}

#[tauri::command]
fn save(core: Shared, entry: Entry) -> Result<(), String> {
    core.save(entry)
}

#[tauri::command]
fn save_settings(app: AppHandle, core: Shared, settings: Settings) -> Result<(), String> {
    let before = lang::german();
    core.save_settings(settings)?;
    if lang::german() != before {
        if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY), tray_menu(&app)) {
            let _ = tray.set_menu(Some(menu));
        }
    }
    paint_title_bar(&app);
    Ok(())
}

#[tauri::command]
fn save_click_test(core: Shared, click_test: ClickTest) -> Result<(), String> {
    core.save_click_test(click_test)
}

#[tauri::command]
fn remove(core: Shared, kind: Kind, id: String) -> Result<(), String> {
    core.remove(kind, &id)
}

#[tauri::command]
fn remove_image(core: Shared, id: String) -> Result<(), String> {
    core.remove_image(&id)
}

#[tauri::command]
fn start(core: Shared, kind: Kind, id: String, draft: Option<Entry>) -> Result<(), String> {
    core.start(kind, &id, draft)
}

#[tauri::command]
fn stop(core: Shared, kind: Kind, id: String) {
    core.stop(kind, &id);
}

#[tauri::command]
fn stop_all(core: Shared) {
    core.stop_all();
}

#[tauri::command]
fn toggle_pause(core: Shared) {
    core.toggle_pause();
}

#[tauri::command(async)]
fn toggle_recording(core: Shared) -> Result<(), String> {
    core.toggle_recording()
}

#[tauri::command(async)]
fn ask_hotkey() -> Option<String> {
    hooks::ask(ASK_FOR).map(|hotkey| hotkey.name())
}

#[tauri::command]
fn stop_asking() {
    hooks::stop_asking();
}

#[tauri::command(async)]
fn pick_point(core: Shared) -> Result<Option<(Point, Rgb)>, String> {
    let pick = core.pick(Mode::Point)?;
    Ok(pick.map(|p| (Point { x: p.rect.x, y: p.rect.y }, p.color())))
}

#[tauri::command(async)]
fn pick_area(core: Shared) -> Result<Option<Rect>, String> {
    Ok(core.pick(Mode::Area)?.map(|pick| pick.rect))
}

#[tauri::command(async)]
fn capture_image(core: Shared) -> Result<(), String> {
    core.capture_image()
}

#[tauri::command(async)]
fn import_image(core: Shared, name: String, png: String) -> Result<(), String> {
    let bytes = BASE64_STANDARD
        .decode(png)
        .map_err(|_| tr!("Die Datei kam beschädigt an.", "The file arrived damaged."))?;
    core.import_image(&name, &bytes)
}

#[tauri::command(async)]
fn image_url(core: Shared, id: String) -> Result<String, String> {
    let file = core.image_file(&id)?;
    Ok(format!("data:image/png;base64,{}", BASE64_STANDARD.encode(file)))
}

#[tauri::command(async)]
fn test_image(core: Shared, id: String) -> Result<TestResult, String> {
    core.test_image(&id)
}

#[tauri::command(async)]
fn check_script(core: Shared, text: String) -> Vec<Problem> {
    core.check_script(&text)
}

/// The version of a newer release, if there is one.
#[tauri::command(async)]
fn find_update(app: AppHandle) -> Result<Option<String>, String> {
    let own = app.package_info().version.to_string();
    Ok(update::newer_than(&own)?.map(|release| release.version))
}

/// Installs the version the user agreed to and starts it.
#[tauri::command(async)]
fn install_update(app: AppHandle, core: Shared, version: String) -> Result<(), String> {
    let own = app.package_info().version.to_string();
    let release = update::newer_than(&own)?.filter(|r| r.version == version).ok_or_else(|| {
        tr!(
            "Version {version} gibt es nicht mehr. Such noch einmal nach Updates.",
            "Version {version} is no longer available. Check for updates again."
        )
    })?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    update::install(&release, &exe, |percent| {
        let _ = app.emit("update", percent);
    })?;
    core.stop_all_and_wait();
    app.restart()
}

#[tauri::command]
fn open_download_page() {
    update::open_page();
}

/// Starts again with administrator rights, once the user has allowed that to Windows.
#[tauri::command(async)]
fn restart_as_admin(app: AppHandle) -> Result<(), String> {
    let folder = folder(&app).map_err(|e| e.to_string())?;
    admin::start(&folder).map_err(admin::reason)?;
    quit(&app);
    Ok(())
}

/// Where the profiles are.
fn folder(app: &AppHandle) -> tauri::Result<PathBuf> {
    // Another folder for tests, so they never touch the real profiles.
    let other = std::env::var_os("NESTCLICK_DATA").map(PathBuf::from);
    match Handover::read(std::env::args_os()).folder.or(other) {
        Some(folder) => Ok(folder),
        None => app.path().app_data_dir(),
    }
}

/// Where the app kept everything while it was called Klickwerk.
fn old_folder(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().data_dir()?.join("de.klickwerk"))
}

/// Brings the profiles of Klickwerk along, unless the app is to use another folder.
fn take_over_profiles(app: &AppHandle) {
    let (Ok(folder), Ok(own), Ok(old)) = (folder(app), app.path().app_data_dir(), old_folder(app))
    else {
        return;
    };
    if folder == own {
        if let Err(error) = store::take_over(&old, &own) {
            app.manage(NotTakenOver(error));
        }
    }
}

/// Decides before there is a window whether this process goes on. If not, another one does.
fn goes_on(app: &AppHandle) -> bool {
    if admin::is_admin() {
        return true;
    }
    let Ok(folder) = folder(app) else { return true };
    if !Store::wants_admin(&folder) || Handover::read(std::env::args_os()).happened() {
        return true;
    }
    match admin::start(&folder) {
        Ok(()) => false,
        Err(error) => {
            app.manage(NotAdmin(error));
            true
        }
    }
}

/// Windows draws the title bar; it should match the colors of the app.
fn paint_title_bar(app: &AppHandle) {
    let theme = match app.state::<Arc<Core>>().data().settings.theme.as_str() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(theme);
    }
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn quit(app: &AppHandle) {
    app.state::<Arc<Core>>().stop_all_and_wait();
    app.exit(0);
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id, text| MenuItem::with_id(app, id, text, true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("open", t("Öffnen", "Open"))?,
            &item("stop", t("Alles stoppen", "Stop everything"))?,
            &item("quit", t("Beenden", "Quit"))?,
        ],
    )
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("NestClick")
        .menu(&tray_menu(app.handle())?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_window(app),
            "stop" => app.state::<Arc<Core>>().stop_all(),
            _ => quit(app),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn run() {
    Handover::read(std::env::args_os()).wait_for_the_old_one();
    let context = tauri::generate_context!();
    let id = &context.config().identifier;
    if !admin::is_admin() {
        if admin::show_running(id) {
            return;
        }
    } else if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        // The same folder with and without the rights at the same time makes WebView2 fail.
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", PathBuf::from(local).join(id).join("admin"));
    }
    let app = tauri::Builder::default()
        // Otherwise the window reads raw keyboard input while it is in front, and Windows then
        // skips our keyboard hook: no hotkeys, not even the emergency stop.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        // Must come first: a second start only shows the window of the first.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_window(app)))
        .setup(|app| {
            let (core, notice) = Core::open(&folder(app.handle())?)?;
            let window = app.get_webview_window("main").expect("tauri.conf.json defines it");
            core.connect(app.handle().clone(), window.hwnd()?.0 as usize);
            app.manage(core.clone());
            build_tray(app)?;
            paint_title_bar(app.handle());
            if admin::is_admin() {
                let handle = app.handle().clone();
                admin::listen(&app.config().identifier, move || show_window(&handle));
            }
            let refused = app.try_state::<NotAdmin>().map(|error| admin::reason(error.0));
            let left_behind = app.try_state::<NotTakenOver>().map(|error| {
                let (error, old) = (&error.0, old_folder(app.handle()).unwrap_or_default());
                tr!(
                    "Die Profile aus Klickwerk ließen sich nicht übernehmen ({error}). Sie liegen \
                     weiter in {}.",
                    "The profiles from Klickwerk could not be brought along ({error}). They are \
                     still in {}.",
                    old.display()
                )
            });
            let updated = std::env::current_exe().is_ok_and(|exe| update::clean_up(&exe));
            let version = &app.package_info().version;
            let news = updated.then(|| {
                tr!(
                    "NestClick ist jetzt auf Version {version}.",
                    "NestClick is now on version {version}."
                )
            });
            let notices = [(notice, true), (left_behind, true), (refused, false), (news, false)];
            if notices.iter().any(|(text, _)| text.is_some()) {
                // The window needs a moment before it listens.
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(2));
                    for (text, error) in notices {
                        if let Some(text) = text {
                            core.notice(text, error);
                        }
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle();
                if app.state::<Arc<Core>>().data().settings.close_to_tray {
                    let _ = window.hide();
                } else {
                    quit(app);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            load,
            save,
            save_settings,
            save_click_test,
            remove,
            remove_image,
            start,
            stop,
            stop_all,
            toggle_pause,
            toggle_recording,
            ask_hotkey,
            stop_asking,
            pick_point,
            pick_area,
            capture_image,
            import_image,
            image_url,
            test_image,
            check_script,
            find_update,
            install_update,
            open_download_page,
            restart_as_admin
        ])
        .build(context)
        .expect("NestClick could not start");
    take_over_profiles(app.handle());
    if goes_on(app.handle()) {
        app.run(|_, _| {});
    }
}
