<p align="center">
  <a href="https://jean-reinhold.github.io/duatbound/"><img src="docs/media/banner.webp" alt="Duatbound. Survive the twelve hours of the Egyptian night."></a>
</p>

<p align="center">
  <a href="https://jean-reinhold.github.io/duatbound/"><b>Play in the browser</b></a> ·
  <a href="https://jean-reinhold.github.io/duatbound/trailer.mp4">Trailer</a> ·
  <a href="docs/guide.md">Player's guide</a> ·
  <a href="docs/bosses.md">Bosses</a> ·
  <a href="docs/reference.md">All numbers</a>
</p>

<p align="center">
  <a href="https://github.com/Jean-Reinhold/duatbound/actions/workflows/ci.yml"><img src="https://github.com/Jean-Reinhold/duatbound/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-f4b83a" alt="MIT licence"></a>
  <img src="https://img.shields.io/badge/Rust-2024-c9402f" alt="Rust 2024">
</p>

You are a mummy, the gate has closed behind you, and there are twelve hours until dawn.
Duatbound is an original arena survival game, with its own rules, cast, art and music. It
is written in Rust and runs in the browser, on a computer, a tablet or a phone. There is
nothing to install.

You walk and dash. Your weapons attack on their own. When the clock of an hour runs out,
its boss comes. When the boss falls, you pick bonuses, open chests and visit the ferryman's
shop. Then the next hour begins, and it is worse.

## Six of the twelve bosses

<table>
  <tr>
    <td width="50%"><img src="docs/media/play/hippo.webp" alt="The Red Hippopotamus charges"></td>
    <td width="50%"><img src="docs/media/play/colossus.webp" alt="The Colossus leaps"></td>
  </tr>
  <tr>
    <td width="50%"><b>Hour 2.</b> The Red Hippopotamus charges across the river.</td>
    <td width="50%"><b>Hour 5.</b> The Colossus of Sokar lands where you were.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/play/black-sun.webp" alt="The wheel of the Black Sun"></td>
    <td width="50%"><img src="docs/media/play/khamsin.webp" alt="Khamsin gathers"></td>
  </tr>
  <tr>
    <td width="50%"><b>Hour 6.</b> The Black Sun turns a wheel of flames.</td>
    <td width="50%"><b>Hour 7.</b> Khamsin falls apart and gathers somewhere else.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/play/pit-keeper.webp" alt="The Keeper of the Pits"></td>
    <td width="50%"><img src="docs/media/play/apep.webp" alt="Apep hunts"></td>
  </tr>
  <tr>
    <td width="50%"><b>Hour 11.</b> The Keeper of the Pits throws burning knives.</td>
    <td width="50%"><b>Hour 12.</b> Apep swallows the light and hunts you.</td>
  </tr>
</table>

