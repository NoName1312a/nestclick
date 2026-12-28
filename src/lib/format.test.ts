import { afterEach, describe, expect, it } from "vitest";
import { duration, keyLabel, keyLabels, macroLength, rate, stepText } from "./format";
import { lang } from "./lang.svelte";

afterEach(() => {
  lang.current = "de";
});

describe("Tasten", () => {
  it("heißen wie auf einer deutschen Tastatur", () => {
    expect(keyLabel("ctrl+shift+f8")).toBe("Strg + Umschalt + F8");
    expect(keyLabel("ö")).toBe("Ö");
    expect(keyLabel("num5")).toBe("Num 5");
    expect(keyLabel("mouse4")).toBe("Maustaste 4");
    expect(keyLabels("ctrl++")).toEqual(["Strg", "+"]);
    expect(keyLabels("+")).toEqual(["+"]);
  });
});

describe("Tempo", () => {
  it("nennt Klicks pro Sekunde, bei langen Abständen den Abstand", () => {
    expect(rate(100, null)).toBe("Das sind 10 Klicks pro Sekunde.");
    expect(rate(1, null)).toBe("Das sind bis zu 1.000 Klicks pro Sekunde.");
    expect(rate(1000, null)).toBe("Das ist 1 Klick pro Sekunde.");
    expect(rate(50, 150, true)).toBe("Das sind etwa 10 Doppelklicks pro Sekunde.");
    expect(rate(90_000, null)).toBe("Alle 1 min 30 s ein Klick.");
  });

  it("kürzt Zeiten passend", () => {
    expect(duration(12.34)).toBe("12,3 ms");
    expect(duration(1500)).toBe("1,5 s");
    expect(duration(3_600_000)).toBe("60 min");
  });
});

describe("Makroschritte", () => {
  it("lesen sich als Satz", () => {
    const name = () => "OK";
    expect(stepText({ wait: 0, type: "scroll", dx: 0, dy: -3, x: 0, y: 0 }, name)).toBe(
      "Mausrad 3 runter",
    );
    expect(stepText({ wait: 0, type: "clickImage", image: "a", button: "left", timeout: 0 }, name)).toBe(
      "Bild „OK“ anklicken",
    );
  });

  it("zählen Wartezeit, Weg und Haltezeit zusammen", () => {
    expect(
      macroLength([
        { wait: 100, type: "path", points: [[0, 1, 1], [50, 2, 2]] },
        { wait: 10, type: "click", button: "left", x: 0, y: 0, hold: 40 },
        { wait: 5, type: "keyDown", key: "a" },
      ]),
    ).toBe(205);
  });
});

describe("Englisch", () => {
  it("gilt für Tasten, Zahlen und Sätze", () => {
    lang.current = "en";
    const name = () => "OK";
    expect(keyLabel("ctrl+shift+f8")).toBe("Ctrl + Shift + F8");
    expect(keyLabel("vk200")).toBe("Key 200");
    expect(duration(1500)).toBe("1.5 s");
    expect(rate(1, null)).toBe("That is up to 1,000 clicks per second.");
    expect(rate(1000, null, true)).toBe("That is 1 double click per second.");
    expect(rate(90_000, 100_000)).toBe("About one click every 1 min 35 s.");
    expect(stepText({ wait: 0, type: "down", button: "left", x: 4, y: 5 }, name)).toBe(
      "Press left button at 4, 5",
    );
    expect(stepText({ wait: 0, type: "keyUp", key: "shift" }, name)).toBe("Release Shift");
    expect(stepText({ wait: 0, type: "waitImage", image: "a", timeout: 0 }, name)).toBe(
      "Wait for image “OK”",
    );
  });
});
