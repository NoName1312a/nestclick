/** The command list next to the script editor. Clicking one inserts `code`. */
export const COMMANDS: { code: string; text: string }[] = [
  { code: "click", text: "Linksklick am Mauszeiger, auch: click right" },
  { code: "click 800 450", text: "Klick an einer Stelle" },
  { code: "doubleclick", text: "Doppelklick" },
  { code: 'click image "Name"', text: "Wartet bis zu 5 s auf ein Bild und klickt es an" },
  { code: "press left", text: "Maustaste drücken und halten" },
  { code: "release left", text: "Maustaste loslassen" },
  { code: "move 800 450 200ms", text: "Maus bewegen, Zeit ist optional" },
  { code: "moveby 10 0", text: "Maus um so viele Pixel verschieben" },
  { code: "scroll down 3", text: "Mausrad drehen: up, down, left, right" },
  { code: "key ctrl+c", text: "Taste oder Kombination drücken" },
  { code: "keydown shift", text: "Taste halten, bis keyup shift kommt" },
  { code: 'type "Hallo"', text: "Text schreiben" },
  { code: "wait 500ms", text: "Warten, auch: 2s oder zufällig 100-300ms" },
  { code: 'wait image "Name" timeout 10s', text: "Warten, bis das Bild da ist" },
  { code: 'wait no image "Name"', text: "Warten, bis das Bild weg ist" },
  { code: 'if image "Name"\n  click\nelse\n  wait 1s\nend', text: "Je nachdem, ob das Bild da ist" },
  { code: "if pixel 800 450 #ff8800\n  click\nend", text: "Je nach Farbe eines Pixels" },
  { code: "loop 10\n  click\n  wait 100ms\nend", text: "Wiederholen, ohne Zahl endlos" },
  { code: "break", text: "Schleife verlassen" },
  { code: "label start\ngoto start", text: "Zu einer Marke springen" },
  { code: 'run macro "Name"', text: "Makro abspielen und danach weitermachen" },
  { code: 'start clicker "Name"', text: "Profil daneben laufen lassen, Ende mit stop" },
  { code: 'log "Text"', text: "Zeile ins Protokoll schreiben" },
  { code: "stop", text: "Skript beenden" },
];

export const NEW_SCRIPT = `# Fünf Klicks mit kleiner Pause
loop 5
  click
  wait 200-400ms
end
log "Fertig"
`;
