<script lang="ts">
  // How fast does the user click? Every click punches a hole into the sheet, one row per second.
  import { onMount } from "svelte";
  import Choice from "../components/Choice.svelte";
  import Icon from "../components/Icon.svelte";
  import { app } from "../lib/app.svelte";
  import { ClickTest, DURATIONS, place, rows } from "../lib/clicktest.svelte";
  import { number } from "../lib/format";
  import { t } from "../lib/lang.svelte";

  const ROW = 13;
  const HOLE = 7;
  /** The core reports its own clicks every tenth of a second. The result waits for that. */
  const REPORT_MS = 150;

  const saved = $derived(app.data.clickTest);
  const test = new ClickTest(app.data.clickTest.seconds);

  let canvas: HTMLCanvasElement;
  let width = $state(600);
  let now = $state(0);
  let frame = 0;
  let ownBefore = 0;
  let result = $state<"best" | "helped" | null>(null);

  const best = $derived(saved.bests[test.seconds]);
  const left = $derived(Math.max(0, Math.ceil(test.seconds - now / 1000)));
  const lines = $derived(rows(test.seconds));
  const head = $derived(place(Math.min(now, test.seconds * 1000), test.seconds));

  const clicks = (count: number) => (count === 1 ? t("Klick", "click") : t("Klicks", "clicks"));
  const rate = (count: number) => number(count / test.seconds);
  const perSecond = (count: number) =>
    `${rate(count) === "1" ? t("Klick", "click") : t("Klicks", "clicks")} ${t("pro Sekunde", "per second")}`;

  /** What NestClick itself has clicked so far. */
  const ownClicks = () => app.status.lanes[0] + app.status.lanes[1];

  function press(event: MouseEvent) {
    event.preventDefault();
    const running = test.phase === "running";
    test.press(event.timeStamp, event.button);
    if (!running && test.phase === "running") {
      now = 0;
      result = null;
      ownBefore = ownClicks();
      frame = requestAnimationFrame(tick);
    }
  }

  function tick() {
    now = performance.now() - test.start;
    if (now < test.seconds * 1000 + REPORT_MS) frame = requestAnimationFrame(tick);
    else finish();
  }

  function finish() {
    test.finish();
    if (ownClicks() !== ownBefore) {
      result = "helped";
    } else if (test.clicks > (best ?? 0)) {
      result = "best";
      app.saveClickTest({ bests: { ...saved.bests, [test.seconds]: test.clicks } });
    }
  }

  function reset(seconds = test.seconds) {
    cancelAnimationFrame(frame);
    test.reset(seconds);
    now = 0;
    result = null;
  }

  function choose(seconds: number) {
    reset(seconds);
    app.saveClickTest({ seconds });
  }

  function forget() {
    const { [test.seconds]: _, ...bests } = saved.bests;
    if (result === "best") result = null;
    app.saveClickTest({ bests });
  }

  function draw() {
    const context = canvas.getContext("2d");
    if (!context) return;
    const scale = devicePixelRatio;
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(lines * ROW * scale);
    context.scale(scale, scale);
    context.fillStyle = getComputedStyle(canvas).color;
    for (const at of test.times) {
      const { row, across } = place(at, test.seconds);
      context.beginPath();
      context.arc(HOLE / 2 + across * (width - HOLE), (row + 0.5) * ROW, HOLE / 2, 0, 7);
      context.fill();
    }
  }

  $effect(() => {
    void test.clicks;
    draw();
  });

  onMount(() => () => cancelAnimationFrame(frame));
</script>

