# NestClick: Entwurf

Stand: 29.12.2026

## Wofür

Eine eigene Windows-App für automatische Klicks, aufgezeichnete Makros, Bilderkennung und kleine
Skripte. Sie ist kostenlos und quelloffen. Alles bleibt auf dem PC: kein Konto, keine
Telemetrie, und ins Netz geht die App nur auf Knopfdruck für Updates.

Anregung war die öffentliche Funktionsliste von „AutoClick Pro“ auf Steam. Name, Oberfläche und Code
sind eigenständig.

## Umfang von 0.1

- **Klicker:** 1 ms bis 1 Stunde oder zufälliger Abstand, linke/rechte/mittlere Taste, einfach oder
  doppelt, am Cursor oder an fester Position mit Streuung, Klicklimit.
- **Makros:** Maus, Scrollen und Tasten aufnehmen, Schritte bearbeiten, 0,1- bis 10-faches Tempo,
  einmal, mehrmals oder endlos.
- **Bilder:** Ausschnitt vom eingefrorenen Bildschirm aufnehmen oder PNG laden; Toleranz,
  Mindestübereinstimmung, Suchbereich, Klickpunkt und Test.
- **Auslöser:** Wenn ein Bild erscheint oder ein Pixel eine Farbe annimmt: anklicken oder Profil starten.
- **Skripte:** siehe [skripte.md](skripte.md).
- **Bedienung:** Hotkey (Taste oder Maustaste) je Profil, dazu Aufnahme, Pause, Bild aufnehmen und
  Not-Stopp; Tray.

Seit 0.2 gibt es die App auch auf Englisch, seit 0.3 mit Updates auf Knopfdruck. 0.5 brachte
Anti-AFK und eine Navigation in Gruppen: Tools, Bildschirm und die Einstellungen. Mit 0.6 wurde aus
Klickwerk NestClick, ein Teil von GameNest: neuer Name, Sechseck-Logo und die GameNest-Schriften.
0.7 brachte den Klick-Test für das eigene Klicktempo.

Später: Controller, App-Profile, Textkürzel, Linux/SteamOS, Installer mit Signatur, weitere Sprachen.

## Nicht vorgesehen

Anti-Cheat umgehen. Simulierte Eingaben sind als solche erkennbar, und das bleibt so.

## Ansätze

| Ansatz | Für | Gegen |
|---|---|---|
| **Tauri + Rust + Svelte (gewählt)** | genaue Zeiten, direkter Zugriff auf Windows, kleine App | Windows-Aufrufe von Hand |
| Python | schnell geschrieben | große, träge App, ungenaue Zeiten |
| Electron | viel fertige Oberfläche | groß, Eingaben und Hooks brauchen trotzdem native Module |

## Aufbau

| Datei (`src-tauri/src`) | Aufgabe |
|---|---|
| `model.rs` | Gespeicherte Daten |
| `store.rs` | Laden und Speichern (`%APPDATA%\cc.gamenest.click`) |
| `lang.rs` | Deutsch oder Englisch (Oberfläche: `src/lib/lang.svelte.ts`) |
| `keys.rs` | Tastennamen und Hotkeys |
| `input.rs` | Eingaben senden |
| `hooks.rs` | Tastatur und Maus mitlesen: Hotkeys, Aufnahme |
| `recorder.rs` | Rohereignisse zu Makroschritten zusammenfassen |
| `run.rs` | Genaues Warten, Pause, Stopp, gehaltene Tasten |
| `clicker.rs`, `playback.rs`, `script.rs`, `afk.rs`, `trigger.rs` | Die fünf Arten von Läufen |
| `core.rs` | Läufe starten und stoppen, Aufnahme, Bildsuche, Status melden |
| `screen.rs` | Bildschirm lesen, Bild suchen |
| `overlay.rs` | Bereich, Punkt oder Farbe auf dem eingefrorenen Bildschirm wählen |
| `admin.rs` | Start als Administrator und die Übergabe an den Prozess mit den Rechten |
| `update.rs` | Neue Version bei GitHub finden und die eigene Datei austauschen |

