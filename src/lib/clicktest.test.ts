import { describe, expect, it } from "vitest";
import { ClickTest, place, REST_MS, rows } from "./clicktest.svelte";

/** Clicks at these times. */
function clicked(test: ClickTest, times: number[], button = 0) {
  for (const at of times) test.press(at, button);
}

describe("Klick-Test", () => {
  it("beginnt mit dem ersten Klick und zählt ihn mit", () => {
    const test = new ClickTest(5);
    expect(test.phase).toBe("ready");
    clicked(test, [1000, 1100, 1250]);
    expect(test.phase).toBe("running");
    expect(test.clicks).toBe(3);
    expect(test.times).toEqual([0, 100, 250]);
  });

  it("zählt bis zum Ende der Zeit und nicht darüber hinaus", () => {
    const test = new ClickTest(1);
    clicked(test, [1000, 1999.9, 2000, 2050]);
    expect(test.clicks).toBe(2);
    expect(test.isOver(1999)).toBe(false);
    expect(test.isOver(2000)).toBe(true);
    test.finish();
    expect(test.phase).toBe("done");
    expect(test.perSecond).toBe(2);
  });

  it("zählt nur die Taste, mit der es losging", () => {
    const test = new ClickTest(5);
    clicked(test, [0], 2);
    clicked(test, [50, 90], 0);
    clicked(test, [100], 2);
    expect(test.clicks).toBe(2);
  });

  it("nimmt das Weiterklicken nach dem Ende nicht als neuen Versuch", () => {
    const test = new ClickTest(1);
    clicked(test, [0, 900]);
    test.finish();
    // Still going at full speed, longer than the pause itself.
    for (let at = 1000; at < 1000 + 2 * REST_MS; at += 100) test.press(at, 0);
    expect(test.phase).toBe("done");
    expect(test.clicks).toBe(2);
    test.press(1000 + 3 * REST_MS, 0);
    expect(test.phase).toBe("running");
    expect(test.times).toEqual([0]);
  });

  it("fängt mit einer anderen Dauer von vorn an", () => {
    const test = new ClickTest(5);
    clicked(test, [0, 100]);
    test.reset(10);
    expect([test.phase, test.clicks, test.seconds]).toEqual(["ready", 0, 10]);
    test.press(150, 0);
    expect(test.phase).toBe("running");
  });
});

describe("Blatt", () => {
  it("hat eine Zeile je Sekunde, bei langen Tests zehn Zeilen", () => {
    expect([1, 5, 10, 30, 60].map(rows)).toEqual([1, 5, 10, 10, 10]);
  });

  it("legt jeden Klick in seine Zeile", () => {
    expect(place(0, 5)).toEqual({ row: 0, across: 0 });
    expect(place(2500, 5)).toEqual({ row: 2, across: 0.5 });
    expect(place(45_000, 60)).toEqual({ row: 7, across: 0.5 });
    // The end of the time still lies on the sheet.
    expect(place(5000, 5)).toEqual({ row: 4, across: 1 });
  });
});
