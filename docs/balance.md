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
| Normal | 65% | 79% |
| Hard | 50% | 78% |
| Very hard | 36% | 75% |
| Brutal | 34% | 75% |
| Nightmare | 13% | 70% |
| Apep | 9% | 66% |

On Normal, skill matters less than the build. The bot wins 58% of its runs with skill 0.4 and
61% with skill 0.6.

The bot is not a person. It sees the whole arena at once and never gets tired, but it does not
plan and it does not learn a boss. Compare its numbers with each other and not with your own.

## Where runs end

Runs that ended in each hour, out of 1,000 on Normal with skill 0.6. The other 610 saw the
dawn.

| Hour | Runs that ended | Seconds to defeat the boss |
| ---: | ---: | ---: |
| 1 | 22 | 23 |
| 2 | 7 | 31 |
| 3 | 6 | 21 |
| 4 | 6 | 22 |
| 5 | 14 | 23 |
| 6 | 29 | 30 |
| 7 | 31 | 27 |
| 8 | 41 | 28 |
| 9 | 31 | 35 |
| 10 | 23 | 31 |
| 11 | 80 | 24 |
| 12 | 100 | 42 |

## Where health comes from

Health healed in one minute, in the same runs:

| Source | Health |
| --- | ---: |
| Life steal | 8.1 |
| Linen scraps | 6.2 |
| Regeneration | 4.8 |
| Critical hits, with the Hunger jar | 0.6 |
| Bread | 0.5 |
| Light of the sun boat | 0.2 |

In the first version, the bot healed 85% of the health it lost and won 89% of its runs.
Standing in a crowd was a plan. Two rounds of changes brought healing down to about half, and
then it was too hard to recover from a mistake. Now every mummy gets 0.2 health back every
second, and Life steal heals with every hit.

A crowd is still not a plan, because Life steal counts four hits in a second at most. Healing
also costs damage. A bot that takes healing before everything else wins 47% of its runs, and
not 61%.

## What we want

- Every difficulty is clearly harder than the one before.
- Healing gives back about four fifths of the lost health on Normal, and less above it.
- A build that only heals wins less often than a mixed one.
- No mummy wins twice as often as another one.
- No hour ends more than a tenth of all runs.
- A boss falls in 20 to 45 seconds. After 45 seconds it rages.

## What is still off

- Runs with Senet Sticks win far more often than runs with any other weapon.
- Very hard and Brutal are too close to each other.
- Hour 2 and hour 10 are easier than their neighbours.

A change that improves one of these points is welcome. [CONTRIBUTING.md](../CONTRIBUTING.md)
says how to propose it.
