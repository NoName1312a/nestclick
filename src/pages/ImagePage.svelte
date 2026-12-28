<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import EditorHead from "../components/EditorHead.svelte";
  import Icon from "../components/Icon.svelte";
  import Keys from "../components/Keys.svelte";
  import ListPane from "../components/ListPane.svelte";
  import NumberField from "../components/NumberField.svelte";
  import Thumb, { imageUrl } from "../components/Thumb.svelte";
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { number } from "../lib/format";
  import { t } from "../lib/lang.svelte";
  import type { Picture, TestResult } from "../lib/types";

  const item = $derived(app.current("image"));
  const hotkey = $derived(app.data.settings.captureHotkey);

  let test = $state<{ id: string; result: TestResult } | null>(null);
  let testing = $state(false);
  let files: HTMLInputElement;

  function change(image: Picture, values: Partial<Picture>) {
    Object.assign(image, values);
    test = null;
    app.save({ kind: "image", item: image });
  }

  async function runTest(image: Picture) {
    testing = true;
    await app.flush();
    const result = await app.attempt(() => api.testImage(image.id));
    test = result ? { id: image.id, result } : null;
    testing = false;
  }

  async function load() {
    const file = files.files?.[0];
    files.value = "";
    if (!file) return;
    const url = await new Promise<string>((resolve) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result));
      reader.readAsDataURL(file);
    });
    const png = url.slice(url.indexOf(",") + 1);
    await app.attempt(() => api.importImage(file.name.replace(/\.png$/i, ""), png));
  }

  async function chooseRegion(image: Picture, limited: boolean) {
    if (!limited) return change(image, { region: null });
    // Shown right away and taken back if the user cancels, so the switch never lies.
    image.region ??= { x: 0, y: 0, w: 1, h: 1 };
    if (!(await pickRegion(image))) image.region = null;
  }

  async function pickRegion(image: Picture) {
    const region = await app.attempt(api.pickArea);
    if (region) change(image, { region });
    return Boolean(region);
  }

  /** Small pictures are enlarged by whole numbers so their pixels stay visible. */
  const zoom = (image: Picture) =>
    Math.max(1, Math.min(8, Math.floor(Math.min(480 / image.width, 220 / image.height))));

  function setClick(image: Picture, event: MouseEvent & { currentTarget: HTMLElement }) {
    const box = event.currentTarget.getBoundingClientRect();
    change(image, {
      click: {
        x: Math.floor(((event.clientX - box.left) / box.width) * image.width),
        y: Math.floor(((event.clientY - box.top) / box.height) * image.height),
      },
    });
  }

  const clickPoint = (image: Picture) =>
    image.click ?? { x: Math.floor(image.width / 2), y: Math.floor(image.height / 2) };

  function describe({ found, score, rect, ms }: TestResult): string {
    if (score !== null && rect) {
      const at = `${rect.x}, ${rect.y}`;
      const match = number(score);
      return found
        ? t(`Gefunden bei ${at} mit ${match} % in ${ms} ms.`, `Found at ${at} with ${match}% in ${ms} ms.`)
        : t(
            `Nicht gefunden. Am ähnlichsten ist die Stelle bei ${at} mit ${match} %.`,
            `Not found. The closest place is at ${at} with ${match}%.`,
          );
    }
    return t("Gerade nicht auf dem Bildschirm zu sehen.", "Not on the screen right now.");
  }
</script>

