<script lang="ts">
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import ListPane from "../components/ListPane.svelte";
  import ScriptEditor from "../components/ScriptEditor.svelte";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { newScript } from "../lib/commands";
  import { t } from "../lib/lang.svelte";
  import type { Script } from "../lib/types";

  const item = $derived(app.current("script"));

  function add() {
    const name = freeName(t("Skript", "Script"), app.data.scripts);
    app.add({ kind: "script", item: { id: newId(), name, hotkey: null, text: newScript() } });
  }

  function duplicate(script: Script) {
    const copy = $state.snapshot(script);
    app.add({
      kind: "script",
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} ${t("Kopie", "copy")}` },
    });
  }
</script>

<div class="split">
  <ListPane kind="script" label={t("Skripte", "Scripts")}>
    {#snippet actions()}
      <button class="button" onclick={add}><Icon name="plus" /> {t("Neues Skript", "New script")}</button>
    {/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      <div class="editor">
        <EditorHead entry={{ kind: "script", item }} onduplicate={() => duplicate(item)} />
        <ScriptEditor script={item} />
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>{t("Noch kein Skript", "No script yet")}</h2>
      <p class="hint">
        {t(
          "Ein Skript reiht Befehle wie click, wait und loop aneinander und kann auf Bilder reagieren. Neue Skripte beginnen mit einem Beispiel.",
          "A script lines up commands such as click, wait and loop and can react to images. New scripts start with an example.",
        )}
      </p>
    </div>
  {/if}
</div>
