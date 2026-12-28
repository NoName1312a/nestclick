<script lang="ts">
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import KeyField from "../components/KeyField.svelte";
  import ListPane from "../components/ListPane.svelte";
  import TimeField from "../components/TimeField.svelte";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import type { Afk } from "../lib/types";

  const item = $derived(app.current("afk"));

  function add() {
    const afk: Afk = {
      id: newId(),
      name: freeName("Anti-AFK", app.data.afks),
      hotkey: null,
      key: "space",
      intervalMs: 60_000,
    };
    app.add({ kind: "afk", item: afk });
  }

  function duplicate(afk: Afk) {
    const copy = $state.snapshot(afk);
    app.add({
      kind: "afk",
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} ${t("Kopie", "copy")}` },
    });
  }

  function change(afk: Afk, values: Partial<Afk>) {
    Object.assign(afk, values);
    app.save({ kind: "afk", item: afk });
  }
</script>

<div class="split">
  <ListPane kind="afk" label="Anti-AFK">
    {#snippet actions()}
      <button class="button" onclick={add}><Icon name="plus" /> {t("Neues Anti-AFK", "New anti-AFK")}</button>
    {/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      <div class="editor">
        <EditorHead entry={{ kind: "afk", item }} onduplicate={() => duplicate(item)} />
        <div class="form">
          <span class="label">{t("Taste", "Key")}</span>
          <div class="stack">
            <KeyField
              label={t("Taste", "Key")}
              value={item.key}
              onchange={(key) => change(item, { key })}
            />
            <p class="hint">
              {t(
                "Für Videos im Browser nimm nicht die Leertaste, sie hält das Video an.",
                "For videos in the browser, do not use the space bar: it pauses the video.",
              )}
            </p>
          </div>

          <span class="label">{t("Drücken alle", "Press every")}</span>
          <div class="stack">
            <TimeField
              label={t("Drücken alle", "Press every")}
              value={item.intervalMs}
              min={100}
              onchange={(intervalMs) => change(item, { intervalMs })}
            />
            <p class="hint">
              {t(
                "Die Taste geht an das Fenster, das vorn ist. Lass also dein Spiel oder den Browser vorn. Solange du hier in Klickwerk bist, wartet es.",
                "The key goes to the window in front, so keep your game or browser there. While you are here in Klickwerk, it waits.",
              )}
            </p>
          </div>
        </div>
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>{t("Noch kein Anti-AFK", "No anti-AFK yet")}</h2>
      <p class="hint">
        {t(
          "Anti-AFK drückt in dem Abstand, den du einstellst, eine Taste. So giltst du in einem Spiel oder auf einer Seite nicht als abwesend.",
          "Anti-AFK presses a key at the interval you set, so a game or a page does not count you as away.",
        )}
      </p>
    </div>
  {/if}
</div>
