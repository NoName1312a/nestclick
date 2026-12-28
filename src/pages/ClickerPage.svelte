<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import ListPane from "../components/ListPane.svelte";
  import NumberField from "../components/NumberField.svelte";
  import TimeField from "../components/TimeField.svelte";
  import { api } from "../lib/api";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { BUTTONS, rate } from "../lib/format";
  import type { Clicker } from "../lib/types";

  const item = $derived(app.current("clicker"));

  function add() {
    const clicker: Clicker = {
      id: newId(),
      name: freeName("Klicker", app.data.clickers),
      hotkey: null,
      intervalMs: 100,
      intervalMaxMs: null,
      button: "left",
      double: false,
      point: null,
      spread: 0,
      limit: 0,
    };
    app.add({ kind: "clicker", item: clicker });
  }

  function duplicate(clicker: Clicker) {
    const copy = $state.snapshot(clicker);
    app.add({
      kind: "clicker",
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} Kopie` },
    });
  }

  function change(clicker: Clicker, values: Partial<Clicker>) {
    Object.assign(clicker, values);
    app.save({ kind: "clicker", item: clicker });
  }

  async function pick(clicker: Clicker) {
    const picked = await app.attempt(api.pickPoint);
    if (picked) change(clicker, { point: picked[0] });
    return Boolean(picked);
  }

  async function choosePlace(clicker: Clicker, fixed: boolean) {
    if (!fixed) return change(clicker, { point: null });
    clicker.point = { x: 0, y: 0 };
    if (!(await pick(clicker))) clicker.point = null;
  }
</script>

<div class="split">
  <ListPane kind="clicker" label="Klicker">
    {#snippet actions()}
      <button class="button" onclick={add}><Icon name="plus" /> Neuer Klicker</button>
    {/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      <div class="editor">
        <EditorHead entry={{ kind: "clicker", item }} onduplicate={() => duplicate(item)} />
        <div class="form">
          <span class="label">Abstand</span>
          <div class="stack">
            <Choice
              label="Art des Abstands"
              value={item.intervalMaxMs !== null}
              options={[
                { value: false, label: "Gleichmäßig" },
                { value: true, label: "Zufällig" },
              ]}
              onchange={(random) =>
                change(item, { intervalMaxMs: random ? item.intervalMs * 1.5 : null })}
            />
            <div class="row">
              <TimeField
                label="Abstand"
                value={item.intervalMs}
                min={1}
                onchange={(ms) =>
                  change(item, {
                    intervalMs: ms,
                    intervalMaxMs: item.intervalMaxMs && Math.max(ms, item.intervalMaxMs),
                  })}
              />
              {#if item.intervalMaxMs !== null}
                bis
                <TimeField
                  label="Höchster Abstand"
                  value={item.intervalMaxMs}
                  min={item.intervalMs}
                  onchange={(ms) => change(item, { intervalMaxMs: ms })}
                />
              {/if}
            </div>
            <p class="hint">{rate(item.intervalMs, item.intervalMaxMs, item.double)}</p>
          </div>

          <span class="label">Maustaste</span>
          <div class="row">
            <Choice
              label="Maustaste"
              value={item.button}
              options={BUTTONS}
              onchange={(button) => change(item, { button })}
            />
            <Choice
              label="Klickart"
              value={item.double}
              options={[
                { value: false, label: "Einfach" },
                { value: true, label: "Doppelt" },
              ]}
              onchange={(double) => change(item, { double })}
            />
          </div>

          <span class="label">Position</span>
          <div class="stack">
            <Choice
              label="Position"
              value={item.point !== null}
              options={[
                { value: false, label: "Am Mauszeiger" },
                { value: true, label: "Feste Stelle" },
              ]}
              onchange={(fixed) => choosePlace(item, fixed)}
            />
            {#if item.point}
              {const point = $derived(item.point)}
              <div class="row">
                x <NumberField
                  label="x"
                  value={point.x}
                  min={-32768}
                  max={32767}
                  onchange={(x) => change(item, { point: { ...point, x } })}
                />
                y <NumberField
                  label="y"
                  value={point.y}
                  min={-32768}
                  max={32767}
                  onchange={(y) => change(item, { point: { ...point, y } })}
                />
                <button class="button" onclick={() => pick(item)}>
                  <Icon name="target" /> Stelle zeigen
                </button>
              </div>
              <div class="row">
                Streuung <NumberField
                  label="Streuung in Pixeln"
                  value={item.spread}
                  max={2000}
                  width={76}
                  onchange={(spread) => change(item, { spread })}
                /> Pixel
              </div>
            {:else}
              <p class="hint">
                Startest du mit der Maus, beginnt das Klicken, sobald der Zeiger dieses Fenster
                verlässt.
              </p>
            {/if}
          </div>

          <span class="label">Ende</span>
          <div class="row">
            <Choice
              label="Ende"
              value={item.limit > 0}
              options={[
                { value: false, label: "Bis ich stoppe" },
                { value: true, label: "Nach Anzahl" },
              ]}
              onchange={(limited) => change(item, { limit: limited ? 100 : 0 })}
            />
            {#if item.limit > 0}
              <NumberField
                label="Anzahl"
                value={item.limit}
                min={1}
                onchange={(limit) => change(item, { limit: Math.round(limit) })}
              />
              {item.double ? "Doppelklicks" : "Klicks"}
            {/if}
          </div>
        </div>
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>Noch kein Klicker</h2>
      <p class="hint">Ein Klicker drückt eine Maustaste in dem Abstand, den du einstellst.</p>
    </div>
  {/if}
</div>
