<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import Thumb from "./Thumb.svelte";

  let { value, onchange }: { value: string; onchange: (id: string) => void } = $props();

  const known = $derived(app.data.images.some((image) => image.id === value));
</script>

<div class="row">
  {#if app.data.images.length === 0}
    <span class="hint">{t("Es gibt noch keine Bilder.", "There are no images yet.")}</span>
  {:else}
    {#if known}<Thumb id={value} />{/if}
    <select
      class="input"
      aria-label={t("Bild", "Image")}
      aria-invalid={!known}
      value={known ? value : ""}
      onchange={(e) => onchange(e.currentTarget.value)}
    >
      <option value="" disabled>{t("Bild auswählen", "Choose an image")}</option>
      {#each app.data.images as image (image.id)}
        <option value={image.id}>{image.name}</option>
      {/each}
    </select>
  {/if}
  <button class="button" onclick={() => (app.page = "image")}>{t("Zu den Bildern", "Go to images")}</button>
</div>
