# NestClick

[English](README.en.md)

NestClick nimmt dir wiederkehrende Klicks und Eingaben ab: Auto-Klicker, Makro-Rekorder,
Bilderkennung und kleine Skripte in einer App für Windows. Kostenlos, quelloffen, ohne Konto und ohne
Werbung. NestClick gehört zu [GameNest](https://gamenest.cc).

**[Herunterladen](https://github.com/NoName1312a/nestclick/releases/latest)**

![Klicker-Seite, unten läuft die Rolle mit jedem Klick mit](docs/bilder/klicker.png)

## Was es kann

**Klicken**
- Abstand von 1 ms bis 1 Stunde, gleichmäßig oder zufällig
- Linke, mittlere oder rechte Taste, einfach oder doppelt
- Am Mauszeiger oder an einer festen Stelle, auf Wunsch mit Streuung
- Endlos oder nach einer bestimmten Anzahl Schluss

**Makros aufnehmen und abspielen**
- Nimmt Mausbewegung, Klicks, Mausrad und Tasten auf
- Jeden Schritt ändern, verschieben, verdoppeln oder löschen, mit Rückgängig
- 0,1- bis 10-faches Tempo, einmal, mehrmals oder endlos

![Ein Makro als Rolle mit gestanzten Löchern und als Liste](docs/bilder/makro.png)

**Bilder erkennen**
- Ausschnitt vom Bildschirm aufnehmen oder PNG laden
- Sucht auf allen Monitoren oder in einem festgelegten Bereich
- Erlaubte Abweichung und Klickpunkt einstellen und gleich testen

![Ein aufgenommener Knopf mit Klickpunkt und Sucheinstellungen](docs/bilder/bild.png)

**Auslöser**
- Erscheint ein Bild oder nimmt ein Pixel eine Farbe an, klickt NestClick dorthin oder startet ein Profil

**Skripte**
- Einfache Befehle wie `click`, `wait`, `loop` und `if image`
- Fehler werden beim Tippen angezeigt, ein Protokoll zeigt den Ablauf
- [Alle Befehle](docs/skripte.md)

```
# Belohnung abholen, sobald sie erscheint
loop
  wait image "Belohnung"
  click image "Belohnung"
  wait 1-2s
end
```

![Skript-Editor mit Befehlsliste](docs/bilder/skript.png)

**Anti-AFK**
- Drückt eine Taste deiner Wahl in dem Abstand, den du einstellst, von 0,1 Sekunden bis 1 Stunde
- Für Spiele und Seiten, die dich nach einer Weile ohne Eingabe als abwesend zählen
- Die Taste geht an das Fenster, das vorn ist. Solange das NestClick selbst ist, wartet es

![Anti-AFK mit Taste und Abstand](docs/bilder/anti-afk.png)

**Klick-Test**
- Zeigt, wie viele Klicks pro Sekunde du selbst schaffst, in 1, 5, 10, 30 oder 60 Sekunden
- Jeder Klick stanzt ein Loch ins Blatt. So siehst du, ob du gleichmäßig klickst oder langsamer wirst
- Merkt sich deinen Bestwert für jede Dauer. Klickt NestClick selbst mit, zählt der Versuch nicht

![Klick-Test mit Ergebnis und gestanztem Blatt](docs/bilder/klick-test.png)

**Alles im Griff**
- Eigene Hotkeys für jedes Profil, auch auf Maustasten
- Not-Stopp beendet sofort alles und lässt gehaltene Tasten los
- Läuft im Infobereich weiter, dunkles und helles Design
- Auf Deutsch und Englisch, passend zu Windows oder nach deiner Wahl in den Einstellungen
- Updates auf Knopfdruck: Du entscheidest, ob du aktualisierst oder bei deiner Version bleibst

## Installieren

1. [`nestclick.exe` herunterladen](https://github.com/NoName1312a/nestclick/releases/latest) und in
   einen Ordner deiner Wahl legen.
2. Starten. Eine Installation ist nicht nötig.

Die Datei ist nicht signiert. Windows kann deshalb „Der Computer wurde durch Windows geschützt“ melden.
Über „Weitere Informationen“ und „Trotzdem ausführen“ geht es weiter. Wer sichergehen will, vergleicht
die Prüfsumme auf der Download-Seite oder [baut die App selbst](#selbst-bauen).

Getestet ist NestClick unter Windows 11. Unter Windows 10 ab Version 2004 sollte es laufen, das ist aber
ungeprüft. Nötig ist die WebView2-Laufzeit von Microsoft, die bei Windows 11 dabei ist.

## Hotkeys

So sind sie am Anfang belegt, ändern kannst du sie in der App:

| Taste | Wirkung |
|---|---|
| F6 | Klicker 1 an und aus |
| F7 | Makro-Aufnahme an und aus |
| F9 | Pause |
| F10 | Not-Stopp |
| Strg + Umschalt + F8 | Bild vom Bildschirm aufnehmen |

## Gut zu wissen

- **Online-Spiele:** Viele verbieten automatische Klicks und Tasten, auch Anti-AFK, und sperren dafür
  Konten. NestClick verbirgt sich nicht vor solchen Prüfungen, und das bleibt so. Schau vorher in die
  Regeln.
- **Programme mit Administratorrechten** nehmen Klicks und Hotkeys nur an, wenn auch NestClick als
  Administrator läuft. Das stellst du in den Einstellungen unter „Programmstart“ ein. Windows fragt dann
  bei jedem Start nach. Schalte es nur ein, wenn du es brauchst: Makros und Skripte haben dann dieselben
  Rechte.
- **Exklusives Vollbild** liefert der Bildsuche oft nur ein schwarzes Bild. Randloses Fenster hilft.
- **Passwörter** gehören nicht in ein Makro. Aufgenommene Tasten werden lesbar gespeichert.

## Deine Daten

Alles bleibt auf deinem PC, ohne Telemetrie. Profile und Bilder liegen in `%APPDATA%\cc.gamenest.click`.

Bis Version 0.5 hieß die App Klickwerk. Beim ersten Start übernimmt NestClick deren Profile, Bilder und
Einstellungen. Der alte Ordner `%APPDATA%\de.klickwerk` bleibt liegen, du kannst ihn danach löschen.

Ins Internet geht NestClick nur, wenn du in den Einstellungen auf „Nach Updates suchen“ drückst. Dann
fragt es bei GitHub nach der neuesten Version. Heruntergeladen wird sie erst, wenn du zustimmst, und
ersetzt wird die App nur, wenn die Prüfsumme stimmt. Klickwerk findet Updates unter dem neuen Namen nicht:
Lade NestClick einmal von Hand herunter. Der Code dafür steht in
[`update.rs`](src-tauri/src/update.rs).

Für die Hotkeys liest NestClick Tastendrücke mit. Gespeichert werden sie nur, während du ein Makro
aufnimmst. Nachlesen kannst du das in [`hooks.rs`](src-tauri/src/hooks.rs).

## Selbst bauen

Nötig sind [Node.js](https://nodejs.org), [pnpm](https://pnpm.io) und
[Rust](https://rustup.rs) mit den Microsoft C++ Build Tools.

```powershell
pnpm install
pnpm tauri build --no-bundle
```

Die App liegt danach in `src-tauri/target/release/nestclick.exe`.

| Befehl | Zweck |
|---|---|
| `pnpm tauri dev` | App zum Entwickeln starten |
| `pnpm check` | Typen prüfen |
| `pnpm test` | Tests der Oberfläche |
| `cargo test` in `src-tauri` | Tests des Kerns |

Mit der Umgebungsvariable `NESTCLICK_DATA` nimmt die App einen anderen Datenordner, zum Beispiel zum
Ausprobieren. Beide Sprachen stehen im Code nebeneinander: `t("deutsch", "english")`. Aufbau und
Entscheidungen stehen im [Entwurf](docs/entwurf.md).

## Mitmachen

Fehler und Wünsche gern als [Issue](https://github.com/NoName1312a/nestclick/issues), Verbesserungen
als Pull Request. Nicht aufgenommen wird alles, was Anti-Cheat umgeht oder Klicks tarnt.

## Lizenz

[MIT](LICENSE): Du darfst NestClick kostenlos nutzen, ändern und weitergeben, auch kommerziell. Die
Schriften Bricolage Grotesque, Hanken Grotesk und JetBrains Mono stehen unter der SIL Open Font License. Die
Lizenzen aller Bausteine liegen als `THIRD-PARTY-LICENSES.txt` neben jedem Download.
