# Scripts

[Deutsch](skripte.md)

One command per line. Upper and lower case do not matter, indenting is optional. Anything after `//` or
starting with `#` is a comment.

Texts and names go in quotation marks: `"Name"`. Names of images and profiles must match the names in
the app.

**Times:** `250ms`, `1.5s`, `2m`. Without a unit they are milliseconds. `100-300ms` is a random time in
between.

**Positions:** `x y` in real pixels across all monitors. Left of the main monitor, x is negative.
"Insert position" in the editor fills in the numbers.

## Mouse

| Command | Effect |
|---|---|
| `click [button] [double] [x y]` | Click, at the cursor if there is no position |
| `doubleclick [button] [x y]` | Double click |
| `click [button] image "Image" [timeout time]` | Waits for the image and clicks it. Without `timeout` for 5 s at most |
| `press button`, `release button` | Hold and release a mouse button |
| `move x y [time]` | Move the mouse, gliding if a time is given |
| `moveby dx dy` | Move the mouse by this many pixels |
| `scroll up\|down\|left\|right [number]` | Turn the wheel |

`button` is `left`, `right`, `middle`, `mouse4` or `mouse5`. The default is `left`.

## Keyboard

| Command | Effect |
|---|---|
| `key ctrl+c [time]` | Press a key or a combination, held for the time if one is given |
| `keydown key`, `keyup key` | Hold and release a key |
| `type "Text"` | Type text |

## Waiting and deciding

| Command | Effect |
|---|---|
| `wait time` | Wait |
| `wait image "Image" [timeout time]` | Wait until the image is there |
| `wait no image "Image" [timeout time]` | Wait until the image is gone |
| `wait [no] pixel x y #ff8800 [tolerance 10] [timeout time]` | The same with the color of a pixel |
| `if [not] image "Image"` … `else` … `end` | Branch on an image |
| `if [not] pixel x y #ff8800 [tolerance 10]` … `end` | Branch on a color |

Without `timeout`, `wait` waits forever. When a `timeout` runs out, the script stops with a message.

## Repeating and jumping

| Command | Effect |
|---|---|
| `loop [number]` … `end` | Repeat, endless without a number |
| `break` | Leave the innermost loop |
| `label name`, `goto name` | Jump to a label |
| `stop` | End the script |

## Other profiles

| Command | Effect |
|---|---|
| `run macro "Name"` | Play a macro once, then carry on |
| `start clicker\|macro\|script\|afk\|trigger "Name"` | Run a profile alongside |
| `stop clicker\|macro\|script\|afk\|trigger "Name"` | End that profile |
| `log "Text"` | Write a line to the log |

## Example

```
# Collect the reward as soon as it appears
loop
  wait image "Reward"
  click image "Reward"
  wait 1-2s
  if image "Close"
    click image "Close"
  end
  log "Collected"
end
```
