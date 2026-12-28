<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import ListPane from "../components/ListPane.svelte";
  import NumberField from "../components/NumberField.svelte";
  import TimeField from "../components/TimeField.svelte";
  import { api } from "../lib/api";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { buttons, rate } from "../lib/format";
  import { t } from "../lib/lang.svelte";
  import type { Clicker } from "../lib/types";

  const item = $derived(app.current("clicker"));

  function add() {
    const clicker: Clicker = {
      id: newId(),
      name: freeName(t("Klicker", "Clicker"), app.data.clickers),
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
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} ${t("Kopie", "copy")}` },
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
  <ListPane kind="clicker" label={t("Klicker", "Clicker")}>
    {#snippet actions()}
      <button class="button" onclick={add}><Icon name="plus" /> {t("Neuer Klicker", "New clicker")}</button>
    {/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      <div class="editor">
        <EditorHead entry={{ kind: "clicker", item }} onduplicate={() => duplicate(item)} />
        <div class="form">
          <span class="label">{t("Abstand", "Interval")}</span>
          <div class="stack">
            <Choice
              label={t("Art des Abstands", "Kind of interval")}
              value={item.intervalMaxMs !== null}
              options={[
                { value: false, label: t("Gleichmäßig", "Steady") },
                { value: true, label: t("Zufällig", "Random") },
              ]}
              onchange={(random) =>
                change(item, { intervalMaxMs: random ? item.intervalMs * 1.5 : null })}
            />
            <div class="row">
              <TimeField
                label={t("Abstand", "Interval")}
                value={item.intervalMs}
                min={1}
                onchange={(ms) =>
                  change(item, {
                    intervalMs: ms,
                    intervalMaxMs: item.intervalMaxMs && Math.max(ms, item.intervalMaxMs),
                  })}
              />
              {#if item.intervalMaxMs !== null}
                {t("bis", "to")}
                <TimeField
                  label={t("Höchster Abstand", "Longest interval")}
                  value={item.intervalMaxMs}
                  min={item.intervalMs}
                  onchange={(ms) => change(item, { intervalMaxMs: ms })}
                />
              {/if}
            </div>
            <p class="hint">{rate(item.intervalMs, item.intervalMaxMs, item.double)}</p>
          </div>

          <span class="label">{t("Maustaste", "Mouse button")}</span>
          <div class="row">
            <Choice
              label={t("Maustaste", "Mouse button")}
              value={item.button}
              options={buttons()}
              onchange={(button) => change(item, { button })}
            />
            <Choice
              label={t("Klickart", "Kind of click")}
              value={item.double}
              options={[
                { value: false, label: t("Einfach", "Single") },
                { value: true, label: t("Doppelt", "Double") },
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
                { value: false, label: t("Am Mauszeiger", "At the cursor") },
                { value: true, label: t("Feste Stelle", "Fixed position") },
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
                  <Icon name="target" /> {t("Stelle zeigen", "Pick on screen")}
                </button>
              </div>
              <div class="row">
                {t("Streuung", "Spread")} <NumberField
                  label={t("Streuung in Pixeln", "Spread in pixels")}
                  value={item.spread}
                  max={2000}
                  width={76}
                  onchange={(spread) => change(item, { spread })}
                /> {t("Pixel", "pixels")}
              </div>
            {:else}
              <p class="hint">
                {t(
                  "Startest du mit der Maus, beginnt das Klicken, sobald der Zeiger dieses Fenster verlässt.",
                  "If you start with the mouse, clicking begins as soon as the cursor leaves this window.",
                )}
              </p>
            {/if}
          </div>

          <span class="label">{t("Ende", "End")}</span>
          <div class="row">
            <Choice
              label={t("Ende", "End")}
              value={item.limit > 0}
              options={[
                { value: false, label: t("Bis ich stoppe", "Until I stop") },
                { value: true, label: t("Nach Anzahl", "After a number") },
              ]}
              onchange={(limited) => change(item, { limit: limited ? 100 : 0 })}
            />
            {#if item.limit > 0}
              <NumberField
                label={t("Anzahl", "Number")}
                value={item.limit}
                min={1}
                onchange={(limit) => change(item, { limit: Math.round(limit) })}
              />
              {item.double ? t("Doppelklicks", "double clicks") : t("Klicks", "clicks")}
            {/if}
          </div>
        </div>
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>{t("Noch kein Klicker", "No clicker yet")}</h2>
      <p class="hint">
        {t(
          "Ein Klicker drückt eine Maustaste in dem Abstand, den du einstellst.",
          "A clicker presses a mouse button at the interval you set.",
        )}
      </p>
    </div>
  {/if}
</div>
