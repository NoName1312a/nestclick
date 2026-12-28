// Turns a macro into the holes of its paper roll.
import { stepLength } from "./format";
import { t } from "./lang.svelte";
import type { Step } from "./types";

export const rollLanes = () => [
  t("Bewegung", "Movement"),
  t("Linke Taste", "Left button"),
  t("Andere Tasten", "Other buttons"),
  t("Tastatur", "Keyboard"),
  t("Mausrad", "Wheel"),
  t("Bild", "Image"),
];

export type Hole = { lane: number; from: number; to: number; step: number };

function lane(step: Step): number {
  switch (step.type) {
    case "path":
    case "move":
      return 0;
    case "click":
    case "down":
    case "up":
      return step.button === "left" ? 1 : 2;
    case "scroll":
      return 4;
    case "waitImage":
    case "clickImage":
      return 5;
    default:
      return 3;
  }
}

/** What is held between a "down" and its "up". */
function heldThing(step: Step): string | null {
  if (step.type === "down" || step.type === "up") return `button ${step.button}`;
  if (step.type === "keyDown" || step.type === "keyUp") return `key ${step.key}`;
  return null;
}

/** Times in milliseconds from the start. A long press is one hole from "down" to "up". */
export function punch(steps: Step[]): { holes: Hole[]; length: number } {
  const holes: Hole[] = [];
  const held = new Map<string, Hole>();
  let now = 0;
  steps.forEach((step, index) => {
    now += step.wait;
    const thing = heldThing(step);
    const open = thing ? held.get(thing) : undefined;
    if (thing && open && (step.type === "up" || step.type === "keyUp")) {
      open.to = now;
      held.delete(thing);
      return;
    }
    const hole = { lane: lane(step), from: now, to: now + stepLength(step), step: index };
    if (thing && (step.type === "down" || step.type === "keyDown")) held.set(thing, hole);
    holes.push(hole);
    now += stepLength(step);
  });
  return { holes, length: now };
}
