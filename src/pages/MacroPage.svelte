<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import Keys from "../components/Keys.svelte";
  import ListPane from "../components/ListPane.svelte";
  import MacroEditor from "../components/MacroEditor.svelte";
  import NumberField from "../components/NumberField.svelte";
  import { api } from "../lib/api";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { duration, macroLength } from "../lib/format";
  import type { Macro } from "../lib/types";

  const item = $derived(app.current("macro"));
  const recording = $derived(app.status.recording !== null);
  const hotkey = $derived(app.data.settings.recordHotkey);

  function add() {
    const macro: Macro = {
      id: newId(),
      name: freeName("Makro", app.data.macros),
      hotkey: null,
      steps: [],
      speed: 1,
      repeat: 1,
    };
    app.add({ kind: "macro", item: macro });
  }

  function duplicate(macro: Macro) {
    const copy = $state.snapshot(macro) as Macro;
    app.add({
      kind: "macro",
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} Kopie` },
    });
  }

  function change(macro: Macro, values: Partial<Macro>) {
    Object.assign(macro, values);
    app.save({ kind: "macro", item: macro });
  }
</script>

<div class="split">
  <ListPane kind="macro" label="Makros">
    {#snippet actions()}
      <button class={["button", { danger: recording }]} onclick={() => app.attempt(api.toggleRecording)}>
        <Icon name={recording ? "stop" : "record"} />
        {recording ? "Aufnahme beenden" : "Aufnehmen"}
        {#if hotkey}<Keys {hotkey} />{/if}
      </button>
      <button class="button" onclick={add}><Icon name="plus" /> Leeres Makro</button>
    {/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      <div class="editor">
        <EditorHead entry={{ kind: "macro", item }} startLabel="Abspielen" onduplicate={() => duplicate(item)} />
        <div class="form">
          <span class="label">Tempo</span>
          <div class="row">
            <input
              type="range"
              aria-label="Tempo"
              min="-1"
              max="1"
              step="0.05"
              value={Math.log10(item.speed)}
              onchange={(e) =>
                change(item, { speed: Math.round(10 ** e.currentTarget.valueAsNumber * 10) / 10 })}
            />
            <NumberField
              label="Tempo als Faktor"
              value={item.speed}
              min={0.1}
              max={10}
              step={0.1}
              width={76}
              onchange={(speed) => change(item, { speed })}
            />-fach
            <span class="hint">Ein Durchlauf dauert {duration(macroLength(item.steps) / item.speed)}.</span>
          </div>
          <span class="label">Wiederholen</span>
          <div class="row">
            <Choice
              label="Wiederholen"
              value={item.repeat === 0}
              options={[
                { value: false, label: "Anzahl" },
                { value: true, label: "Bis ich stoppe" },
              ]}
              onchange={(endless) => change(item, { repeat: endless ? 0 : 1 })}
            />
            {#if item.repeat > 0}
              <NumberField
                label="Durchläufe"
                value={item.repeat}
                min={1}
                max={1_000_000}
                onchange={(repeat) => change(item, { repeat: Math.round(repeat) })}
              />
              mal
            {/if}
          </div>
        </div>
        <MacroEditor macro={item} />
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>Noch kein Makro</h2>
      <p class="hint">
        Starte die Aufnahme und führe vor, was wiederholt werden soll. Klicks in diesem Fenster zählen
        nicht mit. Passwörter solltest du dabei nicht eintippen: Die Tasten werden lesbar gespeichert.
      </p>
    </div>
  {/if}
</div>

<style>
  input[type="range"] {
    width: 180px;
    accent-color: var(--action);
  }
</style>