<div class="page">
  <h1>{t("Klick-Test", "Click test")}</h1>
  <div class="row">
    <Choice
      label={t("Dauer", "Duration")}
      value={test.seconds}
      options={DURATIONS.map((value) => ({ value, label: `${value} s` }))}
      onchange={choose}
    />
    {#if test.phase === "running"}
      <button class="button" onclick={() => reset()}>{t("Abbrechen", "Cancel")}</button>
    {/if}
    <p class="best">
      {#if best}
        {t("Bestwert", "Best")}
        <strong>{rate(best)}</strong>
        {perSecond(best)}
        <button
          class="button quiet square"
          title={t("Bestwert löschen", "Delete best")}
          aria-label={t("Bestwert löschen", "Delete best")}
          disabled={test.phase === "running"}
          onclick={forget}
        >
          <Icon name="trash" />
        </button>
      {:else}
        {t("Noch kein Bestwert", "No best yet")}
      {/if}
    </p>
  </div>

  <button type="button" class={["pad", test.phase]} onmousedown={press}>
    <span class="text">
      {#if test.phase === "ready"}
        <span class="big">{t("Klick hier", "Click here")}</span>
        <span>
          {t(
            "So schnell du kannst. Die Zeit läuft ab dem ersten Klick.",
            "As fast as you can. The time starts with your first click.",
          )}
        </span>
      {:else if test.phase === "running"}
        <span class="big">{number(test.clicks)}</span>
        <span class="time">
          {clicks(test.clicks)}, {t(`noch ${left} s`, `${left} s left`)}
        </span>
      {:else}
        <span class="big">{rate(test.clicks)}</span>
        <span class="unit">{perSecond(test.clicks)}</span>
        <span>
          {number(test.clicks)} {clicks(test.clicks)} in {test.seconds} s.
          {#if result === "best"}
            <strong>{t("Neuer Bestwert.", "New best.")}</strong>
          {:else if result === "helped"}
            {t(
              "Zählt nicht als Bestwert, NestClick hat mitgeklickt.",
              "Does not count as your best, NestClick clicked along.",
            )}
          {/if}
        </span>
        <span>{t("Klick für einen neuen Versuch.", "Click to try again.")}</span>
      {/if}
    </span>
    <span class="sheet" aria-hidden="true">
      <span class="seconds">
        {#each { length: lines }, row (row)}<span>{(row * test.seconds) / lines} s</span>{/each}
      </span>
      <span class="paper" bind:clientWidth={width} style:height="{lines * ROW}px">
        <canvas bind:this={canvas}></canvas>
        {#if test.phase === "running"}
          <span
            class="punch"
            style:top="{head.row * ROW}px"
            style:left="{HOLE / 2 + head.across * (width - HOLE)}px"
          ></span>
        {/if}
      </span>
    </span>
  </button>
  <p class="spoken" role="status">
    {#if test.phase === "done"}{rate(test.clicks)} {perSecond(test.clicks)}{/if}
  </p>
</div>

<style>
  .page {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 14px;
    height: 100%;
    padding: 16px 24px 20px;
    overflow: auto;
  }

  h1 {
    font-size: 25px;
    font-weight: 600;
    line-height: 34px;
  }

  .best {
    display: flex;
    align-items: center;
    gap: 5px;
    min-height: 34px;
    margin-left: auto;
    color: var(--ink-soft);
  }

  .best strong {
    color: var(--ink);
  }

  .pad {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 16px;
    min-height: 0;
    padding: 16px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--chassis);
  }

  .pad:hover {
    border-color: var(--action);
  }

  .pad.running {
    border-color: var(--run);
  }

  .text {
    display: grid;
    flex: 1;
    align-content: center;
    justify-items: center;
    color: var(--ink-soft);
  }

  .big {
    color: var(--ink);
    font-family: var(--display);
    font-size: clamp(56px, 28vh - 96px, 120px);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    letter-spacing: -0.02em;
    line-height: 1.05;
  }

  .unit {
    margin-bottom: 6px;
    color: var(--ink);
    font-size: 17px;
  }

  .text strong {
    color: var(--ink);
  }

  .time {
    font-variant-numeric: tabular-nums;
  }

  .sheet {
    display: grid;
    grid-template-columns: 40px minmax(0, 1fr);
    width: 100%;
  }

  .seconds {
    display: grid;
    color: var(--ink-soft);
    font-size: 12px;
    line-height: 13px;
    text-align: left;
  }

  .paper {
    position: relative;
    border-radius: 2px;
    background: var(--paper);
  }

  canvas {
    display: block;
    width: 100%;
    height: 100%;
    color: var(--hole);
  }

  .punch {
    position: absolute;
    width: 4px;
    height: 13px;
    margin-left: -2px;
    border-radius: 2px;
    background: var(--run);
  }

  .spoken {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
