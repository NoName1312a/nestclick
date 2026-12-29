// The shapes from src-tauri/src/model.rs and core.rs.

export type Button = "left" | "right" | "middle" | "x1" | "x2";
export type Kind = "clicker" | "macro" | "script" | "afk" | "trigger";
export type Point = { x: number; y: number };
export type Rect = Point & { w: number; h: number };

export type Clicker = {
  id: string;
  name: string;
  hotkey: string | null;
  intervalMs: number;
  intervalMaxMs: number | null;
  button: Button;
  double: boolean;
  point: Point | null;
  spread: number;
  limit: number;
};

export type Action =
  | { type: "path"; points: [number, number, number][] }
  | { type: "move"; x: number; y: number }
  | { type: "click"; button: Button; x: number; y: number; hold: number }
  | { type: "down"; button: Button; x: number; y: number }
  | { type: "up"; button: Button; x: number; y: number }
  | { type: "scroll"; dx: number; dy: number; x: number; y: number }
  | { type: "key"; key: string; hold: number }
  | { type: "keyDown"; key: string }
  | { type: "keyUp"; key: string }
  | { type: "text"; text: string }
  | { type: "waitImage"; image: string; timeout: number }
  | { type: "clickImage"; image: string; button: Button; timeout: number };

export type Step = Action & { wait: number };

export type Macro = {
  id: string;
  name: string;
  hotkey: string | null;
  steps: Step[];
  speed: number;
  repeat: number;
};

export type Script = { id: string; name: string; hotkey: string | null; text: string };

export type Afk = {
  id: string;
  name: string;
  hotkey: string | null;
  key: string;
  intervalMs: number;
};

export type Picture = {
  id: string;
  name: string;
  width: number;
  height: number;
  tolerance: number;
  minMatch: number;
  region: Rect | null;
  click: Point | null;
};

export type Watch =
  | { type: "image"; image: string }
  | { type: "pixel"; x: number; y: number; color: string; tolerance: number };

export type Reaction = { type: "click"; button: Button } | { type: "run"; kind: Kind; id: string };

export type Trigger = {
  id: string;
  name: string;
  hotkey: string | null;
  watch: Watch;
  reaction: Reaction;
  cooldownMs: number;
  everyMs: number;
};

export type Settings = {
  language: "system" | "de" | "en";
  theme: "system" | "light" | "dark";
  closeToTray: boolean;
  asAdmin: boolean;
  recordHotkey: string | null;
  pauseHotkey: string | null;
  panicHotkey: string | null;
  captureHotkey: string | null;
};

/** The test of the user's own click speed. */
export type ClickTestData = {
  seconds: number;
  /** The most clicks so far, for each length in seconds. */
  bests: Record<number, number>;
};

export type Data = {
  clickers: Clicker[];
  macros: Macro[];
  scripts: Script[];
  afks: Afk[];
  images: Picture[];
  triggers: Trigger[];
  clickTest: ClickTestData;
  settings: Settings;
};

export type Entry =
  | { kind: "clicker"; item: Clicker }
  | { kind: "macro"; item: Macro }
  | { kind: "script"; item: Script }
  | { kind: "afk"; item: Afk }
  | { kind: "image"; item: Picture }
  | { kind: "trigger"; item: Trigger };

export type JobInfo = {
  kind: Kind;
  id: string;
  name: string;
  count: number;
  paused: boolean;
  seconds: number;
};

export type Status = {
  jobs: JobInfo[];
  recording: number | null;
  /** Totals: left button, other buttons, keys, wheel, pictures found. */
  lanes: [number, number, number, number, number];
};

export type LogLine = { line: number; text: string };
export type Problem = { line: number; message: string };
export type TestResult = { found: boolean; score: number | null; rect: Rect | null; ms: number };
