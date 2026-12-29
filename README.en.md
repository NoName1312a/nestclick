# NestClick

[Deutsch](README.md)

NestClick takes repetitive clicks and typing off your hands: auto clicker, macro recorder, image
recognition and small scripts in one app for Windows. Free, open source, no account, no ads. NestClick is
part of [GameNest](https://gamenest.cc).

**[Download](https://github.com/NoName1312a/nestclick/releases/latest)**

![Clicker page; the paper roll at the bottom moves with every click](docs/bilder/en/klicker.png)

## What it does

**Clicking**
- Interval from 1 ms to 1 hour, steady or random
- Left, middle or right button, single or double
- At the cursor or at a fixed position, optionally with random spread
- Endless or until a set number of clicks

**Recording and playing macros**
- Records mouse movement, clicks, wheel and keys
- Edit, move, duplicate or delete every step, with undo
- 0.1x to 10x speed, once, several times or endless

![A macro as a punched paper roll and as a list](docs/bilder/en/makro.png)

**Image recognition**
- Capture part of the screen or load a PNG
- Searches all monitors or a chosen area
- Set tolerance and click point, and test right away

![A captured button with click point and search settings](docs/bilder/en/bild.png)

**Triggers**
- When an image appears or a pixel takes on a color, NestClick clicks it or starts a profile

**Scripts**
- Simple commands such as `click`, `wait`, `loop` and `if image`
- Mistakes are shown while you type, a log shows what happened
- [All commands](docs/scripts.en.md)

```
# Collect the reward as soon as it appears
loop
  wait image "Reward"
  click image "Reward"
  wait 1-2s
end
```

![Script editor with command list](docs/bilder/en/skript.png)

**Anti-AFK**
- Presses a key of your choice at the interval you set, from 0.1 seconds to 1 hour
- For games and pages that count you as away after a while without input
- The key goes to the window in front. While that is NestClick itself, it waits

![Anti-AFK with key and interval](docs/bilder/en/anti-afk.png)

**Click test**
- Shows how many clicks per second you manage yourself, in 1, 5, 10, 30 or 60 seconds
- Every click punches a hole into the sheet, so you see whether you click evenly or slow down
- Remembers your best for each duration. If NestClick clicks along, the attempt does not count

![Click test with a result and the punched sheet](docs/bilder/en/klick-test.png)

**Staying in control**
- A hotkey for every profile, mouse buttons included
- The emergency stop ends everything at once and releases held keys
- Keeps running in the tray, dark and light theme
- In English and German, following Windows or your choice in the settings
- Updates at the press of a button: you decide whether to update or stay on your version

## Install

1. [Download `nestclick.exe`](https://github.com/NoName1312a/nestclick/releases/latest) and put it in
   any folder.
2. Start it. There is nothing to install.

The file is not signed, so Windows may show "Windows protected your PC". "More info" and "Run anyway"
take you past it. To be sure, compare the checksum on the download page or
[build the app yourself](#build-it-yourself).

NestClick is tested on Windows 11. Windows 10 from version 2004 on should work but is untested. It needs
Microsoft's WebView2 runtime, which comes with Windows 11.

## Hotkeys

These are the defaults; you can change them in the app:

| Key | Effect |
|---|---|
| F6 | Clicker 1 on and off |
| F7 | Macro recording on and off |
| F9 | Pause |
| F10 | Emergency stop |
| Ctrl + Shift + F8 | Capture an image from the screen |

## Good to know

- **Online games:** many forbid automated clicks and keys, anti-AFK included, and ban accounts for
  them. NestClick does not hide from such checks and never will. Read the rules first.
- **Programs running as administrator** only accept clicks and hotkeys if NestClick runs as
  administrator too. You can set that in the settings under "Starting". Windows then asks at every start.
  Switch it on only if you need it: macros and scripts then have the same rights.
- **Exclusive fullscreen** often gives the image search nothing but a black picture. Borderless window
  mode helps.
- **Passwords** do not belong in a macro. Recorded keys are stored in readable form.

## Your data

Everything stays on your PC, without telemetry. Profiles and images are in `%APPDATA%\cc.gamenest.click`.

Up to version 0.5 the app was called Klickwerk. NestClick takes over its profiles, images and settings at the
first start. The old folder `%APPDATA%\de.klickwerk` stays; you can delete it afterwards.

NestClick only goes online when you press "Check for updates" in the settings. It then asks GitHub for
the newest version. The download starts only if you agree, and the app is replaced only if the checksum
is right. Klickwerk does not find updates under the new name: download NestClick by hand once. The code for
this is in [`update.rs`](src-tauri/src/update.rs).

NestClick reads key presses to notice its hotkeys. It only stores them while you record a macro. You can
check this in [`hooks.rs`](src-tauri/src/hooks.rs).

## Build it yourself

You need [Node.js](https://nodejs.org), [pnpm](https://pnpm.io) and [Rust](https://rustup.rs) with the
Microsoft C++ Build Tools.

```powershell
pnpm install
pnpm tauri build --no-bundle
```

The app ends up in `src-tauri/target/release/nestclick.exe`.

| Command | Purpose |
|---|---|
| `pnpm tauri dev` | Start the app for development |
| `pnpm check` | Check the types |
| `pnpm test` | Tests of the interface |
| `cargo test` in `src-tauri` | Tests of the core |

Both languages stand next to each other in the code: `t("deutsch", "english")`.

## Contributing

Bugs and ideas are welcome as [issues](https://github.com/NoName1312a/nestclick/issues), improvements as
pull requests. Anything that evades anti-cheat or disguises clicks will not be accepted.

## License

[MIT](LICENSE): use, change and share NestClick for free, commercially too. The typefaces Bricolage
Grotesque, Hanken Grotesk and JetBrains Mono are under the SIL Open Font License. All licenses are in
`THIRD-PARTY-LICENSES.txt` next to every download.
