import { t } from "./lang.svelte";

/** The command list next to the script editor. Clicking one inserts `code`. */
export const commands = (): { code: string; text: string }[] => [
  { code: "click", text: t("Linksklick am Mauszeiger, auch: click right", "Left click at the cursor, also: click right") },
  { code: "click 800 450", text: t("Klick an einer Stelle", "Click at a position") },
  { code: "doubleclick", text: t("Doppelklick", "Double click") },
  { code: 'click image "Name"', text: t("Wartet bis zu 5 s auf ein Bild und klickt es an", "Waits up to 5 s for an image and clicks it") },
  { code: "press left", text: t("Maustaste drücken und halten", "Press and hold a mouse button") },
  { code: "release left", text: t("Maustaste loslassen", "Release a mouse button") },
  { code: "move 800 450 200ms", text: t("Maus bewegen, Zeit ist optional", "Move the mouse, the time is optional") },
  { code: "moveby 10 0", text: t("Maus um so viele Pixel verschieben", "Move the mouse by this many pixels") },
  { code: "scroll down 3", text: t("Mausrad drehen: up, down, left, right", "Turn the wheel: up, down, left, right") },
  { code: "key ctrl+c", text: t("Taste oder Kombination drücken", "Press a key or a combination") },
  { code: "keydown shift", text: t("Taste halten, bis keyup shift kommt", "Hold a key until keyup shift") },
  { code: t('type "Hallo"', 'type "Hello"'), text: t("Text schreiben", "Type text") },
  { code: "wait 500ms", text: t("Warten, auch: 2s oder zufällig 100-300ms", "Wait, also: 2s or random 100-300ms") },
  { code: 'wait image "Name" timeout 10s', text: t("Warten, bis das Bild da ist", "Wait until the image is there") },
  { code: 'wait no image "Name"', text: t("Warten, bis das Bild weg ist", "Wait until the image is gone") },
  { code: 'if image "Name"\n  click\nelse\n  wait 1s\nend', text: t("Je nachdem, ob das Bild da ist", "Depends on whether the image is there") },
  { code: "if pixel 800 450 #ff8800\n  click\nend", text: t("Je nach Farbe eines Pixels", "Depends on the color of a pixel") },
  { code: "loop 10\n  click\n  wait 100ms\nend", text: t("Wiederholen, ohne Zahl endlos", "Repeat, endless without a number") },
  { code: "break", text: t("Schleife verlassen", "Leave the loop") },
  { code: "label start\ngoto start", text: t("Zu einer Marke springen", "Jump to a label") },
  { code: 'run macro "Name"', text: t("Makro abspielen und danach weitermachen", "Play a macro, then carry on") },
  { code: 'start clicker "Name"', text: t("Profil daneben laufen lassen, Ende mit stop", "Run a profile alongside, end it with stop") },
  { code: 'log "Text"', text: t("Zeile ins Protokoll schreiben", "Write a line to the log") },
  { code: "stop", text: t("Skript beenden", "End the script") },
];

export const newScript = () => `# ${t("Fünf Klicks mit kleiner Pause", "Five clicks with a short break")}
loop 5
  click
  wait 200-400ms
end
log "${t("Fertig", "Done")}"
`;
