<script lang="ts">
  // Asks for one key of the keyboard, the one that is going to be pressed.
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { keyLabel } from "../lib/format";
  import { t } from "../lib/lang.svelte";

  let {
    value,
    label,
    onchange,
  }: { value: string; label: string; onchange: (key: string) => void } = $props();

  let asking = $state(false);

  async function ask() {
    if (asking) return api.stopAsking();
    asking = true;
    const hotkey = await app.attempt(api.askHotkey);
    asking = false;
    if (!hotkey) return;
    // This is only about the key itself, not about modifiers held with it.
    const key = hotkey.endsWith("+") ? "+" : (hotkey.split("+").at(-1) ?? hotkey);
    if (key.startsWith("mouse"))
      app.notify(
        t(
          "Das ist eine Maustaste. Hier geht nur eine Taste der Tastatur.",
          "This is a mouse button. Only a key on the keyboard works here.",
        ),
        true,
      );
    else onchange(key);
  }
</script>

<button
  class={["button", { asking }]}
  aria-label="{label}: {keyLabel(value)}, {t('ändern', 'change')}"
  onclick={ask}
>
  {asking ? t("Taste drücken", "Press a key") : keyLabel(value)}
</button>

<style>
  button {
    min-width: 110px;
  }

  .asking {
    border-color: var(--run);
    background: var(--run);
    color: var(--on-run);
  }
</style>
