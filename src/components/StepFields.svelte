<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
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
    if (key.startsWith("mouse")) app.notify("Das ist eine Maustaste. Nimm dafür einen Klick.", true);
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
  <span>Vorher warten</span>
  <TimeField label="Vorher warten" value={step.wait} onchange={(wait) => change({ wait })} />

  {#if "button" in step}
    <span>Maustaste</span>
    <select
      class="input"
      aria-label="Maustaste"
      value={step.button}
      onchange={(e) => change({ button: e.currentTarget.value })}
    >
      {#each ALL_BUTTONS as button (button)}
        <option value={button}>{buttonName(button)}</option>
      {/each}
    </select>
  {/if}

  {#if "x" in step}
    <span>Stelle</span>
    <div class="row">
      x <NumberField label="x" value={step.x} min={-32768} max={32767} onchange={(x) => change({ x })} />
      y <NumberField label="y" value={step.y} min={-32768} max={32767} onchange={(y) => change({ y })} />
      <button class="button" onclick={pick}><Icon name="target" /> Stelle zeigen</button>
    </div>
  {/if}

  {#if step.type === "scroll"}
    <span>Mausrad</span>
    <div class="row">
      <NumberField
        label="Raster"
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
        aria-label="Richtung"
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
        <option value="up">hoch</option>
        <option value="down">runter</option>
        <option value="left">nach links</option>
        <option value="right">nach rechts</option>
      </select>
    </div>
  {/if}

  {#if "key" in step}
    <span>Taste</span>
    <button class={["button key", { asking }]} onclick={askKey}>
      {asking ? "Taste drücken" : keyLabel(step.key)}
    </button>
  {/if}

  {#if "hold" in step}
    <span>Gedrückt halten</span>
    <TimeField label="Gedrückt halten" value={step.hold} onchange={(hold) => change({ hold })} />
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
    <span>Bild</span>
    <ImageSelect value={step.image} onchange={(image) => change({ image })} />
    <span>Höchstens warten</span>
    <div class="row">
      <TimeField
        label="Höchstens warten"
        value={step.timeout}
        onchange={(timeout) => change({ timeout })}
      />
      <span class="hint">{step.timeout === 0 ? "0 wartet ohne Ende." : "Danach bricht das Makro ab."}</span>
    </div>
  {/if}

  {#if step.type === "path"}
    <span>Weg</span>
    <div class="row">
      {step.points.length} Punkte in {duration(stepLength(step))}
      <button class="button" onclick={jump}>Durch direkten Sprung ersetzen</button>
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
