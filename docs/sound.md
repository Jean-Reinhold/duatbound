# Sound

There is no audio file in this repository. [`duat-audio`](../crates/duat-audio) makes
every sound from numbers when the game starts. It has no dependencies, and its output is
the same on every machine.

## Effects

An effect is a short recipe of a few voices: struck bronze, struck clay, wood, a plucked
string, a breath of filtered noise, falling grains. All recipes are in
[`sfx.rs`](../crates/duat-audio/src/sfx.rs). The browser plays each one a little higher or
lower every time, so that a hundred hits do not sound like one machine.

The same sound cannot start twice within a few hundredths of a second, and a limiter at the
end keeps a hundred hits at once from clipping.

## Music

The score is an original piece for this game: sixteen bars at 100 beats per minute, in the
Hijaz mode on D. It loops, and it has five layers.

| Layer | Instrument | When you hear it |
| --- | --- | --- |
| Drone | A low pad | Always |
| Oud | Plucked strings, the melody | Everywhere, loudest in the shop |
| Frame | Frame drum and small bells | Shop and arena |
| Drums | Low drums | Arena, loudest against a boss |
| Ney | A reed flute | Only against a boss |

The layers always run together. The game only changes how loud each one is, so the music
never has to start again when a boss arrives.

A short echo of a stone chamber lies on top. It is synthesised too.

## Listen to it

```sh
cargo run --release -p duat-audio --example render -- target/sound
```

This writes every effect, every layer and a full mix as WAV files.
