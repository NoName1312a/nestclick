<script lang="ts">
  import Deck from "./components/Deck.svelte";
  import HexMark from "./components/HexMark.svelte";
  import Icon from "./components/Icon.svelte";
  import { app, type Page } from "./lib/app.svelte";
  import { lang, t } from "./lib/lang.svelte";
  import { update } from "./lib/update.svelte";
  import AfkPage from "./pages/AfkPage.svelte";
  import ClickerPage from "./pages/ClickerPage.svelte";
  import ClickTestPage from "./pages/ClickTestPage.svelte";
  import ImagePage from "./pages/ImagePage.svelte";
  import MacroPage from "./pages/MacroPage.svelte";
  import ScriptPage from "./pages/ScriptPage.svelte";
  import SettingsPage from "./pages/SettingsPage.svelte";
  import TriggerPage from "./pages/TriggerPage.svelte";

  type Link = { page: Page; label: string };

  const groups: { title: string; links: Link[] }[] = $derived([
    {
      title: "Tools",
      links: [
        { page: "clicker", label: t("Klicker", "Clickers") },
        { page: "macro", label: t("Makros", "Macros") },
        { page: "script", label: t("Skripte", "Scripts") },
        { page: "afk", label: "Anti-AFK" },
        { page: "clicktest", label: t("Klick-Test", "Click test") },
      ],
    },
    {
      title: t("Bildschirm", "Screen"),
      links: [
        { page: "trigger", label: t("Auslöser", "Triggers") },
        { page: "image", label: t("Bilder", "Images") },
      ],
    },
  ]);

  $effect(() => {
    document.documentElement.lang = lang.current;
  });

  $effect(() => {
    const { theme } = app.data.settings;
    if (theme === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = theme;
  });
</script>

{#snippet link({ page, label }: Link)}
  <button aria-current={app.page === page ? "page" : undefined} onclick={() => (app.page = page)}>
    <Icon name={page} />
    {label}
    {#if app.status.jobs.some((job) => job.kind === page)}
      <span class="live" title={t("Läuft", "Running")}></span>
    {/if}
  </button>
{/snippet}

<div class="shell">
  <nav aria-label={t("Bereiche", "Sections")}>
    <p class="mark"><HexMark />NestClick</p>
    {#each groups as { title, links }, i (i)}
      <div class="group" role="group" aria-labelledby="group-{i}">
        <p class="title" id="group-{i}">{title}</p>
        {#each links as item (item.page)}{@render link(item)}{/each}
      </div>
    {/each}
    <div class="group last">
      {@render link({ page: "settings", label: t("Einstellungen", "Settings") })}
    </div>
    <p class="version">Version {update.own}</p>
  </nav>

  <main>
    {#if app.page === "clicker"}
      <ClickerPage />
    {:else if app.page === "macro"}
      <MacroPage />
    {:else if app.page === "image"}
      <ImagePage />
    {:else if app.page === "trigger"}
      <TriggerPage />
    {:else if app.page === "script"}
      <ScriptPage />
    {:else if app.page === "afk"}
      <AfkPage />
    {:else if app.page === "clicktest"}
      <ClickTestPage />
    {:else}
      <SettingsPage />
    {/if}
  </main>

  <Deck />

  <div class="notices" role="alert">
    {#each app.notices as notice (notice.id)}
      <div class={["notice", { error: notice.error }]}>
        <span>{notice.text}</span>
        <button
          class="button quiet square"
          aria-label={t("Meldung schließen", "Close message")}
          onclick={() => app.dismiss(notice.id)}
        >
          <Icon name="close" />
        </button>
      </div>
    {/each}
  </div>
</div>

<style>
  .shell {
    position: relative;
    display: grid;
    grid-template-columns: 172px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100%;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    padding: 16px 10px;
    overflow-y: auto;
    border-right: 1px solid var(--line);
    background: var(--chassis);
  }

  .mark {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px;
    font-family: var(--display);
    font-size: 20px;
    font-weight: 600;
    letter-spacing: -0.035em;
    line-height: 34px;
  }

  .group {
    display: grid;
    gap: 2px;
  }

  .group.last {
    margin-top: auto;
  }

  .title {
    padding: 0 10px 2px;
    color: var(--ink-soft);
    font-size: 13px;
    font-weight: 600;
  }

  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 38px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--radius);
    background: none;
    text-align: left;
  }

  nav button:hover {
    background: var(--tint);
  }

  nav button[aria-current="page"] {
    background: var(--action);
    color: var(--on-action);
  }

  .version {
    padding: 0 10px;
    color: var(--ink-soft);
    font-size: 12px;
  }

  .live {
    width: 16px;
    height: 8px;
    margin-left: auto;
    border-radius: 4px;
    background: var(--run);
  }

  main {
    min-height: 0;
  }

  /* All pages with entries: list on the left, editor on the right. */
  main :global(.split) {
    display: grid;
    grid-template-columns: 232px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    height: 100%;
  }

  main :global(.editor) {
    padding: 16px 24px 32px;
    overflow: auto;
  }

  main :global(.empty) {
    display: grid;
    gap: 6px;
    align-content: center;
    justify-items: start;
    height: 100%;
    padding: 0 40px;
  }

  @media (max-width: 920px) {
    .shell {
      grid-template-columns: 156px minmax(0, 1fr);
    }

    main :global(.split) {
      grid-template-columns: 200px minmax(0, 1fr);
    }
  }

  /* The lowest window still shows every entry without scrolling. */
  @media (max-height: 680px) {
    nav {
      gap: 8px;
      padding-block: 10px;
    }

    nav button {
      min-height: 34px;
    }
  }

  .notices {
    position: absolute;
    right: 16px;
    bottom: 148px;
    display: grid;
    gap: 8px;
    width: min(420px, calc(100% - 32px));
  }

  .notice {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 8px 8px 16px;
    border-radius: var(--radius);
    background: var(--ink);
    color: var(--panel);
  }

  .notice span {
    flex: 1;
    user-select: text;
  }

  .notice.error {
    background: var(--stop);
    color: var(--on-stop);
  }

  .notice .button:hover {
    background: rgb(255 255 255 / 0.18);
  }
</style>
