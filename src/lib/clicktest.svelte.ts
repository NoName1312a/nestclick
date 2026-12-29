// Measures how fast somebody clicks. All times are in milliseconds.

export const DURATIONS = [1, 5, 10, 30, 60];

/** After the end most people are still clicking. A new test needs a pause this long first. */
export const REST_MS = 500;

const MOST_ROWS = 10;

/** The sheet has one row per second, long tests share ten rows. */
export const rows = (seconds: number) => Math.min(seconds, MOST_ROWS);

/** Where a moment lies on the sheet: its row, and how far across it from 0 to 1. */
export function place(at: number, seconds: number): { row: number; across: number } {
  const all = (at / 1000 / seconds) * rows(seconds);
  const row = Math.min(Math.floor(all), rows(seconds) - 1);
  return { row, across: all - row };
}

export class ClickTest {
  phase = $state<"ready" | "running" | "done">("ready");
  seconds = $state(5);
  clicks = $state(0);
  /** When each click came, counted from the first. */
  times: number[] = [];
  /** When the first click came. */
  start = 0;
  #button = 0;
  #lastPress = -Infinity;

  constructor(seconds: number) {
    this.seconds = seconds;
  }

  get perSecond() {
    return this.clicks / this.seconds;
  }

  /** The first click starts the time. From then on, only the same button counts. */
  press(at: number, button: number) {
    const rested = at - this.#lastPress >= REST_MS;
    this.#lastPress = at;
    if (this.phase === "ready" || (this.phase === "done" && rested)) {
      this.phase = "running";
      this.start = at;
      this.times = [];
      this.#button = button;
    }
    if (this.phase !== "running" || button !== this.#button || this.isOver(at)) return;
    this.times.push(at - this.start);
    this.clicks = this.times.length;
  }

  isOver(now: number) {
    return now - this.start >= this.seconds * 1000;
  }

  finish() {
    this.phase = "done";
  }

  reset(seconds = this.seconds) {
    this.phase = "ready";
    this.seconds = seconds;
    this.clicks = 0;
    this.times = [];
    this.#lastPress = -Infinity;
  }
}
