# Architecture

Duatbound is a Cargo workspace with four crates. The rules know nothing about the
browser, so the same code runs in the game, in the tests and in the balance bot.

```mermaid
flowchart LR
  core["duat-core<br>rules and simulation"]
  audio["duat-audio<br>synthesised sound"]
  web["duat-web<br>browser shell"]
  bot["duat-bot<br>balance and reference tables"]
  art["assets/sprites/*.svg"]
  page["GitHub Pages"]

  core --> web
  core --> bot
  audio --> web
  art -->|build.rs packs one atlas| web
  web -->|trunk build| page
```

| Crate | What it does | Depends on the browser |
| --- | --- | --- |
| [`duat-core`](../crates/duat-core) | Content tables, stats, one hour of fighting, the flow of a run, progress | No |
| [`duat-audio`](../crates/duat-audio) | Makes every effect and the music from numbers | No |
| [`duat-bot`](../crates/duat-bot) | Plays whole runs, prints the balance, writes the reference tables | No |
| [`duat-web`](../crates/duat-web) | Draws, listens, plays sound, shows pages, stores progress | Yes |

## The simulation

[`World::step`](../crates/duat-core/src/world/mod.rs) advances one hour by a fixed
step of 1/60 second. It takes an `Input`, which is a direction and a dash, and
nothing else. There is no clock and no global random number in the crate. The same
seed and the same inputs always give the same hour.

Three things follow from that:

- The bot plays a run of twenty minutes in about half a second.
- A bug report with a seed is a test.
- The browser can slow time down for effect without changing the result.

A step fills a list of [`Event`](../crates/duat-core/src/world/event.rs)s, such as
`Struck`, `Hurt` or `BossComes`. The shell turns them into sound, light and text.
The simulation never calls the shell.

[`Run`](../crates/duat-core/src/run.rs) holds everything between two hours. It is a
state machine, and the player moves it with an `Action`:

```mermaid
stateDiagram-v2
  [*] --> Hour
  Hour --> LevelUp: the boss fell
  LevelUp --> Chest
  Chest --> Judgement: after hours 3, 6 and 9
  Judgement --> Market
  Chest --> Market
  Market --> Hour: next hour
  Hour --> Over: the mummy fell, or it is dawn
  Over --> [*]
```

Stages that have nothing to offer are left out.

## The content

Everything that a designer edits is a plain table in
[`crates/duat-core/src/content`](../crates/duat-core/src/content): mummies,
weapons, relics, enemies, hours, jars, difficulties. A table entry has no logic. An
effect that needs code is an enum variant, and the code matches on it.

Every boss has its own file in
[`world/bosses`](../crates/duat-core/src/world/bosses). They share one rhythm:
walk, warn, attack, rest. A file only describes the attacks.

[`docs/reference.md`](reference.md) is generated from the tables. A test fails when
it is out of date.

## Drawing

The art is SVG. The [build script](../crates/duat-web/build.rs) rasterises every
file and packs all of them into one texture. Each file becomes a Rust constant such
as `BOSSES_BLACK_SUN`, so a missing drawing is a compile error and not a hole in the
arena.

One frame has four passes in WebGL2:

1. **Scene:** floor, litter, shapes on the ground, bodies.
2. **Light:** all lamps, added up in a buffer with half floats.
3. **Composite:** scene times light, plus colour grading.
4. **Air:** projectiles, sparks and numbers, which shine on their own.

The simulation runs at 60 steps per second. The renderer blends between the last two
steps, so motion is smooth on a display with 120 Hz. When a device is too slow, the
canvas gets fewer pixels until the frame rate recovers.

## Pages

The menus are HTML, not pixels, so that text stays sharp and screen readers work.
[`maud`](https://maud.lambda.xyz) builds them on the Rust side. A button carries its
command as JSON in `data-do`, and one listener on the page handles all of them.
Arrow keys and gamepads move the focus to the closest button in a direction.

## Saving

Everything is in the local storage of the browser:

| Key | Content | Written |
| --- | --- | --- |
| `duatbound.progress` | Records, unlocks, collection, seen advice | After every hour |
| `duatbound.run` | The current run | At the start and at the end of every hour |
| `duatbound.settings` | Sound and picture | On every change |
| `duatbound.choice` | Last mummy, weapon and difficulty | At the start of a run |

Saves from other versions still load. Unknown relics or mummies are left out, and
missing fields start empty. If the progress cannot be read at all, the game keeps a
copy in `duatbound.unreadable` before it starts a new one. After the first hour, the
game asks the browser not to clear the storage when the disk gets full.

## Building and publishing

[`ci.yml`](../.github/workflows/ci.yml) runs on every push and every pull request:

```mermaid
flowchart LR
  push --> check["Format, lint, test"]
  push --> build["Build the site"]
  check --> deploy["Publish to GitHub Pages"]
  build --> deploy
```

Only `main` is published. All links in the build are relative, so it also works from
any folder of any web server.
