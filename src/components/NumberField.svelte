<script lang="ts">
  let {
    value,
    label,
    min = 0,
    max = 1e9,
    step = 1,
    width = 92,
    onchange,
  }: {
    value: number;
    label: string;
    min?: number;
    max?: number;
    step?: number;
    width?: number;
    onchange: (value: number) => void;
  } = $props();

  // Only a finished entry counts: while typing "250", neither 2 nor 25 may be pulled up to a
  // minimum.
  function finish(event: Event & { currentTarget: HTMLInputElement }) {
    const input = event.currentTarget;
    const typed = input.valueAsNumber;
    const next = Number.isFinite(typed) ? Math.min(max, Math.max(min, typed)) : value;
    input.value = String(next);
    if (next !== value) onchange(next);
  }
</script>

<input
  class="input"
  type="number"
  aria-label={label}
  {value}
  {min}
  {max}
  {step}
  style:width="{width}px"
  onchange={finish}
/>
