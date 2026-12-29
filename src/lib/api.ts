import { invoke } from "@tauri-apps/api/core";
import type { Language } from "./lang.svelte";
import type {
  ClickTestData,
  Data,
  Entry,
  Kind,
  Point,
  Problem,
  Rect,
  Settings,
  Status,
  TestResult,
} from "./types";

export const api = {
  load: () => invoke<[Data, Status, Language, boolean, boolean]>("load"),
  save: (entry: Entry) => invoke<void>("save", { entry }),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  saveClickTest: (clickTest: ClickTestData) => invoke<void>("save_click_test", { clickTest }),
  remove: (kind: Kind, id: string) => invoke<void>("remove", { kind, id }),
  removeImage: (id: string) => invoke<void>("remove_image", { id }),
  start: (kind: Kind, id: string) => invoke<void>("start", { kind, id }),
  stop: (kind: Kind, id: string) => invoke<void>("stop", { kind, id }),
  stopAll: () => invoke<void>("stop_all"),
  togglePause: () => invoke<void>("toggle_pause"),
  toggleRecording: () => invoke<void>("toggle_recording"),
  askHotkey: () => invoke<string | null>("ask_hotkey"),
  stopAsking: () => invoke<void>("stop_asking"),
  pickPoint: () => invoke<[Point, string] | null>("pick_point"),
  pickArea: () => invoke<Rect | null>("pick_area"),
  captureImage: () => invoke<void>("capture_image"),
  importImage: (name: string, png: string) => invoke<void>("import_image", { name, png }),
  imageUrl: (id: string) => invoke<string>("image_url", { id }),
  testImage: (id: string) => invoke<TestResult>("test_image", { id }),
  checkScript: (text: string) => invoke<Problem[]>("check_script", { text }),
  /** The newer version, or null if there is none. */
  findUpdate: () => invoke<string | null>("find_update"),
  installUpdate: (version: string) => invoke<void>("install_update", { version }),
  openDownloadPage: () => invoke<void>("open_download_page"),
  restartAsAdmin: () => invoke<void>("restart_as_admin"),
};
