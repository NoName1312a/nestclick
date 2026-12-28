<script lang="ts">
  // The paper roll at the bottom: every click and key punches a hole that travels to the left.
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { duration, number } from "../lib/format";
  import { t } from "../lib/lang.svelte";
  import type { Kind } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Keys from "./Keys.svelte";

  const lanes = $derived([
    t("Linke Taste", "Left button"),
    t("Andere Tasten", "Other buttons"),
    t("Tastatur", "Keyboard"),
    t("Mausrad", "Wheel"),
    t("Bild gefunden", "Image found"),
  ]);
  const LANES = 5;
  const LANE_HEIGHT = 13;
  const SPEED = 70; // Pixels per second.
  const HOLE = 7;
  /** Room between the punch and the right edge. */
  const PUNCH_AT = 14;
  /** From this many per update on, the holes touch and become a slot. */
  const SLOT_FROM = 4;

  const units: Record<Kind, [string, string]> = $derived({
    clicker: [t("Klick", "click"), t("Klicks", "clicks")],
    macro: [t("Durchlauf", "run"), t("Durchläufe", "runs")],
    script: [t("Befehl", "command"), t("Befehle", "commands")],
    afk: [t("Tastendruck", "key press"), t("Tastendrücke", "key presses")],
    trigger: [t("Treffer", "hit"), t("Treffer", "hits")],
  });

  let canvas: HTMLCanvasElement;
  let width = $state(600);
  let holes: { lane: number; from: number; to: number }[] = [];
  let last = app.status.lanes;
  let lastAt = performance.now();
  let frame = 0;

  const jobs = $derived(app.status.jobs);
  const allPaused = $derived(jobs.length > 0 && jobs.every((job) => job.paused));
  const recording = $derived(app.status.recording);
  const busy = $derived(jobs.length > 0 || recording !== null);

  const still = matchMedia("(prefers-reduced-motion: reduce)");

  function draw(now: number) {
    frame = 0;
    const context = canvas.getContext("2d");
    if (!context) return;
    const scale = devicePixelRatio;
    const height = LANES * LANE_HEIGHT;
    if (canvas.width !== Math.round(width * scale)) canvas.width = Math.round(width * scale);
    if (canvas.height !== Math.round(height * scale)) canvas.height = Math.round(height * scale);
    context.setTransform(scale, 0, 0, scale, 0, 0);
    context.clearRect(0, 0, width, height);
    context.fillStyle = getComputedStyle(canvas).color;
    const place = (at: number) => width - PUNCH_AT - ((now - at) / 1000) * SPEED;
    holes = holes.filter((hole) => place(hole.to) > -HOLE);
    for (const hole of holes) {
      const left = place(hole.from) - HOLE / 2;
      const length = place(hole.to) - place(hole.from) + HOLE;
      context.beginPath();
      context.roundRect(left, hole.lane * LANE_HEIGHT + 3, length, HOLE, HOLE / 2);
      context.fill();
    }
    if (holes.length > 0 && !still.matches) schedule();
  }

  function schedule() {
    if (!frame) frame = requestAnimationFrame(draw);
  }

  $effect(() => {
    const totals = app.status.lanes;
    const now = performance.now();
    // After a quiet time the last update is long ago; the holes belong to the last tenth.
    const from = Math.max(lastAt, now - 100);
    totals.forEach((total, lane) => {
      const count = total - (last[lane] ?? 0);
      if (count >= SLOT_FROM) holes.push({ lane, from, to: now });
      else
        for (let i = 1; i <= count; i++) {
          const at = from + ((now - from) * i) / count;
          holes.push({ lane, from: at, to: at });
        }
    });
    last = totals;
    lastAt = now;
    schedule();
  });

  $effect(() => {
    void width;
    schedule();
  });

  onMount(() => () => cancelAnimationFrame(frame));

  const speedOf = (count: number, seconds: number) =>
    seconds >= 2 ? `, ${number(count / seconds)} ${t("pro Sekunde", "per second")}` : "";
</script>

<footer>
  <div class={["roll", { busy }]}>
    <ul class="lanes" aria-hidden="true">
      {#each lanes as lane (lane)}<li>{lane}</li>{/each}
    </ul>
    <div class="paper" bind:clientWidth={width}>
      <canvas bind:this={canvas} style:height="{LANES * LANE_HEIGHT}px"></canvas>
      <span class="punch"></span>
    </div>
  </div>
  <div class="bar">
    <div class="state" role="status">
      {#if recording !== null}
        <strong>{t("Aufnahme läuft", "Recording")}</strong>
        <span>{recording} {recording === 1 ? t("Schritt", "step") : t("Schritte", "steps")}</span>
      {:else if jobs.length === 1 && jobs[0]}
        {const job = $derived(jobs[0])}
        <strong>{job.name}</strong>
        <span>
          {number(job.count)}
          {units[job.kind][job.count === 1 ? 0 : 1]}{job.seconds > 0
            ? ` in ${duration(job.seconds * 1000)}`
            : ""}{job.kind === "clicker"
            ? speedOf(job.count, job.seconds)
            : ""}{job.paused ? t(", pausiert", ", paused") : ""}
        </span>
      {:else if jobs.length > 1}
        <strong>{jobs.length} {t("Profile laufen", "profiles are running")}</strong>
        <span>{jobs.map((job) => job.name).join(", ")}</span>
      {:else}
        <span>{t("Gerade läuft nichts.", "Nothing is running.")}</span>
      {/if}
    </div>
    {#if recording !== null}
      <button class="button" onclick={() => app.attempt(api.toggleRecording)}>
        <Icon name="stop" /> {t("Aufnahme beenden", "Stop recording")}
        {#if app.data.settings.recordHotkey}<Keys hotkey={app.data.settings.recordHotkey} />{/if}
      </button>
    {/if}
    <button class="button" disabled={jobs.length === 0} onclick={() => app.attempt(api.togglePause)}>
      <Icon name={allPaused ? "play" : "pause"} />
      {allPaused ? t("Fortsetzen", "Resume") : t("Pause", "Pause")}
      {#if app.data.settings.pauseHotkey}<Keys hotkey={app.data.settings.pauseHotkey} />{/if}
    </button>
    <button class="button danger" disabled={!busy} onclick={() => app.attempt(api.stopAll)}>
      {t("Not-Stopp", "Emergency stop")}
      {#if app.data.settings.panicHotkey}<Keys hotkey={app.data.settings.panicHotkey} />{/if}
    </button>
  </div>
</footer>

<style>
  footer {
    grid-column: 1 / -1;
    display: grid;
    gap: 10px;
    padding: 12px 16px;
    border-top: 1px solid var(--line);
    background: var(--chassis);
  }

  .roll {
    display: grid;
    grid-template-columns: 104px minmax(0, 1fr);
  }

  .lanes {
    color: var(--ink-soft);
    font-size: 12px;
    font-stretch: 85%;
    line-height: 13px;
  }

  .paper {
    position: relative;
    height: 65px;
    border-radius: 2px;
    background: var(--paper);
  }

  canvas {
    display: block;
    width: 100%;
    color: var(--hole);
  }

  .punch {
    position: absolute;
    top: -4px;
    right: 12px;
    bottom: -4px;
    width: 4px;
    border-radius: 2px;
    background: var(--line);
  }

  .busy .punch {
    background: var(--run);
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .state {
    display: flex;
    flex: 1;
    gap: 10px;
    min-width: 0;
    white-space: nowrap;
  }

  .state span {
    overflow: hidden;
    color: var(--ink-soft);
    text-overflow: ellipsis;
  }
</style>
