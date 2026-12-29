import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { lang, t, type Language } from "./lang.svelte";
import type { ClickTestData, Data, Entry, Kind, LogLine, Macro, Settings, Status, Step } from "./types";

export type Page = Kind | "image" | "clicktest" | "settings";
type Notice = { id: number; text: string; error: boolean };

const LISTS = {
  clicker: "clickers",
  macro: "macros",
  script: "scripts",
  afk: "afks",
  image: "images",
  trigger: "triggers",
} as const;

type Item<K extends Entry["kind"]> = Extract<Entry, { kind: K }>["item"];

/** Typing saves this long after the last key, not on every key. */
const SAVE_AFTER_MS = 300;
const NOTICE_FOR_MS = 7000;
const MAX_LOG_LINES = 300;

/**
 * A macro whose steps are only ever replaced as a whole. A long recording has a hundred thousand
 * points; watching each of them for changes would make every edit take seconds.
 */
class LiveMacro implements Macro {
  readonly id: string;
  name = $state("");
  hotkey = $state<string | null>(null);
  steps = $state.raw<Step[]>([]);
  speed = $state(1);
  repeat = $state(1);

  constructor(macro: Macro) {
    this.id = macro.id;
    this.name = macro.name;
    this.hotkey = macro.hotkey;
    this.steps = macro.steps;
    this.speed = macro.speed;
    this.repeat = macro.repeat;
  }

  /** Also used by `$state.snapshot`. */
  toJSON(): Macro {
    const { id, name, hotkey, steps, speed, repeat } = this;
    return { id, name, hotkey, steps, speed, repeat };
  }
}

class App {
  data = $state<Data>({
    clickers: [],
    macros: [],
    scripts: [],
    afks: [],
    images: [],
    triggers: [],
    clickTest: { seconds: 5, bests: {} },
    settings: {
      language: "system",
      theme: "dark",
      closeToTray: true,
      asAdmin: false,
      recordHotkey: null,
      pauseHotkey: null,
      panicHotkey: null,
      captureHotkey: null,
    },
  });
  status = $state<Status>({ jobs: [], recording: null, lanes: [0, 0, 0, 0, 0] });
  page = $state<Page>("clicker");
  selected = $state<Partial<Record<Entry["kind"], string>>>({});
  logs = $state<Record<string, LogLine[]>>({});
  notices = $state<Notice[]>([]);
  /** Whether NestClick runs as administrator right now. */
  admin = $state(false);
  /** Whether GameNest Studio installed NestClick. The updates then come from there. */
  fromLauncher = $state(false);
  /** The new entry that is waiting for its name. */
  unnamed: string | null = null;

  #pending = new Map<string, { entry: Entry; timer: number }>();
  #nextNotice = 0;
  #systemLanguage: Language = "de";

  async init() {
    await Promise.all([
      listen<Status>("status", (e) => (this.status = e.payload)),
      listen<{ text: string; error: boolean }>("notice", (e) =>
        this.notify(e.payload.text, e.payload.error),
      ),
      listen<{ id: string; lines: LogLine[] }>("log", (e) => {
        const { id, lines } = e.payload;
        this.logs[id] = [...(this.logs[id] ?? []), ...lines].slice(-MAX_LOG_LINES);
      }),
      listen<Entry>("added", (e) => {
        this.#show(e.payload);
      }),
    ]);
    const [data, status, systemLanguage, admin, fromLauncher] = await api.load();
    this.#systemLanguage = systemLanguage;
    this.data = { ...data, macros: data.macros.map((macro) => new LiveMacro(macro)) };
    this.status = status;
    this.admin = admin;
    this.fromLauncher = fromLauncher;
    this.#speak();
  }

