<script lang="ts" module>
  const UNITS = [
    { label: "ms", ms: 1 },
    { label: "s", ms: 1000 },
    { label: "min", ms: 60_000 },
  ];

  function fitting(ms: number): number {
    if (ms >= 60_000 && ms % 60_000 === 0) return 60_000;
    return ms >= 1000 && ms % 100 === 0 ? 1000 : 1;
  }
</script>

<script lang="ts">
  import { t } from "../lib/lang.svelte";
  import NumberField from "./NumberField.svelte";

  let {
    value,
    label,
    min = 0,
    max = 3_600_000,
    onchange,
  }: {
    /** Milliseconds. */
    value: number;
    label: string;
    min?: number;
    max?: number;
    onchange: (ms: number) => void;
  } = $props();

  // The unit is the user's choice from here on; it only starts out fitting the value.
  // svelte-ignore state_referenced_locally
  let unit = $state(fitting(value));

  const shown = $derived(Math.round((value / unit) * 1000) / 1000);

  function changeUnit(event: Event & { currentTarget: HTMLSelectElement }) {
    // "5 ms" with "s" chosen means 5 seconds.
    const amount = shown;
    unit = Number(event.currentTarget.value);
    onchange(Math.min(max, Math.max(min, amount * unit)));
  }
</script>

<span class="time">
  <NumberField
    value={shown}
    {label}
    min={min / unit}
    max={max / unit}
    step={unit === 1 ? 1 : 0.1}
    width={84}
    onchange={(amount) => onchange(amount * unit)}
  />
  <select class="input" aria-label="{label}, {t('Einheit', 'unit')}" value={unit} onchange={changeUnit}>
    {#each UNITS as option (option.ms)}
      <option value={option.ms}>{option.label}</option>
    {/each}
  </select>
</span>

<style>
  .time {
    display: inline-flex;
    gap: 4px;
  }
</style>
