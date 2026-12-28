<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import ImageSelect from "../components/ImageSelect.svelte";
  import ListPane from "../components/ListPane.svelte";
  import NumberField from "../components/NumberField.svelte";
  import TimeField from "../components/TimeField.svelte";
  import { api } from "../lib/api";
  import { app, freeName, newId } from "../lib/app.svelte";
  import { BUTTONS } from "../lib/format";
  import type { Kind, Trigger, Watch } from "../lib/types";

  const TARGETS: { kind: Kind; label: string }[] = [
    { kind: "clicker", label: "Klicker" },
    { kind: "macro", label: "Makros" },
    { kind: "script", label: "Skripte" },
  ];

  const item = $derived(app.current("trigger"));

  function add() {
    const trigger: Trigger = {
      id: newId(),
      name: freeName("Auslöser", app.data.triggers),
      hotkey: null,
      watch: { type: "image", image: app.data.images[0]?.id ?? "" },
      reaction: { type: "click", button: "left" },
      cooldownMs: 1000,
      everyMs: 150,
    };
    app.add({ kind: "trigger", item: trigger });
  }

  function duplicate(trigger: Trigger) {
    const copy = $state.snapshot(trigger) as Trigger;
    app.add({
      kind: "trigger",
      item: { ...copy, id: newId(), hotkey: null, name: `${copy.name} Kopie` },
    });
  }

  function change(trigger: Trigger, values: Partial<Trigger>) {
    Object.assign(trigger, values);
    app.save({ kind: "trigger", item: trigger });
  }

  async function pickPixel(trigger: Trigger) {
    const picked = await app.attempt(api.pickPoint);
    if (!picked) return false;
    const [point, color] = picked;
    const tolerance = trigger.watch.type === "pixel" ? trigger.watch.tolerance : 10;
    change(trigger, { watch: { type: "pixel", ...point, color, tolerance } });
    return true;
  }

  async function chooseWatch(trigger: Trigger, type: Watch["type"]) {
    if (type === "image")
      return change(trigger, { watch: { type, image: app.data.images[0]?.id ?? "" } });
    const before = $state.snapshot(trigger.watch) as Watch;
    trigger.watch = { type, x: 0, y: 0, color: "#000000", tolerance: 10 };
    if (!(await pickPixel(trigger))) trigger.watch = before;
  }

  function chooseReaction(trigger: Trigger, type: Trigger["reaction"]["type"]) {
    if (type === "click") return change(trigger, { reaction: { type, button: "left" } });
    const kind = TARGETS.find((target) => app.list(target.kind).length > 0)?.kind ?? "macro";
    change(trigger, { reaction: { type, kind, id: app.list(kind)[0]?.id ?? "" } });
  }

  function chooseProfile(trigger: Trigger, value: string) {
    const [kind, id] = value.split(" ") as [Kind, string];
    change(trigger, { reaction: { type: "run", kind, id } });
  }
</script>

<div class="split">
  <ListPane kind="trigger" label="Auslöser">
    {#snippet actions()}
      <button class="button" onclick={add}><Icon name="plus" /> Neuer Auslöser</button>
    {/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      <div class="editor">
        <EditorHead
          entry={{ kind: "trigger", item }}
          startLabel="Beobachten"
          onduplicate={() => duplicate(item)}
        />
        <div class="form">
          <span class="label">Wenn</span>
          <div class="stack">
            <Choice
              label="Wenn"
              value={item.watch.type}
              options={[
                { value: "image", label: "ein Bild erscheint" },
                { value: "pixel", label: "ein Pixel eine Farbe hat" },
              ]}
              onchange={(type) => chooseWatch(item, type)}
            />
            {#if item.watch.type === "image"}
              <ImageSelect
                value={item.watch.image}
                onchange={(image) => change(item, { watch: { type: "image", image } })}
              />
            {:else}
              {const watch = $derived(item.watch)}
              <div class="row">
                <span class="swatch" style:background={watch.color}></span>
                {watch.color} bei {watch.x}, {watch.y}
                <button class="button" onclick={() => pickPixel(item)}>
                  <Icon name="target" /> Pixel zeigen
                </button>
              </div>
              <div class="row">
                Farbabweichung bis <NumberField
                  label="Erlaubte Farbabweichung"
                  value={watch.tolerance}
                  max={120}
                  width={76}
                  onchange={(tolerance) =>
                    change(item, { watch: { ...watch, tolerance: Math.round(tolerance) } })}
                /> von 255
              </div>
            {/if}
          </div>

          <span class="label">Dann</span>
          <div class="stack">
            <Choice
              label="Dann"
              value={item.reaction.type}
              options={[
                { value: "click", label: "Stelle anklicken" },
                { value: "run", label: "Profil starten" },
              ]}
              onchange={(type) => chooseReaction(item, type)}
            />
            {#if item.reaction.type === "click"}
              <Choice
                label="Maustaste"
                value={item.reaction.button}
                options={BUTTONS}
                onchange={(button) => change(item, { reaction: { type: "click", button } })}
              />
            {:else}
              {const { kind, id } = $derived(item.reaction)}
              {const known = $derived(app.list(kind).some((profile) => profile.id === id))}
              <select
                class="input"
                aria-label="Profil"
                aria-invalid={!known}
                value={known ? `${kind} ${id}` : ""}
                onchange={(e) => chooseProfile(item, e.currentTarget.value)}
              >
                <option value="" disabled>Profil auswählen</option>
                {#each TARGETS as target (target.kind)}
                  {#if app.list(target.kind).length > 0}
                    <optgroup label={target.label}>
                      {#each app.list(target.kind) as profile (profile.id)}
                        <option value="{target.kind} {profile.id}">{profile.name}</option>
                      {/each}
                    </optgroup>
                  {/if}
                {/each}
              </select>
            {/if}
            <p class="hint">
              Das passiert einmal je Erscheinen. Erst wenn es weg war und wiederkommt, geht es erneut los.
            </p>
          </div>

          <span class="label">Danach ruhen</span>
          <TimeField
            label="Danach ruhen"
            value={item.cooldownMs}
            onchange={(cooldownMs) => change(item, { cooldownMs })}
          />

          <span class="label">Nachsehen alle</span>
          <TimeField
            label="Nachsehen alle"
            value={item.everyMs}
            min={50}
            max={60_000}
            onchange={(everyMs) => change(item, { everyMs })}
          />
        </div>
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>Noch kein Auslöser</h2>
      <p class="hint">
        Ein Auslöser beobachtet den Bildschirm und reagiert, sobald ein Bild oder eine Farbe erscheint.
      </p>
    </div>
  {/if}
</div>

<style>
  .swatch {
    width: 34px;
    height: 34px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
  }
</style>