<div class="split">
  <ListPane kind="image" label={t("Bilder", "Images")}>
    {#snippet actions()}
      <button class="button" onclick={() => app.attempt(api.captureImage)}>
        <Icon name="image" /> {t("Ausschnitt aufnehmen", "Capture part")}
      </button>
      <button class="button" onclick={() => files.click()}><Icon name="plus" /> 
        {t(
          "PNG laden",
          "Load PNG",
        )}
      </button>
      <input bind:this={files} type="file" accept="image/png" hidden onchange={load} />
      {#if hotkey}
        <p class="hint">{t("Aus einem Spiel heraus:", "From inside a game:")} <Keys {hotkey} /></p>
      {/if}
    {/snippet}
    {#snippet thumb(id)}<Thumb {id} />{/snippet}
  </ListPane>

  {#if item}
    {#key item.id}
      {const point = $derived(clickPoint(item))}
      <div class="editor">
        <EditorHead entry={{ kind: "image", item }} />
        <div class="preview">
          <!-- The same point can be set with the number fields below. -->
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div
            class="picture"
            style:width="{item.width * zoom(item)}px"
            style:aspect-ratio="{item.width} / {item.height}"
            onclick={(e) => setClick(item, e)}
          >
            {#await imageUrl(item.id) then url}
              <img src={url} alt={item.name} />
            {:catch error}
              <span class="problem">{error}</span>
            {/await}
            <span
              class="point"
              style:left="{((point.x + 0.5) / item.width) * 100}%"
              style:top="{((point.y + 0.5) / item.height) * 100}%"
            ></span>
          </div>
        </div>

        <div class="form">
          <span class="label">{t("Suche", "Search")}</span>
          <div class="stack">
            <button class="button main" disabled={testing} onclick={() => runTest(item)}>
              {testing ? t("Sucht …", "Searching …") : t("Jetzt suchen", "Search now")}
            </button>
            <p class="hint" role="status">
              {#if test?.id === item.id}
                {describe(test.result)}
              {:else}
                {t(
                  "Zeigt dir, ob und wo das Bild gerade zu sehen ist. Dieses Fenster zählt dabei nicht mit.",
                  "Shows whether and where the image is on the screen right now. This window does not count.",
                )}
              {/if}
            </p>
          </div>

          <span class="label">{t("Klickpunkt", "Click point")}</span>
          <div class="row">
            x <NumberField
              label={t("Klickpunkt x", "Click point x")}
              value={point.x}
              max={item.width - 1}
              width={76}
              onchange={(x) => change(item, { click: { ...point, x } })}
            />
            y <NumberField
              label={t("Klickpunkt y", "Click point y")}
              value={point.y}
              max={item.height - 1}
              width={76}
              onchange={(y) => change(item, { click: { ...point, y } })}
            />
            {#if item.click}
              <button class="button" onclick={() => change(item, { click: null })}>
                {t(
                  "In die Mitte",
                  "Center it",
                )}
              </button>
            {/if}
            <span class="hint">{t("Oder klicke ins Bild.", "Or click in the image.")}</span>
          </div>

          <span class="label">{t("Suchbereich", "Search area")}</span>
          <div class="stack">
            <Choice
              label={t("Suchbereich", "Search area")}
              value={item.region !== null}
              options={[
                { value: false, label: t("Alle Monitore", "All monitors") },
                { value: true, label: t("Ausschnitt", "Part of the screen") },
              ]}
              onchange={(limited) => chooseRegion(item, limited)}
            />
            {#if item.region}
              <div class="row">
                {item.region.w} × {item.region.h}
                {t("Pixel ab", "pixels from")}
                {item.region.x}, {item.region.y}
                <button class="button" onclick={() => pickRegion(item)}>
                  {t(
                    "Neu aufziehen",
                    "Draw again",
                  )}
                </button>
              </div>
            {:else}
              <p class="hint">
                {t(
                  "Ein kleiner Ausschnitt macht die Suche schneller.",
                  "A small area makes the search faster.",
                )}
              </p>
            {/if}
          </div>

          <span class="label">{t("Farbabweichung", "Color difference")}</span>
          <div class="stack">
            <div class="row">
              {t("bis", "up to")} <NumberField
                label={t("Erlaubte Farbabweichung", "Allowed color difference")}
                value={item.tolerance}
                max={120}
                width={76}
                onchange={(tolerance) => change(item, { tolerance: Math.round(tolerance) })}
              /> {t("von 255", "of 255")}
            </div>
            <p class="hint">
              {t(
                "Höher, wenn Licht oder Hintergrund im Bild schwanken.",
                "Higher if the light or background in the image varies.",
              )}
            </p>
          </div>

          <span class="label">{t("Übereinstimmung", "Match")}</span>
          <div class="stack">
            <div class="row">
              {t("mindestens", "at least")} <NumberField
                label={t("Nötige Übereinstimmung in Prozent", "Required match in percent")}
                value={item.minMatch}
                min={50}
                max={100}
                width={76}
                onchange={(minMatch) => change(item, { minMatch })}
              /> %
            </div>
            <p class="hint">
              {t(
                "So viele Bildpunkte müssen passen. Niedriger findet mehr, aber auch Falsches.",
                "This many pixels must fit. Lower finds more, but also wrong places.",
              )}
            </p>
          </div>
        </div>
      </div>
    {/key}
  {:else}
    <div class="empty">
      <h2>{t("Noch kein Bild", "No image yet")}</h2>
      <p class="hint">
        {t(
          "Nimm einen Knopf oder ein Symbol vom Bildschirm auf. Auslöser, Makros und Skripte können dann darauf warten oder es anklicken.",
          "Capture a button or an icon from the screen. Triggers, macros and scripts can then wait for it or click it.",
        )}
      </p>
    </div>
  {/if}
</div>

<style>
  .preview {
    margin-bottom: 26px;
    padding: 16px;
    border-radius: var(--radius);
    background: var(--chassis);
  }

  .picture {
    position: relative;
    max-width: 100%;
    max-height: 260px;
    cursor: crosshair;
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .point {
    position: absolute;
    width: 14px;
    height: 14px;
    margin: -7px 0 0 -7px;
    border: 3px solid var(--run);
    border-radius: 50%;
    box-shadow:
      0 0 0 1px #12262e,
      inset 0 0 0 1px #12262e;
    pointer-events: none;
  }
</style>
