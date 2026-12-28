<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";
  import { commands } from "../lib/commands";
  import type { Problem, Script } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { script }: { script: Script } = $props();

  const CHECK_AFTER_MS = 250;

  let area: HTMLTextAreaElement;
  let gutter: HTMLElement;
  let logPane = $state<HTMLElement>();
  let problems = $state<Problem[]>([]);

  const lines = $derived(script.text.split("\n").length);
  const wrong = $derived(new Set(problems.map((problem) => problem.line)));
  const log = $derived(app.logs[script.id] ?? []);

  $effect(() => {
    const { text } = script;
    const timer = setTimeout(async () => {
      const found = await app.attempt(() => api.checkScript(text));
      if (found && text === script.text) problems = found;
    }, CHECK_AFTER_MS);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    void log.length;
    logPane?.scrollTo({ top: logPane.scrollHeight });
  });

  const save = () => app.save({ kind: "script", item: script });

  /** Goes through the browser's own editing, so Ctrl+Z also takes this back. */
  function type(text: string) {
    area.focus();
    document.execCommand("insertText", false, text);
  }

  /** Puts a command on its own line below the cursor's line, indented like it. */
  function insert(code: string) {
    const { value, selectionStart } = area;
    const start = value.lastIndexOf("\n", selectionStart - 1) + 1;
    const next = value.indexOf("\n", selectionStart);
    const end = next < 0 ? value.length : next;
    const line = value.slice(start, end);
    const indent = /^\s*/.exec(line)?.[0] ?? "";
    area.setSelectionRange(end, end);
    type((line.trim() ? `\n${indent}` : "") + code.replaceAll("\n", `\n${indent}`));
  }

  function goTo(line: number) {
    const start = script.text.split("\n").slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
    const end = script.text.indexOf("\n", start);
    area.focus();
    area.setSelectionRange(start, end < 0 ? script.text.length : end);
  }

  async function insertPoint(withColor: boolean) {
    const picked = await app.attempt(api.pickPoint);
    if (!picked) return;
    const [{ x, y }, color] = picked;
    insert(withColor ? `wait pixel ${x} ${y} ${color}` : `click ${x} ${y}`);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Tab" && !event.shiftKey) {
      event.preventDefault();
      type("  ");
    } else if (event.key === "Enter") {
      const before = area.value.slice(0, area.selectionStart);
      const indent = /^[ \t]*/.exec(before.slice(before.lastIndexOf("\n") + 1))?.[0] ?? "";
      if (indent) {
        event.preventDefault();
        type(`\n${indent}`);
      }
    }
  }
</script>

<div class="columns">
  <div class="work">
    <div class="row">
      <button class="button" onclick={() => insertPoint(false)}>
        <Icon name="target" /> {t("Stelle einfügen", "Insert position")}
      </button>
      <button class="button" onclick={() => insertPoint(true)}>
        <Icon name="target" /> {t("Farbe einfügen", "Insert color")}
      </button>
    </div>
    <div class="code">
      <div class="gutter" bind:this={gutter} aria-hidden="true">
        {#each { length: lines } as _, i (i)}
          <span class={{ wrong: wrong.has(i + 1) }}>{i + 1}</span>
        {/each}
      </div>
      <textarea
        bind:this={area}
        bind:value={script.text}
        aria-label={t("Skript", "Script")}
        spellcheck="false"
        autocapitalize="off"
        wrap="off"
        oninput={save}
        onscroll={() => (gutter.scrollTop = area.scrollTop)}
        {onkeydown}
      ></textarea>
    </div>
    <div role="status">
      {#each problems as problem (problem.line + problem.message)}
        <button class="finding problem" onclick={() => goTo(problem.line)}>
          {t("Zeile", "Line")} {problem.line}: {problem.message}
        </button>
      {:else}
        <p class="hint">{t("Keine Fehler.", "No mistakes.")}</p>
      {/each}
    </div>
    <h2>{t("Protokoll", "Log")}</h2>
    <div class="log" bind:this={logPane}>
      {#each log as entry, i (i)}
        <div>
          <span>{entry.line > 0 ? entry.line : ""}</span>{entry.text}
        </div>
      {:else}
        <p class="hint">{t("Hier erscheint, was das Skript tut.", "What the script does shows up here.")}</p>
      {/each}
    </div>
  </div>

  <aside aria-label={t("Befehle", "Commands")}>
    <h2>{t("Befehle", "Commands")}</h2>
    {#each commands() as command (command.code)}
      <button title={t("Einfügen", "Insert")} onclick={() => insert(command.code)}>
        <code>{command.code}</code>
        <span>{command.text}</span>
      </button>
    {/each}
  </aside>
</div>

<style>
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 250px;
    gap: 24px;
  }

  .work {
    display: grid;
    align-content: start;
    gap: 12px;
  }

  .code {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr);
    height: 300px;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--field);
    font: 14px/20px "Cascadia Mono", Consolas, monospace;
  }

  .code:focus-within {
    outline: 2px solid var(--action);
    outline-offset: 1px;
  }

  .gutter {
    padding: 10px 8px 24px 0;
    overflow: hidden;
    color: var(--ink-soft);
    text-align: right;
  }

  .gutter span {
    display: block;
  }

  .gutter .wrong {
    border-radius: 0 3px 3px 0;
    background: var(--stop);
    color: var(--on-stop);
  }

  textarea {
    padding: 10px;
    border: 0;
    outline: 0;
    background: none;
    font: inherit;
    resize: none;
    tab-size: 2;
    user-select: text;
  }

  .finding {
    display: block;
    padding: 2px 0;
    border: 0;
    background: none;
    text-align: left;
  }

  .finding:hover {
    text-decoration: underline;
  }

  .log {
    height: 150px;
    padding: 8px 12px;
    overflow: auto;
    border-radius: var(--radius);
    background: var(--chassis);
    font: 13px/20px "Cascadia Mono", Consolas, monospace;
    user-select: text;
  }

  .log .hint {
    font-family: Bahnschrift, "Segoe UI", sans-serif;
  }

  .log span {
    display: inline-block;
    width: 34px;
    color: var(--ink-soft);
  }

  aside {
    display: grid;
    align-content: start;
    gap: 2px;
  }

  aside h2 {
    margin-bottom: 6px;
  }

  aside button {
    display: grid;
    gap: 1px;
    margin: 0 -8px;
    padding: 5px 8px;
    border: 0;
    border-radius: var(--radius);
    background: none;
    text-align: left;
  }

  aside button:hover {
    background: var(--tint);
  }

  aside code {
    font: 13px/18px "Cascadia Mono", Consolas, monospace;
    white-space: pre;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  aside span {
    color: var(--ink-soft);
    font-size: 13px;
  }

  @media (max-width: 960px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
