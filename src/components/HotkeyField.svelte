<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import Icon from "./Icon.svelte";
  import Keys from "./Keys.svelte";

  let {
    value,
    owner,
    label,
    onchange,
  }: {
    value: string | null;
    /** Id of the entry this hotkey belongs to, so it does not clash with itself. */
    owner: string;
    label: string;
    onchange: (value: string | null) => void;
  } = $props();

  let asking = $state(false);
  const clash = $derived(value ? app.hotkeyClash(value, owner) : null);

  async function ask() {
    if (asking) return api.stopAsking();
    asking = true;
    const hotkey = await app.attempt(api.askHotkey);
    asking = false;
    if (hotkey) onchange(hotkey);
  }
</script>

<div class="row">
  <button class={["button", { asking }]} aria-label="{label}: {value ? 'ändern' : 'festlegen'}" onclick={ask}>
    {#if asking}
      Taste oder Maustaste drücken
    {:else if value}
      <Keys hotkey={value} />
    {:else}
      Hotkey festlegen
    {/if}
  </button>
  {#if value && !asking}
    <button
      class="button quiet square"
      title="Hotkey entfernen"
      aria-label="{label} entfernen"
      onclick={() => onchange(null)}
    >
      <Icon name="close" />
    </button>
  {/if}
  {#if clash && !asking}
    <span class="problem">Schon belegt durch {clash}</span>
  {/if}
</div>

<style>
  .asking {
    border-color: var(--run);
    background: var(--run);
    color: var(--on-run);
  }
</style>
