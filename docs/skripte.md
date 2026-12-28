# Skripte

[English](scripts.en.md)

Ein Befehl je Zeile. Groß- und Kleinschreibung ist egal, Einrücken ist freiwillig. Was hinter `//`
steht oder mit `#` beginnt, ist ein Kommentar.

Texte und Namen stehen in Anführungszeichen: `"Name"`. Namen von Bildern und Profilen müssen so
heißen wie in der App.

**Zeiten:** `250ms`, `1.5s`, `2m`. Ohne Einheit sind es Millisekunden. `100-300ms` ist eine zufällige
Zeit dazwischen.

**Stellen:** `x y` in echten Pixeln über alle Monitore. Links vom Hauptmonitor ist x negativ. „Stelle
einfügen“ im Editor trägt die Zahlen ein.

## Maus

| Befehl | Wirkung |
|---|---|
| `click [Taste] [double] [x y]` | Klick, ohne Stelle am Mauszeiger |
| `doubleclick [Taste] [x y]` | Doppelklick |
| `click [Taste] image "Bild" [timeout Zeit]` | Wartet auf das Bild und klickt es an. Ohne `timeout` höchstens 5 s |
| `press Taste`, `release Taste` | Maustaste halten, loslassen |
| `move x y [Zeit]` | Maus bewegen, mit Zeit gleitend |
| `moveby dx dy` | Maus verschieben |
| `scroll up\|down\|left\|right [Anzahl]` | Mausrad drehen |

`Taste` ist `left`, `right`, `middle`, `mouse4` oder `mouse5`. Ohne Angabe gilt `left`.

## Tastatur

| Befehl | Wirkung |
|---|---|
| `key ctrl+c [Zeit]` | Taste oder Kombination drücken, mit Zeit so lange halten |
| `keydown Taste`, `keyup Taste` | Taste halten, loslassen |
| `type "Text"` | Text schreiben |

## Warten und Entscheiden

| Befehl | Wirkung |
|---|---|
| `wait Zeit` | Warten |
| `wait image "Bild" [timeout Zeit]` | Warten, bis das Bild da ist |
| `wait no image "Bild" [timeout Zeit]` | Warten, bis das Bild weg ist |
| `wait [no] pixel x y #ff8800 [tolerance 10] [timeout Zeit]` | Dasselbe mit der Farbe eines Pixels |
| `if [not] image "Bild"` … `else` … `end` | Verzweigen nach Bild |
| `if [not] pixel x y #ff8800 [tolerance 10]` … `end` | Verzweigen nach Farbe |

Ohne `timeout` wartet `wait` ohne Ende. Läuft ein `timeout` ab, bricht das Skript mit einer Meldung ab.

## Wiederholen und Springen

| Befehl | Wirkung |
|---|---|
| `loop [Anzahl]` … `end` | Wiederholen, ohne Anzahl endlos |
| `break` | Innerste Schleife verlassen |
| `label Marke`, `goto Marke` | Zu einer Marke springen |
| `stop` | Skript beenden |

## Andere Profile

| Befehl | Wirkung |
|---|---|
| `run macro "Name"` | Makro einmal abspielen, dann weiter |
| `start clicker\|macro\|script\|afk\|trigger "Name"` | Profil daneben laufen lassen |
| `stop clicker\|macro\|script\|afk\|trigger "Name"` | Dieses Profil beenden |
| `log "Text"` | Zeile ins Protokoll |

## Beispiel

```
# Belohnung abholen, sobald sie erscheint
loop
  wait image "Belohnung"
  click image "Belohnung"
  wait 1-2s
  if image "Schließen"
    click image "Schließen"
  end
  log "Abgeholt"
end
```
