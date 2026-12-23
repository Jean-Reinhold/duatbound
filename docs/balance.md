# Balance

We measure how hard the game is. A bot plays whole runs without a screen, walks, dashes,
shops and chooses bonuses. A thousand runs take less than a minute.

```sh
cargo balance --runs 100 --difficulty 0 --skill 0.6
```

This plays 100 runs with each of the ten mummies. `--skill` goes from 0 to 1. It changes how
fast the bot reacts, how exactly it walks and how well it uses its dash.

## The difficulties

Wins of a bot with skill 0.85, in 1,000 runs for each difficulty:

| Difficulty | Wins | Lost health that it healed |
| --- | ---: | ---: |
| Normal | 56% | 51% |
| Hard | 42% | 51% |
| Very hard | 28% | 48% |
| Brutal | 25% | 47% |
| Nightmare | 8% | 41% |
| Apep | 4% | 36% |

On Normal, skill matters less than the build. The bot wins 44% of its runs with skill 0.4 and
52% with skill 0.6.

The bot is not a person. It sees the whole arena at once and never gets tired, but it does not
plan and it does not learn a boss. Compare its numbers with each other and not with your own.

## Where runs end

Runs that ended in each hour, out of 1,000 on Normal with skill 0.6. The other 517 saw the
dawn.

| Hour | Runs that ended | Seconds to defeat the boss |
| ---: | ---: | ---: |
| 1 | 34 | 23 |
| 2 | 4 | 31 |
| 3 | 19 | 21 |
| 4 | 18 | 22 |
| 5 | 28 | 22 |
| 6 | 62 | 28 |
| 7 | 60 | 26 |
| 8 | 32 | 26 |
| 9 | 54 | 32 |
| 10 | 12 | 29 |
| 11 | 75 | 23 |
| 12 | 85 | 40 |

## Where health comes from

Health healed in one minute, in the same runs:

| Source | Health |
| --- | ---: |
| Linen scraps | 4.5 |
| Regeneration | 1.9 |
| Life steal | 1.4 |
| Critical hits, with the Hunger jar | 1.2 |
| Bread | 0.9 |
| Light of the sun boat | 0.4 |

In the first version, the bot healed 85% of the health it lost and won 89% of its runs.
Standing in a crowd was a plan. Two rounds of changes brought healing down to about half.

## What we want

- Every difficulty is clearly harder than the one before.
- Healing gives back about half of the lost health on Normal, and less above it.
- No mummy wins twice as often as another one.
- No hour ends more than a tenth of all runs.
- A boss falls in 20 to 45 seconds. After 45 seconds it rages.

## What is still off

- Runs with Senet Sticks win far more often than runs with any other weapon.
- Very hard and Brutal are too close to each other.
- Hour 2 and hour 10 are easier than their neighbours.

A change that improves one of these points is welcome. [CONTRIBUTING.md](../CONTRIBUTING.md)
says how to propose it.
