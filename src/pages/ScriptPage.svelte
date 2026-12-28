<script lang="ts">
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import ListPane from "../components/ListPane.svelte";
  import ScriptEditor from "../components/ScriptEditor.svelte";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { NEW_SCRIPT } from "../lib/commands";
  import type { Script } from "../lib/types";

  const item = $derived(app.current("script"));

  function add() {
    const name = freeName("Skript", app.data.scripts);
    app.add({ kind: "script", item: { id: newId(), name, hotkey: null, text: NEW_SCRIPT } });
  }

  function duplicate(script: Script) {
    const copy = $state.snapshot(script);
    app.add({
      kind: "script",
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} Kopie` },
    });
  }
</script>

<div class="split">
  <ListPane kind="script" label="Skripte">
    {#snippet actions()}
      <button class="button" onclick={add}><Icon name="plus" /> Neues Skript</button>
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
      <h2>Noch kein Skript</h2>
      <p class="hint">
        Ein Skript reiht Befehle wie click, wait und loop aneinander und kann auf Bilder reagieren. Neue
        Skripte beginnen mit einem Beispiel.
      </p>
    </div>
  {/if}
</div>