Entscheidungen:

- Beide Sprachen stehen an jeder Stelle nebeneinander: `t("deutsch", "english")`. So fehlt nie eine
  Übersetzung, und man sieht beim Lesen, was dort steht. Skriptbefehle sind in beiden Sprachen gleich.
- Rot zeigt, was ausgewählt ist, Gelb, was gerade läuft. Der Startknopf ist weiß, damit der Not-Stopp
  der einzige große rote Knopf bleibt.
- Als Administrator startet NestClick nur, wenn es so eingestellt ist, und immer mit der Nachfrage von
  Windows. Eine Aufgabe in der Aufgabenplanung käme ohne aus, gäbe die Rechte aber jedem Programm, das
  die `nestclick.exe` austauscht. Wer ablehnt, bekommt NestClick mit normalen Rechten.
- Anti-AFK drückt eine Taste in festem Abstand und tut nicht so, als wäre es ein Mensch. Solange das
  eigene Fenster vorn ist, wartet es: Dort würde die Leertaste den Stoppknopf drücken.
- Der Klick-Test misst im Fenster (`src/lib/clicktest.svelte.ts`), denn dort kommen nur Klicks auf das
  Feld an. Es zählt, wann ein Klick im Fenster ankam, nicht wann er verarbeitet wird. Der erste Klick
  startet die Zeit und zählt mit. Nach dem Ende klicken die meisten noch weiter: Erst nach einer halben
  Sekunde Pause beginnt ein neuer Versuch.
- Ein Bestwert ist die eigene Leistung. Hat NestClick während des Tests selbst geklickt, zählt er nicht.
- Ein neuer Eintrag beginnt mit seinem Namen: Der Vorschlag ist markiert, Tippen ersetzt ihn.
- Ein Update holt die `nestclick.exe` der neuesten Veröffentlichung. Windows überschreibt kein laufendes
  Programm, lässt es aber umbenennen: Die alte Datei heißt kurz `nestclick.old.exe` und verschwindet
  beim nächsten Start. Jede Veröffentlichung braucht deshalb eine Datei namens `nestclick.exe` und eine
  Marke wie `v0.3.0`.
- Die Daten aus der Zeit als Klickwerk werden beim ersten Start kopiert, nicht verschoben: Geht dabei
  etwas schief, fehlt nichts. Ab dann zählt nur noch der neue Ordner.
- Liegt die Datei in einem Ordner namens `cc.gamenest.studio`, hat sie der GameNest-Launcher installiert.
  Dann bietet NestClick selbst keine Updates an, denn zwei Stellen dürfen nicht dieselbe Datei tauschen.
- Koordinaten sind echte Pixel des gesamten Desktops. Monitore links vom Hauptmonitor haben negative Werte.
- Jeder Lauf ist ein eigener Thread. Er merkt sich, was er gedrückt hält, und lässt es bei Stopp,
  Pause und Fehler los.
- Eigene Eingaben tragen eine Markierung. Hotkeys und Aufnahme ignorieren sie.
- Während einer Bildsuche ist das eigene Fenster für die Bildschirmaufnahme unsichtbar. Sonst fände
  die Suche die Vorschaubilder der App.
- Nach dem Start der App läuft nichts von allein.

## Gestaltung

Bild: die Notenrolle eines mechanischen Klaviers. Ein Makro ist eine Rolle mit gestanzten Löchern, und
unten im Fenster läuft die Rolle live mit. Im Klick-Test stanzt man selbst: eine Zeile je Sekunde.

Logo und Schriften kommen von GameNest: das Sechseck, hier rot und mit Mauszeiger, dazu Bricolage
Grotesque für Überschriften, Hanken Grotesk für Text und JetBrains Mono für Skripte. Schwarz und Rot
bleiben die eigenen Farben von NestClick.
