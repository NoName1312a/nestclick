<script lang="ts">
  import { keyLabels } from "../lib/format";

  let { hotkey }: { hotkey: string } = $props();
</script>

<span class="keys">
  {#each keyLabels(hotkey) as label, i (i)}<kbd>{label}</kbd>{/each}
</span>

<style>
  .keys {
    display: inline-flex;
    gap: 3px;
    white-space: nowrap;
  }

  kbd {
    padding: 0 6px;
    border: 1px solid var(--line);
    border-bottom-width: 2px;
    border-radius: 4px;
    background: var(--field);
    color: var(--ink);
    font: inherit;
    font-size: 13px;
    line-height: 19px;
  }
</style>
