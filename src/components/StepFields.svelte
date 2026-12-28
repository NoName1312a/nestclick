<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import { buttonName, duration, keyLabel, stepLength } from "../lib/format";
  import type { Button, Step } from "../lib/types";
  import Icon from "./Icon.svelte";
  import ImageSelect from "./ImageSelect.svelte";
  import NumberField from "./NumberField.svelte";
  import TimeField from "./TimeField.svelte";

  let { step, onchange }: { step: Step; onchange: (step: Step) => void } = $props();

  const ALL_BUTTONS: Button[] = ["left", "middle", "right", "x1", "x2"];

  const change = (values: object) => onchange({ ...step, ...values } as Step);

  async function pick() {
    const picked = await app.attempt(api.pickPoint);
    if (picked) change(picked[0]);
  }

  let asking = $state(false);
  async function askKey() {
    if (asking) return api.stopAsking();
    asking = true;
    const hotkey = await app.attempt(api.askHotkey);
    asking = false;
    if (!hotkey) return;
    // Modifiers are steps of their own; this step is only about the key itself.
    const key = hotkey.endsWith("+") ? "+" : (hotkey.split("+").at(-1) ?? hotkey);
    if (key.startsWith("mouse"))
      app.notify(
        t(
          "Das ist eine Maustaste. Nimm dafür einen Klick.",
          "This is a mouse button. Use a click for it.",
        ),
        true,
      );
    else change({ key });
  }

  function jump() {
    if (step.type !== "path") return;
    const last = step.points.at(-1);
    if (last)
      onchange({ wait: step.wait + stepLength(step), type: "move", x: last[1], y: last[2] });
  }
</script>

<div class="fields">
  <span>{t("Vorher warten", "Wait before")}</span>
  <TimeField label=
    {t(
      "Vorher warten",
      "Wait before",
    )}
   value={step.wait} onchange={(wait) => change({ wait })} />

  {#if "button" in step}
    <span>{t("Maustaste", "Mouse button")}</span>
    <select
      class="input"
      aria-label={t("Maustaste", "Mouse button")}
      value={step.button}
      onchange={(e) => change({ button: e.currentTarget.value })}
    >
      {#each ALL_BUTTONS as button (button)}
        <option value={button}>{buttonName(button)}</option>
      {/each}
    </select>
  {/if}

  {#if "x" in step}
    <span>{t("Stelle", "Position")}</span>
    <div class="row">
      x <NumberField label="x" value={step.x} min={-32768} max={32767} onchange={(x) => change({ x })} />
      y <NumberField label="y" value={step.y} min={-32768} max={32767} onchange={(y) => change({ y })} />
      <button class="button" onclick={pick}><Icon name="target" /> 
        {t(
          "Stelle zeigen",
          "Pick on screen",
        )}
      </button>
    </div>
  {/if}

  {#if step.type === "scroll"}
    <span>{t("Mausrad", "Wheel")}</span>
    <div class="row">
      <NumberField
        label={t("Raster", "Notches")}
        value={Math.abs(step.dy || step.dx)}
        min={0.1}
        max={1000}
        step={1}
        onchange={(amount) =>
          change(
            step.dy !== 0 || step.dx === 0
              ? { dy: amount * (step.dy < 0 ? -1 : 1) }
              : { dx: amount * Math.sign(step.dx) },
          )}
      />
      <select
        class="input"
        aria-label={t("Richtung", "Direction")}
        value={step.dy !== 0 ? (step.dy > 0 ? "up" : "down") : step.dx > 0 ? "right" : "left"}
        onchange={(e) => {
          const amount = Math.abs(step.dy || step.dx);
          const way = e.currentTarget.value;
          change({
            dy: way === "up" ? amount : way === "down" ? -amount : 0,
            dx: way === "right" ? amount : way === "left" ? -amount : 0,
          });
        }}
      >
        <option value="up">{t("hoch", "up")}</option>
        <option value="down">{t("runter", "down")}</option>
        <option value="left">{t("nach links", "left")}</option>
        <option value="right">{t("nach rechts", "right")}</option>
      </select>
    </div>
  {/if}

  {#if "key" in step}
    <span>{t("Taste", "Key")}</span>
    <button class={["button key", { asking }]} onclick={askKey}>
      {asking ? t("Taste drücken", "Press a key") : keyLabel(step.key)}
    </button>
  {/if}

  {#if "hold" in step}
    <span>{t("Gedrückt halten", "Hold for")}</span>
    <TimeField label=
      {t(
        "Gedrückt halten",
        "Hold for",
      )}
     value={step.hold} onchange={(hold) => change({ hold })} />
  {/if}

  {#if step.type === "text"}
    <span>Text</span>
    <input
      class="input"
      aria-label="Text"
      value={step.text}
      onchange={(e) => change({ text: e.currentTarget.value })}
    />
  {/if}

  {#if "image" in step}
    <span>{t("Bild", "Image")}</span>
    <ImageSelect value={step.image} onchange={(image) => change({ image })} />
    <span>{t("Höchstens warten", "Wait at most")}</span>
    <div class="row">
      <TimeField
        label={t("Höchstens warten", "Wait at most")}
        value={step.timeout}
        onchange={(timeout) => change({ timeout })}
      />
      <span class="hint">
        {step.timeout === 0
          ? t("0 wartet ohne Ende.", "0 waits forever.")
          : t("Danach bricht das Makro ab.", "After that the macro stops.")}
      </span>
    </div>
  {/if}

  {#if step.type === "path"}
    <span>{t("Weg", "Path")}</span>
    <div class="row">
      {step.points.length} {t("Punkte in", "points in")} {duration(stepLength(step))}
      <button class="button" onclick={jump}>
        {t(
          "Durch direkten Sprung ersetzen",
          "Replace with a direct jump",
        )}
      </button>
    </div>
  {/if}
</div>

<style>
  .fields {
    display: grid;
    grid-template-columns: 124px minmax(0, 1fr);
    gap: 10px 12px;
    align-items: center;
    justify-items: start;
    padding: 12px 14px 14px;
  }

  .fields > span:nth-child(odd) {
    color: var(--ink-soft);
  }

  .key {
    min-width: 110px;
  }

  .asking {
    border-color: var(--run);
    background: var(--run);
    color: var(--on-run);
  }

  input {
    width: min(100%, 360px);
  }
</style>
