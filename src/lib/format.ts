import { lang, t } from "./lang.svelte";
import type { Button, Step } from "./types";

/** German and English, or one label for both. */
const KEY_LABELS: Record<string, string | [string, string]> = {
  ctrl: ["Strg", "Ctrl"],
  rctrl: ["Strg rechts", "Right Ctrl"],
  shift: ["Umschalt", "Shift"],
  rshift: ["Umschalt rechts", "Right Shift"],
  alt: "Alt",
  altgr: "AltGr",
  win: "Win",
  rwin: ["Win rechts", "Right Win"],
  enter: ["Eingabe", "Enter"],
  esc: "Esc",
  tab: "Tab",
  space: ["Leertaste", "Space"],
  backspace: ["Rücktaste", "Backspace"],
  delete: ["Entf", "Delete"],
  insert: ["Einfg", "Insert"],
  home: ["Pos1", "Home"],
  end: ["Ende", "End"],
  pageup: ["Bild auf", "Page Up"],
  pagedown: ["Bild ab", "Page Down"],
  up: ["Pfeil hoch", "Up"],
  down: ["Pfeil runter", "Down"],
  left: ["Pfeil links", "Left"],
  right: ["Pfeil rechts", "Right"],
  capslock: ["Feststelltaste", "Caps Lock"],
  numlock: ["Num", "Num Lock"],
  scrolllock: ["Rollen", "Scroll Lock"],
  print: ["Druck", "Print Screen"],
  pause: "Pause",
  menu: ["Menü", "Menu"],
  nummal: "Num ×",
  numplus: "Num +",
  numminus: "Num −",
  numkomma: ["Num ,", "Num ."],
  numgeteilt: "Num ÷",
  mouse3: ["Mausrad-Taste", "Wheel button"],
  mouse4: ["Maustaste 4", "Mouse button 4"],
  mouse5: ["Maustaste 5", "Mouse button 5"],
};

/** "ctrl+shift+f8" as separate labels: Strg, Umschalt, F8. */
export function keyLabels(name: string): string[] {
  const parts = name.endsWith("++")
    ? [...name.slice(0, -2).split("+"), "+"]
    : name === "+"
      ? ["+"]
      : name.split("+");
  return parts.map((part) => {
    const label = KEY_LABELS[part];
    if (label) return typeof label === "string" ? label : t(...label);
    if (/^num\d$/.test(part)) return `Num ${part.slice(3)}`;
    if (/^vk\d+$/.test(part)) return `${t("Taste", "Key")} ${part.slice(2)}`;
    return part.toUpperCase();
  });
}

export const keyLabel = (name: string) => keyLabels(name).join(" + ");

export const buttons = (): { value: Button; label: string }[] => [
  { value: "left", label: t("Links", "Left") },
  { value: "middle", label: t("Mitte", "Middle") },
  { value: "right", label: t("Rechts", "Right") },
];

const BUTTON_NAMES: Record<Button, [string, string]> = {
  left: ["Linke Maustaste", "Left button"],
  right: ["Rechte Maustaste", "Right button"],
  middle: ["Mittlere Maustaste", "Middle button"],
  x1: ["Maustaste 4", "Mouse button 4"],
  x2: ["Maustaste 5", "Mouse button 5"],
};

export const buttonName = (button: Button) => t(...BUTTON_NAMES[button]);

const plain = {
  de: new Intl.NumberFormat("de-DE", { maximumFractionDigits: 1 }),
  en: new Intl.NumberFormat("en-US", { maximumFractionDigits: 1 }),
};
export const number = (value: number) => plain[lang.current].format(value);

export function duration(ms: number): string {
  if (ms < 1000) return `${number(ms)} ms`;
  if (ms < 60_000) return `${number(ms / 1000)} s`;
  const seconds = Math.round(ms / 1000);
  const rest = seconds % 60;
  return `${Math.floor(seconds / 60)} min${rest > 0 ? ` ${rest} s` : ""}`;
}

/** What an interval means in practice, as a sentence. */
export function rate(minMs: number, maxMs: number | null, double = false): string {
  const noun = double ? t("Doppelklick", "double click") : t("Klick", "click");
  const mean = (minMs + (maxMs ?? minMs)) / 2;
  // Below 5 ms, Windows itself takes a noticeable part of the time.
  const about = mean < 5 ? t("bis zu ", "up to ") : maxMs !== null && maxMs > minMs ? t("etwa ", "about ") : "";
  if (mean <= 1000) {
    const perSecond = 1000 / mean;
    const shown = number(perSecond >= 100 ? Math.round(perSecond) : perSecond);
    return shown === "1"
      ? t(`Das ist ${about}1 ${noun} pro Sekunde.`, `That is ${about}1 ${noun} per second.`)
      : t(
          `Das sind ${about}${shown} ${noun}s pro Sekunde.`,
          `That is ${about}${shown} ${noun}s per second.`,
        );
  }
  const every = duration(mean);
  return about
    ? t(`Etwa alle ${every} ein ${noun}.`, `About one ${noun} every ${every}.`)
    : t(`Alle ${every} ein ${noun}.`, `One ${noun} every ${every}.`);
}

export function stepText(step: Step, imageName: (id: string) => string): string {
  switch (step.type) {
    case "path": {
      const last = step.points.at(-1);
      const move = t("Maus bewegen", "Move mouse");
      return last ? `${move} ${t("bis", "to")} ${last[1]}, ${last[2]}` : move;
    }
    case "move":
      return t(`Maus auf ${step.x}, ${step.y} setzen`, `Put mouse at ${step.x}, ${step.y}`);
    case "click":
    case "down":
    case "up": {
      const button = buttonName(step.button);
      const name = button[0]?.toLowerCase() + button.slice(1);
      const at = `${step.x}, ${step.y}`;
      if (step.type === "click") return t(`${button} klicken bei ${at}`, `Click ${name} at ${at}`);
      if (step.type === "down") return t(`${button} drücken bei ${at}`, `Press ${name} at ${at}`);
      return t(`${button} loslassen bei ${at}`, `Release ${name} at ${at}`);
    }
    case "scroll": {
      const [amount, way] =
        step.dy !== 0
          ? [step.dy, step.dy > 0 ? t("hoch", "up") : t("runter", "down")]
          : [step.dx, step.dx > 0 ? t("nach rechts", "right") : t("nach links", "left")];
      return `${t("Mausrad", "Wheel")} ${number(Math.abs(amount))} ${way}`;
    }
    case "key":
      return t(`Taste ${keyLabel(step.key)}`, `Tap ${keyLabel(step.key)}`);
    case "keyDown":
      return t(`Taste ${keyLabel(step.key)} drücken`, `Press ${keyLabel(step.key)}`);
    case "keyUp":
      return t(`Taste ${keyLabel(step.key)} loslassen`, `Release ${keyLabel(step.key)}`);
    case "text":
      return t(`Text „${step.text}“ schreiben`, `Type “${step.text}”`);
    case "waitImage": {
      const name = imageName(step.image);
      return t(`Auf Bild „${name}“ warten`, `Wait for image “${name}”`);
    }
    case "clickImage": {
      const name = imageName(step.image);
      return t(`Bild „${name}“ anklicken`, `Click image “${name}”`);
    }
  }
}

/** How long a step takes by itself, without the wait before it. */
export function stepLength(step: Step): number {
  if (step.type === "path") return step.points.reduce((sum, p) => sum + p[0], 0);
  if (step.type === "click" || step.type === "key") return step.hold;
  return 0;
}

export const macroLength = (steps: Step[]) =>
  steps.reduce((sum, step) => sum + step.wait + stepLength(step), 0);
