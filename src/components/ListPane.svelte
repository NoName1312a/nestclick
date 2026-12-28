<script lang="ts">
  import type { Snippet } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import type { Entry, Kind } from "../lib/types";
  import Icon from "./Icon.svelte";
  import Keys from "./Keys.svelte";

  let {
    kind,
    label,
    actions,
    thumb,
  }: {
    kind: Entry["kind"];
    label: string;
    /** Buttons above the list. */
    actions: Snippet;
    thumb?: Snippet<[string]>;
  } = $props();

  const current = $derived(app.current(kind)?.id);
</script>

<div class="pane">
  <div class="actions">{@render actions()}</div>
  <ul aria-label={label}>
    {#each app.list(kind) as item (item.id)}
      {const job = $derived(kind === "image" ? undefined : app.job(kind as Kind, item.id))}
      <li>
        <button
          aria-current={item.id === current}
          onclick={() => (app.selected[kind] = item.id)}
        >
          {@render thumb?.(item.id)}
          <span class="name">{item.name || t("Ohne Namen", "Unnamed")}</span>
          {#if job}
            <span class="state" title={job.paused ? t("Pausiert", "Paused") : t("Läuft", "Running")}>
              <Icon name={job.paused ? "pause" : "play"} />
            </span>
          {:else if "hotkey" in item && item.hotkey}
            <Keys hotkey={item.hotkey} />
          {/if}
        </button>
      </li>
    {/each}
  </ul>
</div>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid var(--line);
  }

  .actions {
    display: grid;
    gap: 8px;
    padding: 16px 12px 12px;
  }

  /* The narrowest window has no room for every label in one line. */
  .actions :global(.button) {
    white-space: normal;
  }

  ul {
    flex: 1;
    padding: 2px 12px 12px;
    overflow: auto;
  }

  /* A long hotkey goes below the name instead of cutting it off. */
  button {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    width: 100%;
    min-height: 40px;
    padding: 6px 8px 6px 10px;
    border: 0;
    border-radius: var(--radius);
    background: none;
    text-align: left;
  }

  button:hover {
    background: var(--tint);
  }

  button[aria-current="true"] {
    background: var(--field);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .name {
    flex: 1 1 auto;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .state {
    display: grid;
    padding: 1px;
    border-radius: 11px;
    background: var(--run);
    color: var(--on-run);
  }
</style>
