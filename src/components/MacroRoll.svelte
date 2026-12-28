<script lang="ts">
  import { duration } from "../lib/format";
  import { punch, rollLanes } from "../lib/roll";
  import type { Step } from "../lib/types";

  let {
    steps,
    selected,
    onselect,
  }: { steps: Step[]; selected: number | null; onselect: (step: number) => void } = $props();

  const LANE = 16;
  const HOLE = 8;
  const PAD = 12;
  /** Short macros fill the width; long ones scroll. */
  const MIN_PIXELS_PER_SECOND = 30;

  let width = $state(600);

  const lanes = $derived(rollLanes());
  const roll = $derived(punch(steps));
  const perMs = $derived(
    Math.max(MIN_PIXELS_PER_SECOND / 1000, (width - 2 * PAD) / Math.max(roll.length, 500)),
  );
  const paper = $derived(Math.max(width, roll.length * perMs + 2 * PAD));
  /** A mark at a round number of seconds, at least 60 pixels apart. */
  const tick = $derived(
    [100, 200, 500, 1000, 2000, 5000, 10_000, 30_000, 60_000, 300_000].find(
      (ms) => ms * perMs >= 60,
    ) ?? 600_000,
  );
  const ticks = $derived(
    Array.from({ length: Math.floor(roll.length / tick) + 1 }, (_, i) => i * tick),
  );
</script>

<!-- The step list below offers the same selection to the keyboard. -->
<div class="roll" aria-hidden="true">
  <ul>
    {#each lanes as lane (lane)}<li>{lane}</li>{/each}
  </ul>
  <div class="paper" bind:clientWidth={width}>
    <svg width={paper} height={lanes.length * LANE + 18}>
      {#each ticks as ms (ms)}
        <line x1={PAD + ms * perMs} x2={PAD + ms * perMs} y1="0" y2={lanes.length * LANE + 2} />
        <text x={PAD + ms * perMs + 3} y={lanes.length * LANE + 14}>{duration(ms)}</text>
      {/each}
      {#each roll.holes as hole, i (i)}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <rect
          class={{ path: hole.lane === 0, selected: hole.step === selected }}
          x={PAD + hole.from * perMs - HOLE / 2}
          y={hole.lane * LANE + (LANE - (hole.lane === 0 ? 4 : HOLE)) / 2 + 1}
          width={(hole.to - hole.from) * perMs + HOLE}
          height={hole.lane === 0 ? 4 : HOLE}
          rx={hole.lane === 0 ? 2 : HOLE / 2}
          onclick={() => onselect(hole.step)}
        />
      {/each}
    </svg>
  </div>
</div>

<style>
  .roll {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr);
  }

  ul {
    padding-top: 1px;
    color: var(--ink-soft);
    font-size: 12px;
    font-stretch: 85%;
    line-height: 16px;
  }

  .paper {
    overflow-x: auto;
    border-radius: 2px;
    background: var(--paper);
  }

  svg {
    display: block;
  }

  line {
    stroke: var(--hole);
    stroke-opacity: 0.2;
  }

  text {
    fill: var(--ink-soft);
    font-size: 11px;
  }

  rect {
    fill: var(--hole);
  }

  rect.path {
    fill-opacity: 0.55;
  }

  rect.selected {
    fill: var(--run);
    fill-opacity: 1;
    stroke: var(--hole);
    stroke-width: 1.5;
  }
</style>
