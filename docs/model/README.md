# The paths through the game

A player can press a button at any time, close the browser in the middle of a fight, or come
back a week later. This folder describes everything that can happen between two fights as a
formal model in [TLA+](https://lamport.azurewebsites.net/tla/tla.html), and checks what must hold
on every path. A test then takes the same paths in the real game.

| File | Purpose |
| --- | --- |
| [`Duatbound.tla`](Duatbound.tla) | Every page, button and stage of a run, and what the browser stores. Each rule names the function that it stands for |
| [`Duatbound.cfg`](Duatbound.cfg) | The numbers of the game, and the properties to check |
| [`Paths.tla`](Paths.tla), [`Paths.cfg`](Paths.cfg) | Print each step once in every kind of situation |
| [`paths.txt`](paths.txt) | These steps as a tree. `scripts/model.sh` writes it, and the test reads it |

A fight is a single step of the model. How it ends is left open: any number of level-ups and
chests, a light or a heavy heart, or death. So the properties hold for every fight.

## The pages

```mermaid
flowchart TD
  title[Title] -->|Play, for the first time| welcome[Tutorial?]
  title -->|Play| choose[Choose a mummy]
  title --> library[Progress, help, settings]
  title -->|Continue| arena
  title -->|Continue| between
  welcome -->|Show me| yard[Practice yard]
  welcome -->|I know my way| choose
  yard --> ready[You are ready] --> choose
  choose -->|Start| arena[Arena]
  arena <--> pause[Pause]
  arena -->|The boss falls| between[Level-up, chest, judgement, shop]
  between -->|Next hour| arena
  between <--> menu[Menu]
  arena -->|The mummy falls| over[End of the run]
  arena -->|Dawn| over
  over -->|Play again| arena
  over -->|Keep going| between
  over --> choose
  pause --> quit[Leave this run?] --> title
  menu --> title
  over --> title
```

## What holds on every path

| Property | What it says |
| --- | --- |
| `EveryButtonWorks` | A button that is on a page changes something |
| `HomeIsNear` | From everywhere, buttons lead to the title in three presses or fewer |
| `PagesDoNotPileUp` | Two pages lie on top of the game at most, and Back closes one after the other |
| `AllInOrder` | An hour begins when all level-ups, chests and the judgement of the last one are done |
| `NoRunIsLost` | A run that was started waits in the storage or is in the records, also after a reload at any time |
| `ARunCountsOnce` | No run is in the records twice |
| `ADawnStays` | A victory stays a victory, whatever happens afterwards |
| `AgainIsTheSame` | "Play again" starts the mummy that just played |
| `NobodyGoesUnarmed` | Every hour begins with a weapon. Without one, no boss can fall |
| `TheBookGivesOnce` | The Book of Gates gives one level-up for an hour, however often the page is loaded again |
| `TheTutorialTouchesNothing` | The tutorial leaves the stored run and the records alone |

The checker goes through all 17.8 million states of a night with twelve hours, two more after
the dawn, and two runs.

## What the model found

Version 0.1.0 broke four of these properties. `Repaired` in the configuration names the rules
that changed. Leave a name out to see the shortest path to the defect.

| Name | Before | Now |
| --- | --- | --- |
| `gift` | A reload during an hour gave the level-up of the Book of Gates once more, as often as somebody liked | It comes when the hour begins, and not when it begins again |
| `dawn` | A run that won, went on and was given up in the next shop became a defeat in the records | It stays won |
| `unarmed` | The shop bought the last weapon, and the next boss could not fall | The last weapon stays |
| `again` | "Play again" started the mummy that the player had looked at last. If that one was locked, the button did nothing | It starts the same mummy |

## The game follows the model

[`flow/tests.rs`](../../crates/duat-web/src/flow/tests.rs) takes all steps of `paths.txt` in the
real code, more than 1,400 of them, in less than a second. After every step it compares the page,
the run, the stored run and the records with the model. On every page it compares the buttons
too, and a step only counts if the page really has its button.

## Change a rule

1. Change `Duatbound.tla` first.
2. Run `scripts/model.sh`. It needs Java 11 or later and takes about two minutes. If a property
   breaks, it prints the shortest path to the problem.
3. Change the game until `cargo test --package duat-web` passes.

`scripts/model.sh paths` only writes the tree again, in some seconds. CI runs the whole check when
the model changes, and fails when `paths.txt` is out of date.

## Limits

- The model has one open tab. Two tabs that play the same run can both write it down.
- It has two unlocked mummies and one that is locked, and it knows gold and relics only by what
  they change on a path.
- The fight itself is not in it. The [bot](../balance.md) plays that part.
