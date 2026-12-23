# Art style

Duatbound looks like a painted tomb wall seen by lamplight. All art is drawn
for this game. Do not trace, copy or imitate sprites from another game.

`heroes/ankhu@2.svg`, `foes/scarab@2.svg` and `weapons/khopesh.svg` are the
reference sprites. New art must look like it came from the same hand.

## Rules

- Draw figures in profile, facing right. The eye is frontal, almond-shaped and
  lined with kohl, as in Egyptian painting.
- Use flat fields of colour with two or three tones. Do not use filters,
  blurs or bitmap images. Gradients are allowed only for light and fire.
- Give every shape one contour in ink, `#1a1224`, with round joins. Use a
  width of 4 to 5 in a 128 px frame, and 6 to 7 in a 256 px frame.
- Light comes from the top right. Put the shade tone on the back and the
  underside.
- Make the silhouette clear first. Most foes are 40 to 70 px tall on screen,
  on a dark floor. A detail that disappears at 48 px does not belong there.
- One accent colour for each figure is enough.

## Palette

| Name | Light | Base | Shade |
| --- | --- | --- | --- |
| Linen | `#f3e6c4` | `#dcc797` | `#b0956a` |
| Gold | `#ffe08a` | `#f4b83a` | `#b5741c` |
| Lapis | `#4f7be0` | `#2746a8` | `#152461` |
| Faience | `#7fe3cf` | `#2aa79b` | `#14605f` |
| Carnelian | `#f0785a` | `#c9402f` | `#7d1f22` |
| Sand | `#ecc98a` | `#cf9f62` | `#8a5f35` |
| Granite | `#9a98ad` | `#6d6a80` | `#3f3c52` |
| Venom | `#d3f07a` | `#9bd13b` | `#4f7d1e` |
| Night | `#8a5cb0` | `#4b2a63` | `#2a1640` |
| Metal | `#fff6dc` | `#c9c3cf` | `#8e88a0` |
| Ink | | `#1a1224` | |

## Files

- One SVG for each subject in `assets/sprites/<folder>/<name>.svg`. Names use
  lower case and underscores.
- `<name>@2.svg` has two frames side by side. Each frame is `width / 2` wide.
  Frame 1 of a walker is the other half of its step.
- `width` and `height` set the resolution in the atlas, in pixels. Keep the
  `viewBox` equal to them.
- Keep 4 px free on every side of a frame.
- Walkers stand on the line `y = 116` in a 128 px frame, and `y = 236` in a
  256 px frame. The middle of the body is the middle of the frame.
- Weapons point right. A linen strip holds them at the left end, at half the
  height of the frame.
- Projectiles point right. The game rotates them.
- Use `<defs>` and `<use href="#id">` to share parts between frames. Do not
  use CSS, `<style>`, scripts, text or external references.

## Check your work

Render the file and look at it, large and at game size:

```sh
rsvg-convert -h 384 assets/sprites/foes/scarab@2.svg -o /tmp/large.png
rsvg-convert -h 48 -b '#2a2338' assets/sprites/foes/scarab@2.svg -o /tmp/small.png
```
