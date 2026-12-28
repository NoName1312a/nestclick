<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { duration, stepText } from "../lib/format";
  import { t } from "../lib/lang.svelte";
  import type { Action, Macro, Step } from "../lib/types";
  import Icon from "./Icon.svelte";
  import MacroRoll from "./MacroRoll.svelte";
  import StepFields from "./StepFields.svelte";

  let { macro }: { macro: Macro } = $props();

  const MAX_UNDO = 60;

  const newSteps: { label: string; action: Action }[] = $derived([
    { label: t("Klick", "Click"), action: { type: "click", button: "left", x: 0, y: 0, hold: 30 } },
    { label: t("Taste", "Key"), action: { type: "key", key: "enter", hold: 30 } },
    { label: t("Taste drücken", "Press key"), action: { type: "keyDown", key: "shift" } },
    { label: t("Taste loslassen", "Release key"), action: { type: "keyUp", key: "shift" } },
    { label: t("Text schreiben", "Type text"), action: { type: "text", text: "" } },
    { label: t("Mausrad", "Wheel"), action: { type: "scroll", dx: 0, dy: -1, x: 0, y: 0 } },
    { label: t("Maus setzen", "Put mouse"), action: { type: "move", x: 0, y: 0 } },
    { label: t("Auf Bild warten", "Wait for image"), action: { type: "waitImage", image: "", timeout: 10_000 } },
    {
      label: t("Bild anklicken", "Click image"),
      action: { type: "clickImage", image: "", button: "left", timeout: 10_000 },
    },
  ]);

  let selected = $state<number | null>(null);
  let undo = $state.raw<Step[][]>([]);
  let redo = $state.raw<Step[][]>([]);
  let list: HTMLOListElement;

  const steps = $derived(macro.steps);
  const imageName = (id: string) => app.data.images.find((i) => i.id === id)?.name ?? t("fehlt", "missing");

  function save() {
    app.save({ kind: "macro", item: macro });
  }

  /** Steps are never changed in place, so the old list can simply be kept for undo. */
  function edit(work: (steps: Step[]) => void) {
    undo = [...undo, macro.steps].slice(-MAX_UNDO);
    redo = [];
    const next = [...macro.steps];
    work(next);
    macro.steps = next;
    save();
  }

  function travel(back: boolean) {
    const target = (back ? undo : redo).at(-1);
    if (!target) return;
    const now = macro.steps;
    if (back) {
      undo = undo.slice(0, -1);
      redo = [...redo, now];
    } else {
      redo = redo.slice(0, -1);
      undo = [...undo, now];
    }
    macro.steps = target;
    if (selected !== null && selected >= target.length) selected = target.length - 1;
    if (target.length === 0) selected = null;
    save();
  }

  function insert(action: Action) {
    const at = selected === null ? steps.length : selected + 1;
    // Starts where the mouse was last, so a new click does not land in a corner of the screen.
    const before = steps.slice(0, at).findLast((step) => "x" in step);
    const place = before && "x" in before ? { x: before.x, y: before.y } : {};
    const images = "image" in action ? { image: app.data.images[0]?.id ?? "" } : {};
    const step = { wait: 100, ...action, ...("x" in action ? place : {}), ...images } as Step;
    edit((list) => list.splice(at, 0, step));
    choose(at);
  }

  function duplicate(at: number) {
    edit((list) => list.splice(at + 1, 0, ...list.slice(at, at + 1)));
    choose(at + 1);
  }

  function remove(at: number) {
    edit((list) => list.splice(at, 1));
    choose(steps.length === 0 ? null : Math.min(at, steps.length - 1));
  }

  function move(at: number, by: -1 | 1) {
    const to = at + by;
    if (to < 0 || to >= steps.length) return;
    edit((list) => list.splice(to, 0, ...list.splice(at, 1)));
    choose(to);
  }

  function choose(at: number | null) {
    selected = at;
    if (at !== null)
      requestAnimationFrame(() => list?.children[at]?.scrollIntoView({ block: "nearest" }));
  }

  function onkeydown(event: KeyboardEvent) {
    if ((event.target as HTMLElement).closest("input, select, textarea")) return;
    const key = event.key.toLowerCase();
    if (event.ctrlKey && key === "z") travel(!event.shiftKey);
    else if (event.ctrlKey && key === "y") travel(false);
    else if (selected === null) return;
    else if (key === "delete") remove(selected);
    else if (event.ctrlKey && key === "d") duplicate(selected);
    else if (event.altKey && key === "arrowup") move(selected, -1);
    else if (event.altKey && key === "arrowdown") move(selected, 1);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window {onkeydown} />

<section>
  {#if steps.length > 0}
    <MacroRoll {steps} {selected} onselect={choose} />
  {/if}

  <div class="row tools">
    <h2>{steps.length} {steps.length === 1 ? t("Schritt", "step") : t("Schritte", "steps")}</h2>
    <select
      class="input"
      aria-label={t("Schritt einfügen", "Insert step")}
      value=""
      onchange={(e) => {
        const chosen = newSteps[Number(e.currentTarget.value)];
        e.currentTarget.value = "";
        if (chosen) insert(chosen.action);
      }}
    >
      <option value="" disabled>{t("Schritt einfügen", "Insert step")}</option>
      {#each newSteps as option, i (option.label)}<option value={i}>{option.label}</option>{/each}
    </select>
    <button
      class="button quiet square"
      title={t("Rückgängig (Strg + Z)", "Undo (Ctrl + Z)")}
      aria-label={t("Rückgängig", "Undo")}
      disabled={undo.length === 0}
      onclick={() => travel(true)}
    >
      <Icon name="undo" />
    </button>
    <button
      class="button quiet square"
      title={t("Wiederherstellen (Strg + Y)", "Redo (Ctrl + Y)")}
      aria-label={t("Wiederherstellen", "Redo")}
      disabled={redo.length === 0}
      onclick={() => travel(false)}
    >
      <Icon name="redo" />
    </button>
  </div>

  <ol bind:this={list}>
    {#each steps as step, at (at)}
      <li class={{ open: selected === at }}>
        <button class="step" aria-expanded={selected === at} onclick={() => choose(selected === at ? null : at)}>
          <span class="wait">{step.wait > 0 ? `+ ${duration(step.wait)}` : ""}</span>
          <span class="text">{stepText(step, imageName)}</span>
        </button>
        {#if selected === at}
          <StepFields
            {step}
            onchange={(changed) => edit((list) => (list[at] = changed))}
          />
          <div class="row actions">
            <button class="button" onclick={() => move(at, -1)} disabled={at === 0}>
              <Icon name="up" /> {t("Früher", "Earlier")}
            </button>
            <button class="button" onclick={() => move(at, 1)} disabled={at === steps.length - 1}>
              <Icon name="down" /> {t("Später", "Later")}
            </button>
            <button class="button" onclick={() => duplicate(at)}><Icon name="copy" /> 
              {t(
                "Verdoppeln",
                "Duplicate",
              )}
            </button>
            <button class="button" onclick={() => remove(at)}><Icon name="trash" /> 
              {t(
                "Entfernen",
                "Remove",
              )}
            </button>
          </div>
        {/if}
      </li>
    {:else}
      <li class="hint none">
        {t(
          "Nimm etwas auf oder füge den ersten Schritt ein.",
          "Record something or insert the first step.",
        )}
      </li>
    {/each}
  </ol>
</section>

<style>
  section {
    display: grid;
    gap: 14px;
    margin-top: 26px;
  }

  .tools h2 {
    margin-right: auto;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Long recordings: only rows in view are laid out. */
  li {
    content-visibility: auto;
    contain-intrinsic-size: auto 32px;
  }

  li.open {
    margin: 4px 0;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--field);
    content-visibility: visible;
  }

  .step {
    display: grid;
    grid-template-columns: 84px minmax(0, 1fr);
    gap: 14px;
    align-items: center;
    width: 100%;
    min-height: 32px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--radius);
    background: none;
    text-align: left;
  }

  .step:hover {
    background: var(--tint);
  }

  .step:focus-visible {
    outline-offset: -2px;
  }

  .wait {
    color: var(--ink-soft);
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .actions {
    padding: 0 14px 14px;
  }

  .none {
    padding: 6px 0;
  }
</style>
