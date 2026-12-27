# Contributing

Bug reports, ideas, balance changes, drawings and code are all welcome.

## Report a bug

Open an [issue](https://github.com/Jean-Reinhold/duatbound/issues/new/choose). Say what you
did, what you saw and which browser you use. A screenshot helps a lot.

## Change the game

1. Fork the repository and create a branch.
2. Run `trunk serve --open`. The page reloads when you save a file.
3. Make one change per commit.
4. Run the checks below.
5. Open a pull request. Say what changes for the player.

```sh
cargo fmt --all
cargo clippy --workspace --exclude duat-web --all-targets
cargo clippy --package duat-web --target wasm32-unknown-unknown --all-targets
cargo test --workspace
```

CI runs the same commands and treats warnings as errors.

## Change a page or a button

[`docs/model`](docs/model) describes every page, every button and every way through the game.
A test takes all of these ways in the real code.

1. Change `docs/model/Duatbound.tla` first.
2. Run `scripts/model.sh`. It checks the model and writes the new paths. It needs Java 11 or
   later.
3. Change the game until `cargo test --package duat-web` passes.

## Change a number

Mummies, weapons, relics, enemies, hours and difficulties are tables in
[`crates/duat-core/src/content`](crates/duat-core/src/content).

1. Run `cargo balance --runs 100` before the change and keep the output.
2. Change the number.
3. Run the bot again and compare.
4. Run `cargo reference`. A test fails when the reference is out of date.

Put both results into the pull request. The [balance page](docs/balance.md) says which
results we want.

## Add a drawing

Read the [art style](docs/art-style.md) first. Draw it yourself, in SVG, and do not trace or
copy anything. Run `scripts/render-art.sh` to update the pictures in the docs.

## Commit messages

Use a type, a scope and a sentence that says what the change does:

```
feat(web): show the boss of the next hour in the shop
fix(core): keep flying bosses inside the arena
balance(core): make common enemies stronger
```

Types are `feat`, `fix`, `balance`, `refactor`, `style`, `docs`, `test` and `ci`. Scopes are
`core`, `web`, `audio`, `bot` and `art`.

## Be kind

Assume that others mean well. Criticise the work and not the person.