  #speak() {
    const { language } = this.data.settings;
    lang.current = language === "system" ? this.#systemLanguage : language;
  }

  #show(entry: Entry) {
    const { kind, item } = entry;
    this.list(kind).push((kind === "macro" ? new LiveMacro(item) : item) as never);
    this.unnamed = item.id;
    this.open(kind, item.id);
  }

  list<K extends Entry["kind"]>(kind: K): Item<K>[] {
    return this.data[LISTS[kind]] as unknown as Item<K>[];
  }

  /** The entry shown on a page: the chosen one, else the first. */
  current<K extends Entry["kind"]>(kind: K): Item<K> | undefined {
    const list = this.list(kind);
    return list.find((item) => item.id === this.selected[kind]) ?? list[0];
  }

  open(kind: Entry["kind"], id: string) {
    this.page = kind;
    this.selected[kind] = id;
  }

  add(entry: Entry) {
    this.#show(entry);
    this.save(entry);
  }

  /** Call after every change to an entry. */
  save(entry: Entry) {
    const { id } = entry.item;
    clearTimeout(this.#pending.get(id)?.timer);
    const timer = window.setTimeout(() => void this.#write(id), SAVE_AFTER_MS);
    this.#pending.set(id, { entry, timer });
  }

  async #write(id: string) {
    const waiting = this.#pending.get(id);
    if (!waiting) return;
    clearTimeout(waiting.timer);
    this.#pending.delete(id);
    await this.attempt(() => api.save($state.snapshot(waiting.entry) as Entry));
  }

  flush = () => Promise.all([...this.#pending.keys()].map((id) => this.#write(id)));

  async remove(kind: Entry["kind"], id: string) {
    clearTimeout(this.#pending.get(id)?.timer);
    this.#pending.delete(id);
    const done = await this.attempt(async () => {
      await (kind === "image" ? api.removeImage(id) : api.remove(kind, id));
      return true;
    });
    if (!done) return;
    const list = this.list(kind);
    const at = list.findIndex((item) => item.id === id);
    if (at >= 0) list.splice(at, 1);
    const next = list[Math.min(at, list.length - 1)];
    if (next) this.selected[kind] = next.id;
    else delete this.selected[kind];
  }

  job(kind: Kind, id: string) {
    return this.status.jobs.find((job) => job.kind === kind && job.id === id);
  }

  async toggle(kind: Kind, id: string) {
    if (this.job(kind, id)) return this.attempt(() => api.stop(kind, id));
    await this.flush();
    this.logs[id] = [];
    await this.attempt(() => api.start(kind, id));
  }

  saveSettings(change: Partial<Settings>) {
    Object.assign(this.data.settings, change);
    this.#speak();
    return this.attempt(() => api.saveSettings($state.snapshot(this.data.settings)));
  }

  saveClickTest(change: Partial<ClickTestData>) {
    Object.assign(this.data.clickTest, change);
    return this.attempt(() => api.saveClickTest($state.snapshot(this.data.clickTest)));
  }

  /** Who else uses this hotkey. */
  hotkeyClash(hotkey: string, own: string): string | null {
    const { settings } = this.data;
    const users: [string, string | null, string][] = [
      ["record", settings.recordHotkey, t("Aufnahme", "Recording")],
      ["pause", settings.pauseHotkey, t("Pause", "Pause")],
      ["panic", settings.panicHotkey, t("Not-Stopp", "Emergency stop")],
      ["capture", settings.captureHotkey, t("Bild aufnehmen", "Capture image")],
      ...(["clicker", "macro", "script", "afk", "trigger"] as const).flatMap((kind) =>
        this.list(kind).map((item): [string, string | null, string] => [
          item.id,
          item.hotkey,
          t(`„${item.name}“`, `“${item.name}”`),
        ]),
      ),
    ];
    return users.find(([id, used]) => id !== own && used === hotkey)?.[2] ?? null;
  }

  notify(text: string, error = false) {
    const id = this.#nextNotice++;
    // The same message again only starts its time anew.
    this.notices = [...this.notices.filter((n) => n.text !== text), { id, text, error }].slice(-3);
    setTimeout(() => this.dismiss(id), NOTICE_FOR_MS);
  }

  dismiss(id: number) {
    this.notices = this.notices.filter((n) => n.id !== id);
  }

  /** Runs something that can fail and shows the reason if it does. */
  async attempt<T>(work: () => Promise<T>): Promise<T | undefined> {
    try {
      return await work();
    } catch (error) {
      this.notify(String(error), true);
      return undefined;
    }
  }
}

export const app = new App();

export const newId = () => crypto.randomUUID();

/** "Klicker 3": the first number that is still free. */
export function freeName(base: string, list: { name: string }[]): string {
  let n = 1;
  while (list.some((item) => item.name === `${base} ${n}`)) n++;
  return `${base} ${n}`;
}
