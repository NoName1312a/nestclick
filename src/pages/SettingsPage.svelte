<script lang="ts">
  import Choice from "../components/Choice.svelte";
  import HotkeyField from "../components/HotkeyField.svelte";
  import { app } from "../lib/app.svelte";

  const settings = $derived(app.data.settings);
</script>

<div class="page">
  <h1>Einstellungen</h1>
  <div class="form">
    <span class="label">Not-Stopp</span>
    <div class="stack">
      <HotkeyField
        value={settings.panicHotkey}
        owner="panic"
        label="Hotkey für Not-Stopp"
        onchange={(panicHotkey) => app.saveSettings({ panicHotkey })}
      />
      <p class="hint">Beendet sofort alles, was läuft, und lässt gehaltene Tasten los.</p>
    </div>
    <span class="label">Pause</span>
    <HotkeyField
      value={settings.pauseHotkey}
      owner="pause"
      label="Hotkey für Pause"
      onchange={(pauseHotkey) => app.saveSettings({ pauseHotkey })}
    />
    <span class="label">Aufnahme</span>
    <div class="stack">
      <HotkeyField
        value={settings.recordHotkey}
        owner="record"
        label="Hotkey für Aufnahme"
        onchange={(recordHotkey) => app.saveSettings({ recordHotkey })}
      />
      <p class="hint">Startet und beendet die Makro-Aufnahme.</p>
    </div>
    <span class="label">Bild aufnehmen</span>
    <HotkeyField
      value={settings.captureHotkey}
      owner="capture"
      label="Hotkey für Bild aufnehmen"
      onchange={(captureHotkey) => app.saveSettings({ captureHotkey })}
    />

    <span class="label">Farben</span>
    <Choice
      label="Farben"
      value={settings.theme}
      options={[
        { value: "system", label: "Wie Windows" },
        { value: "light", label: "Hell" },
        { value: "dark", label: "Dunkel" },
      ]}
      onchange={(theme) => app.saveSettings({ theme })}
    />

    <span class="label">Fenster schließen</span>
    <div class="stack">
      <Choice
        label="Beim Schließen des Fensters"
        value={settings.closeToTray}
        options={[
          { value: true, label: "Läuft im Infobereich weiter" },
          { value: false, label: "Beendet Klickwerk" },
        ]}
        onchange={(closeToTray) => app.saveSettings({ closeToTray })}
      />
      <p class="hint">Im Infobereich neben der Uhr bleiben die Hotkeys aktiv.</p>
    </div>

    <span class="label">Gut zu wissen</span>
    <div class="stack hint">
      <p>
        Programme mit Administratorrechten nehmen Klicks nur an, wenn auch Klickwerk als Administrator
        läuft.
      </p>
      <p>
        Manche Spiele verbieten automatische Klicks und sperren dafür Konten. Klickwerk verbirgt sich
        nicht vor solchen Prüfungen.
      </p>
      <p>
        Spiele im exklusiven Vollbild liefern oft nur ein schwarzes Bild. Randloses Fenster hilft bei
        der Bildsuche.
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
