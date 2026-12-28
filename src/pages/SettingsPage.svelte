<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import HotkeyField from "../components/HotkeyField.svelte";
  import UpdateField from "../components/UpdateField.svelte";
  import { api } from "../lib/api";
  import { app } from "../lib/app.svelte";
  import { t } from "../lib/lang.svelte";

  const settings = $derived(app.data.settings);

  async function restart() {
    await app.flush();
    await app.attempt(api.restartAsAdmin);
  }
</script>

<div class="page">
  <h1>{t("Einstellungen", "Settings")}</h1>
  <div class="form">
    <span class="label">{t("Not-Stopp", "Emergency stop")}</span>
    <div class="stack">
      <HotkeyField
        value={settings.panicHotkey}
        owner="panic"
        label={t("Hotkey für Not-Stopp", "Hotkey for emergency stop")}
        onchange={(panicHotkey) => app.saveSettings({ panicHotkey })}
      />
      <p class="hint">
        {t(
          "Beendet sofort alles, was läuft, und lässt gehaltene Tasten los.",
          "Ends everything that is running at once and releases held keys.",
        )}
      </p>
    </div>
    <span class="label">Pause</span>
    <HotkeyField
      value={settings.pauseHotkey}
      owner="pause"
      label={t("Hotkey für Pause", "Hotkey for pause")}
      onchange={(pauseHotkey) => app.saveSettings({ pauseHotkey })}
    />
    <span class="label">{t("Aufnahme", "Recording")}</span>
    <div class="stack">
      <HotkeyField
        value={settings.recordHotkey}
        owner="record"
        label={t("Hotkey für Aufnahme", "Hotkey for recording")}
        onchange={(recordHotkey) => app.saveSettings({ recordHotkey })}
      />
      <p class="hint">
        {t(
          "Startet und beendet die Makro-Aufnahme.",
          "Starts and ends the macro recording.",
        )}
      </p>
    </div>
    <span class="label">{t("Bild aufnehmen", "Capture image")}</span>
    <HotkeyField
      value={settings.captureHotkey}
      owner="capture"
      label={t("Hotkey für Bild aufnehmen", "Hotkey for capturing an image")}
      onchange={(captureHotkey) => app.saveSettings({ captureHotkey })}
    />

    <span class="label">{t("Sprache", "Language")}</span>
    <Choice
      label={t("Sprache", "Language")}
      value={settings.language}
      options={[
        { value: "system", label: t("Wie Windows", "Same as Windows") },
        { value: "de", label: "Deutsch" },
        { value: "en", label: "English" },
      ]}
      onchange={(language) => app.saveSettings({ language })}
    />

    <span class="label">{t("Farben", "Colors")}</span>
    <Choice
      label={t("Farben", "Colors")}
      value={settings.theme}
      options={[
        { value: "dark", label: t("Dunkel", "Dark") },
        { value: "light", label: t("Hell", "Light") },
        { value: "system", label: t("Wie Windows", "Same as Windows") },
      ]}
      onchange={(theme) => app.saveSettings({ theme })}
    />

    <span class="label">{t("Fenster schließen", "Closing the window")}</span>
    <div class="stack">
      <Choice
        label={t("Beim Schließen des Fensters", "When the window is closed")}
        value={settings.closeToTray}
        options={[
          { value: true, label: t("Läuft im Infobereich weiter", "Keeps running in the tray") },
          { value: false, label: t("Beendet Klickwerk", "Quits Klickwerk") },
        ]}
        onchange={(closeToTray) => app.saveSettings({ closeToTray })}
      />
      <p class="hint">
        {t(
          "Im Infobereich neben der Uhr bleiben die Hotkeys aktiv.",
          "In the tray next to the clock, the hotkeys stay active.",
        )}
      </p>
    </div>

    <span class="label">{t("Programmstart", "Starting")}</span>
    <div class="stack">
      <Choice
        label={t("Klickwerk starten", "Start Klickwerk")}
        value={settings.asAdmin}
        options={[
          { value: false, label: "Normal" },
          { value: true, label: t("Als Administrator", "As administrator") },
        ]}
        onchange={(asAdmin) => app.saveSettings({ asAdmin })}
      />
      {#if settings.asAdmin && !app.admin}
        <div class="row">
          <button class="button main" onclick={restart}>
            {t("Jetzt als Administrator neu starten", "Restart as administrator now")}
          </button>
        </div>
      {/if}
      <p class="hint" role="status">
        {#if app.admin && settings.asAdmin}
          {t("Klickwerk läuft gerade als Administrator.", "Klickwerk is running as administrator.")}
        {:else if app.admin}
          {t(
            "Klickwerk läuft als Administrator, bis du es beendest.",
            "Klickwerk runs as administrator until you quit it.",
          )}
        {:else}
          {t(
            "In Programmen mit Administratorrechten kommen Klicks und Hotkeys nur an, wenn auch Klickwerk diese Rechte hat. Windows fragt dann bei jedem Start nach.",
            "In programs with administrator rights, clicks and hotkeys only work if Klickwerk has these rights too. Windows then asks at every start.",
          )}
        {/if}
      </p>
    </div>

    <span class="label">Updates</span>
    <div class="stack">
      <UpdateField />
    </div>

    <span class="label">{t("Gut zu wissen", "Good to know")}</span>
    <div class="stack hint">
      <p>
        {t(
          "Manche Spiele verbieten automatische Klicks und sperren dafür Konten. Klickwerk verbirgt sich nicht vor solchen Prüfungen.",
          "Some games forbid automated clicks and ban accounts for them. Klickwerk does not hide from such checks.",
        )}
      </p>
      <p>
        {t(
          "Spiele im exklusiven Vollbild liefern oft nur ein schwarzes Bild. Randloses Fenster hilft bei der Bildsuche.",
          "Games in exclusive fullscreen often give nothing but a black picture. Borderless window mode helps the image search.",
        )}
      </p>
    </div>
  </div>
</div>

<style>
  .page {
    height: 100%;
    padding: 16px 24px 32px;
    overflow: auto;
  }

  h1 {
    margin-bottom: 26px;
    font-size: 25px;
    font-weight: 600;
    line-height: 34px;
  }
</style>
