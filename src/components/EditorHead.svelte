<script lang="ts">
  import { onMount } from "svelte";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import type { Entry, Kind } from "../lib/types";
  import HotkeyField from "./HotkeyField.svelte";
  import Icon from "./Icon.svelte";

  let {
    entry,
    startLabel,
    onduplicate,
  }: { entry: Entry; startLabel?: string; onduplicate?: () => void } = $props();

  const item = $derived(entry.item);
  const kind = $derived(entry.kind === "image" ? null : (entry.kind as Kind));
  const job = $derived(kind ? app.job(kind, item.id) : undefined);

  let confirming = $state(false);
  let field = $state<HTMLInputElement>();

  // Something new starts with its name: the suggestion is selected, so typing replaces it.
  onMount(() => {
    if (app.unnamed !== item.id) return;
    app.unnamed = null;
    field?.select();
  });

  const save = () => app.save(entry);
</script>

<header>
  <div class="title">
    <input
      class="name"
      aria-label="Name"
      maxlength="60"
      bind:this={field}
      bind:value={item.name}
      oninput={save}
      onkeydown={(e) => e.key === "Enter" && !e.isComposing && field?.blur()}
    />
    {#if confirming}
      <button class="button danger" onclick={() => app.remove(entry.kind, item.id)}>
        {t(`„${item.name}“ löschen`, `Delete “${item.name}”`)}
      </button>
      <button class="button" onclick={() => (confirming = false)}>{t("Behalten", "Keep")}</button>
    {:else}
      <button
        class="button quiet square"
        title={t("Umbenennen", "Rename")}
        aria-label={t("Umbenennen", "Rename")}
        onclick={() => field?.select()}
      >
        <Icon name="edit" />
      </button>
      {#if onduplicate}
        <button
          class="button quiet square"
          title={t("Kopie anlegen", "Make a copy")}
          aria-label={t("Kopie anlegen", "Make a copy")}
          onclick={onduplicate}
        >
          <Icon name="copy" />
        </button>
      {/if}
      <button
        class="button quiet square"
        title={t("Löschen", "Delete")}
        aria-label={t("Löschen", "Delete")}
        onclick={() => (confirming = true)}
      >
        <Icon name="trash" />
      </button>
    {/if}
  </div>
  {#if kind && "hotkey" in item}
    <div class="row">
      <button
        class={["button start", { main: !job, running: job }]}
        onclick={() => app.toggle(kind, item.id)}
      >
        <Icon name={job ? "stop" : "play"} />
        {job ? t("Stoppen", "Stop") : (startLabel ?? t("Starten", "Start"))}
      </button>
      <HotkeyField
        value={item.hotkey}
        owner={item.id}
        label="Hotkey"
        onchange={(hotkey) => {
          item.hotkey = hotkey;
          save();
        }}
      />
    </div>
  {/if}
</header>

<style>
  header {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 14px;
    margin-bottom: 26px;
  }

  .title {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .name {
    flex: 1;
    min-width: 0;
    margin-left: -8px;
    padding: 2px 8px;
    border: 1px solid transparent;
    border-radius: var(--radius);
    background: none;
    font-size: 25px;
    font-weight: 600;
    user-select: text;
  }

  .name:hover {
    border-color: var(--line);
  }

  .name:focus {
    background: var(--field);
  }

  .start {
    min-width: 128px;
  }
</style>
