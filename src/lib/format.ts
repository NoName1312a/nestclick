import type { Button, Step } from "./types";

const KEY_LABELS: Record<string, string> = {
  ctrl: "Strg",
  rctrl: "Strg rechts",
  shift: "Umschalt",
  rshift: "Umschalt rechts",
  alt: "Alt",
  altgr: "AltGr",
  win: "Win",
  rwin: "Win rechts",
  enter: "Eingabe",
  esc: "Esc",
  tab: "Tab",
  space: "Leertaste",
  backspace: "Rücktaste",
  delete: "Entf",
  insert: "Einfg",
  home: "Pos1",
  end: "Ende",
  pageup: "Bild auf",
  pagedown: "Bild ab",
  up: "Pfeil hoch",
  down: "Pfeil runter",
  left: "Pfeil links",
  right: "Pfeil rechts",
  capslock: "Feststelltaste",
  numlock: "Num",
  scrolllock: "Rollen",
  print: "Druck",
  pause: "Pause",
  menu: "Menü",
  nummal: "Num ×",
  numplus: "Num +",
  numminus: "Num −",
  numkomma: "Num ,",
  numgeteilt: "Num ÷",
  mouse3: "Mausrad-Taste",
  mouse4: "Maustaste 4",
  mouse5: "Maustaste 5",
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
    if (label) return label;
    if (/^num\d$/.test(part)) return `Num ${part.slice(3)}`;
    if (/^vk\d+$/.test(part)) return `Taste ${part.slice(2)}`;
    return part.toUpperCase();
  });
}

export const keyLabel = (name: string) => keyLabels(name).join(" + ");

export const BUTTONS: { value: Button; label: string }[] = [
  { value: "left", label: "Links" },
  { value: "middle", label: "Mitte" },
  { value: "right", label: "Rechts" },
];

const BUTTON_NAMES: Record<Button, string> = {
  left: "Linke Maustaste",
  right: "Rechte Maustaste",
  middle: "Mittlere Maustaste",
  x1: "Maustaste 4",
  x2: "Maustaste 5",
};

export const buttonName = (button: Button) => BUTTON_NAMES[button];

const plain = new Intl.NumberFormat("de-DE", { maximumFractionDigits: 1 });
export const number = (value: number) => plain.format(value);

export function duration(ms: number): string {
  if (ms < 1000) return `${number(ms)} ms`;
  if (ms < 60_000) return `${number(ms / 1000)} s`;
  const seconds = Math.round(ms / 1000);
  const rest = seconds % 60;
  return `${Math.floor(seconds / 60)} min${rest > 0 ? ` ${rest} s` : ""}`;
}

/** What an interval means in practice, as a sentence. */
export function rate(minMs: number, maxMs: number | null, double = false): string {
  const noun = double ? "Doppelklick" : "Klick";
  const mean = (minMs + (maxMs ?? minMs)) / 2;
  // Below 5 ms, Windows itself takes a noticeable part of the time.
  const about = mean < 5 ? "bis zu " : maxMs !== null && maxMs > minMs ? "etwa " : "";
  if (mean <= 1000) {
    const perSecond = 1000 / mean;
    const shown = number(perSecond >= 100 ? Math.round(perSecond) : perSecond);
    return shown === "1"
      ? `Das ist ${about}1 ${noun} pro Sekunde.`
      : `Das sind ${about}${shown} ${noun}s pro Sekunde.`;
  }
  return about ? `Etwa alle ${duration(mean)} ein ${noun}.` : `Alle ${duration(mean)} ein ${noun}.`;
}

export function stepText(step: Step, imageName: (id: string) => string): string {
  switch (step.type) {
    case "path": {
      const last = step.points.at(-1);
      return last ? `Maus bewegen bis ${last[1]}, ${last[2]}` : "Maus bewegen";
    }
    case "move":
      return `Maus auf ${step.x}, ${step.y} setzen`;
    case "click":
      return `${buttonName(step.button)} klicken bei ${step.x}, ${step.y}`;
    case "down":
      return `${buttonName(step.button)} drücken bei ${step.x}, ${step.y}`;
    case "up":
      return `${buttonName(step.button)} loslassen bei ${step.x}, ${step.y}`;
    case "scroll": {
      const [amount, way] =
        step.dy !== 0
          ? [step.dy, step.dy > 0 ? "hoch" : "runter"]
          : [step.dx, step.dx > 0 ? "nach rechts" : "nach links"];
      return `Mausrad ${number(Math.abs(amount))} ${way}`;
    }
    case "key":
      return `Taste ${keyLabel(step.key)}`;
    case "keyDown":
      return `Taste ${keyLabel(step.key)} drücken`;
    case "keyUp":
      return `Taste ${keyLabel(step.key)} loslassen`;
    case "text":
      return `Text „${step.text}“ schreiben`;
    case "waitImage":
      return `Auf Bild „${imageName(step.image)}“ warten`;
    case "clickImage":
      return `Bild „${imageName(step.image)}“ anklicken`;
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
