import { expect, it } from "vitest";
import { punch } from "./roll";

it("macht aus Drücken und Loslassen ein langes Loch", () => {
  const { holes, length } = punch([
    { wait: 10, type: "keyDown", key: "shift" },
    { wait: 20, type: "click", button: "left", x: 0, y: 0, hold: 30 },
    { wait: 5, type: "keyUp", key: "shift" },
    { wait: 100, type: "click", button: "right", x: 0, y: 0, hold: 10 },
  ]);
  expect(holes).toEqual([
    { lane: 3, from: 10, to: 65, step: 0 },
    { lane: 1, from: 30, to: 60, step: 1 },
    { lane: 2, from: 165, to: 175, step: 3 },
  ]);
  expect(length).toBe(175);
});

it("kommt mit einem Loslassen ohne Drücken zurecht", () => {
  expect(punch([{ wait: 0, type: "up", button: "left", x: 1, y: 1 }]).holes).toHaveLength(1);
});
