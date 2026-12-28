<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import { update } from "../lib/update.svelte";

  const { own, found, step, percent } = $derived(update);
</script>

{#if app.fromLauncher}
  <p class="hint">
    {t(
      `Du hast Version ${own}. Neue Versionen bekommst du über GameNest Studio.`,
      `You have version ${own}. You get new versions through GameNest Studio.`,
    )}
  </p>
{:else if step === "found" || step === "loading"}
  <p role="status">
    {t(`Version ${found} ist da. Du hast ${own}.`, `Version ${found} is out. You have ${own}.`)}
  </p>
  <div class="row">
    <button class="button main" disabled={step === "loading"} onclick={() => update.install()}>
      {step === "loading"
        ? t(`Lädt … ${percent} %`, `Loading … ${percent}%`)
        : t(`Auf ${found} aktualisieren`, `Update to ${found}`)}
    </button>
    <button class="button" disabled={step === "loading"} onclick={update.stay}>
      {t(`Bei ${own} bleiben`, `Stay on ${own}`)}
    </button>
    <button class="button quiet" onclick={() => app.attempt(api.openDownloadPage)}>
      {t("Was ist neu?", "What is new?")}
    </button>
  </div>
  <p class="hint">
    {t(
      "NestClick beendet alles, was läuft, und startet neu. Deine Profile bleiben erhalten.",
      "NestClick ends everything that is running and restarts. Your profiles stay.",
    )}
  </p>
{:else}
  <button class="button" disabled={step === "searching"} onclick={() => update.search()}>
    {step === "searching" ? t("Sucht …", "Searching …") : t("Nach Updates suchen", "Check for updates")}
  </button>
  <p class="hint" role="status">
    {step === "newest"
      ? t(`${own} ist die neueste Version.`, `${own} is the newest version.`)
      : t(
          `Du hast Version ${own}. NestClick geht nur ins Internet, wenn du hier suchst.`,
          `You have version ${own}. NestClick only goes online when you check here.`,
        )}
  </p>
{/if}