A bot plays in these recordings. The [trailer](https://jean-reinhold.github.io/duatbound/trailer.mp4) has the music of the
game, and the [boss guide](docs/bosses.md) tells you how to beat all of them.

## What is in it

<table>
  <tr>
    <td align="right"><b>12</b></td>
    <td>hours, each with its own arena, enemies and boss</td>
  </tr>
  <tr>
    <td align="right"><b>10</b></td>
    <td>mummies who play differently. Two are open from the start</td>
  </tr>
  <tr>
    <td align="right"><b>24</b></td>
    <td>weapons of eight gods. Two weapons of the same god give a bonus</td>
  </tr>
  <tr>
    <td align="right"><b>73</b></td>
    <td>relics. The strongest ones are stolen and add Sin</td>
  </tr>
  <tr>
    <td align="right"><b>3</b></td>
    <td>judgements. Too much Sin, and Ammit hunts you</td>
  </tr>
  <tr>
    <td align="right"><b>6</b></td>
    <td>difficulties. A win opens the next one</td>
  </tr>
</table>

![The ten mummies](docs/media/mummies.webp)

The browser keeps your records, your unlocked mummies and your current run. If you close
the page, you continue later. If you never played, the ferryman teaches you in a short
tutorial that ends with a small boss.

<table>
  <tr>
    <td width="50%"><img src="docs/media/choose.webp" alt="Choosing a mummy"></td>
    <td width="50%"><img src="docs/media/level-up.webp" alt="A level-up"></td>
  </tr>
  <tr>
    <td width="50%">Every mummy breaks one rule.</td>
    <td width="50%">A card shows the value before and after.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/shop.webp" alt="The shop"></td>
    <td width="50%"><img src="docs/media/judgement.webp" alt="The judgement"></td>
  </tr>
  <tr>
    <td width="50%">The shop between two hours.</td>
    <td width="50%">After hours 3, 6 and 9, your heart is weighed.</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/media/tutorial.webp" alt="The tutorial"></td>
    <td width="50%"><img src="docs/media/progress.webp" alt="The records"></td>
  </tr>
  <tr>
    <td width="50%">The ferryman teaches you to walk, dash and shop.</td>
    <td width="50%">Records of every mummy and of the last runs.</td>
  </tr>
</table>

On a phone, one thumb walks and the other one taps the round button to dash. A controller works
there too:

![The title, the shop and the arena on a phone](docs/media/phones.webp)

## Controls

| | Keyboard | PS5 controller | Xbox controller | Touch |
| --- | --- | --- | --- | --- |
| Walk | `W` `A` `S` `D` or arrow keys | Left stick | Left stick | Drag a thumb |
| Dash | `Space` or `Shift` | Cross or `R2` | `A` or `RT` | Round button |
| Pause | `P` or `Esc` | Options | Menu | Pause button |
| Mute, full screen | `M`, `F` | | | In the settings |

## How it is made

No game engine, no bitmap images and no audio files.

- **Rules:** [`duat-core`](crates/duat-core) simulates an hour in fixed steps, without a
  clock and without a screen. The same seed and the same inputs always give the same hour.
- **Picture:** [`duat-web`](crates/duat-web) draws with WebGL2 and lights every lamp. The
  drawings are SVG files, packed into one texture when the game is built.
- **Sound:** [`duat-audio`](crates/duat-audio) makes every effect and the whole score from
  numbers when the game starts.
- **Balance:** [`duat-bot`](crates/duat-bot) plays a thousand runs in less than a minute, so
  a change to a number is measured and not guessed.
- **Paths:** [`docs/model`](docs/model) describes every page and every button in TLA+. A
  checker goes through 17.8 million states: no run gets lost, and no button leads nowhere. A
  test then takes the same paths in the real game.

The [architecture page](docs/architecture.md) explains the rest.

## Build it

You need [Rust](https://rustup.rs) and [Trunk](https://trunkrs.dev). The right version of
Rust installs itself.

```sh
git clone https://github.com/Jean-Reinhold/duatbound.git
cd duatbound
cargo install --locked trunk
trunk serve --open
```

| Command | What it does |
| --- | --- |
| `cargo test --workspace` | Runs all tests |
| `cargo balance --runs 100` | Lets the bot play 100 runs with every mummy |
| `cargo reference` | Writes the tables in `docs/reference.md` |
| `scripts/model.sh` | Checks every path through the pages |
| `scripts/render-art.sh` | Renders the drawings for the docs |

## Read more

| Page | For |
| --- | --- |
| [Player's guide](docs/guide.md) | Rules, controls and advice for the first nights |
| [Boss guide](docs/bosses.md) | Every attack of every boss, and what to do |
| [Reference](docs/reference.md) | Every number, generated from the game |
| [Design](docs/design.md) | Where the ideas come from and why the rules are like this |
| [Balance](docs/balance.md) | How hard the game is, measured |
| [Architecture](docs/architecture.md) | The crates, the frame, saving and publishing |
| [Paths](docs/model/README.md) | Every way through the pages, as a model that a machine checks |
| [Sound](docs/sound.md) | How the music works |
| [Art style](docs/art-style.md) | Palette and rules for new drawings |

Ideas, bug reports and drawings are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

Code, art and music are under the [MIT licence](LICENSE). The fonts in
[`assets/fonts`](assets/fonts) are under the SIL Open Font License.
