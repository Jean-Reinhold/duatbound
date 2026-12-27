# Reference

Every number of the game. This file is generated from the tables in
[`crates/duat-core/src/content`](../crates/duat-core/src/content). Do not edit it by hand.
After a change to the tables, run `cargo reference`.

[Stats](#stats) · [Mummies](#mummies) · [Weapons](#weapons) · [Relics](#relics) ·
[Jars](#jars) · [Hours](#hours) · [Bosses](#bosses) · [Enemies](#enemies) ·
[Difficulties](#difficulties)

## Stats

| Stat | What it does |
| --- | --- |
| **Health** | How much damage you can take. |
| **Regeneration** | Health you get back every second. |
| **Armor** | Lowers the damage of every hit. |
| **Dodge** | Chance that a hit misses you. 60% at most. |
| **Speed** | How fast you walk. |
| **Strength** | More damage with Strength weapons. |
| **Magic** | More damage with Magic weapons, fire and poison. |
| **Attack speed** | Every weapon attacks more often. |
| **Critical chance** | Chance that a hit deals double damage. |
| **Range** | Weapons reach farther, and blasts are bigger. |
| **Life steal** | Health you get back with every hit, for up to 4 hits a second. |
| **Luck** | More gold, more chests and better items. |

## Mummies

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Mummy | Special | Compared with others | Slots | Unlock |
| --- | --- | --- | --- | ---: | --- |
| <img src="media/heroes/ankhu.webp" width="64" alt=""> | **Ankhu**<br>First of the Wrapped | Linen scraps give back 35% of the health you lost, instead of 20%. | +4 Health, +3% Speed | 4 | From the start |
| <img src="media/heroes/merit.webp" width="64" alt=""> | **Merit**<br>Lamplighter of the River | The light of the sun boat is 40% wider and helps her twice as much. | +10% Magic, −10% Strength, +10% Luck | 4 | From the start |
| <img src="media/heroes/senbi.webp" width="64" alt=""> | **Senbi**<br>Bull of the Quarry | Melee weapons reach 20% farther and push twice as hard. He cannot use other weapons. | +12 Health, +15% Strength, +3 Armor, −8% Speed | 4 | Reach hour 4. |
| <img src="media/heroes/ipy.webp" width="64" alt=""> | **Ipy**<br>Cat of the Temple | Comes back from death three times in every run, each time with half her health. | −10 Health, +15% Speed, +12% Dodge, +8% Critical chance | 3 | Defeat 600 enemies in total. |
| <img src="media/heroes/nefru.webp" width="64" alt=""> | **Nefru**<br>The Last Scribe | Every level-up also gives 3% Magic. | −35% Strength, −4 Health, +6% Attack speed | 4 | Reach hour 6. |
| <img src="media/heroes/hori.webp" width="64" alt=""> | **Hori**<br>Robber of Tombs | The shop has one more item. Enemies drop 25% more gold. | +15% Luck, +5% Dodge, −5% Strength, starts with 3 Sin | 4 | Hold 200 gold at once. |
| <img src="media/heroes/djau.webp" width="64" alt=""> | **Djau**<br>The Unravelled | Deals 1% more damage for every 1% of health he is missing. He does not regenerate. | +8 Health, +0.2/hit Life steal | 4 | Finish an hour with 5 health or less. |
| <img src="media/heroes/henut.webp" width="64" alt=""> | **Henut**<br>Charmer of Serpents | Every hit poisons. When a poisoned enemy dies, its poison jumps to the next one. | −15% Strength, +5% Magic, +4% Speed | 4 | Defeat Ammit. |
| <img src="media/heroes/kawit.webp" width="64" alt=""> | **Kawit**<br>Of the Two Souls | Every weapon that calls beasts calls one more. Beasts are 30% faster. | −4 Health, +8% Luck, −8% Attack speed | 4 | Reach hour 9. |
| <img src="media/heroes/nameless.webp" width="64" alt=""> | **The Nameless**<br>Struck from Every Wall | Relics are 50% stronger, for good and for bad. Level-ups are half as strong. | −6 Health, −10% Strength, −10% Magic, starts with 2 Sin | 5 | Survive a whole night. |

Starting weapons:

- **Ankhu:** Khopesh, Falcon Bow, Reed Pen, Sky-iron Dagger, Sistrum
- **Merit:** Ember Censer, Sun Disk, Wedjat Eye, Scroll of Breathings
- **Senbi:** Khopesh, Spear of Noon, Crocodile Jaws, Embalmer's Hook
- **Ipy:** Lioness Claws, Ivory Darts, Temple Cats, Sky-iron Dagger
- **Nefru:** Reed Pen, Scroll of Breathings, Storm Sceptre, Vase of the Flood
- **Hori:** Sky-iron Dagger, Senet Sticks, Hunting Stick, Cracked Canopic Jar
- **Djau:** Lioness Claws, Khopesh, Fan of Gales, Nile Harpoon
- **Henut:** Ivory Darts, Sistrum, Jug of Red Beer, Lioness Claws
- **Kawit:** Jackal Whistle, Temple Cats
- **The Nameless:** Hunting Stick, Cracked Canopic Jar, Spear of Noon, Storm Sceptre

## Weapons

A weapon has four ranks. Damage per second counts one target and no stats. Weapons that
hit crowds do more. Every weapon belongs to a god. The second and every further weapon of
the same god adds the bonus of that god.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Weapon | Scales with | Damage, rank I to IV | Damage per second | Range | Price |
| --- | --- | --- | --- | --- | ---: | ---: |
| 𓅃 | **Horus**, the falcon | | Bonus: +6% Range, +4% Critical chance | | | |
| <img src="media/weapons/falcon_bow.webp" width="40" alt=""> | Falcon Bow<br><sub>Shoots one arrow at the nearest enemy.</sub> | Strength | 12 / 18 / 27 / 41 | 14 / 23 / 38 / 65 | 380 | 18 |
| <img src="media/weapons/hunting_stick.webp" width="40" alt=""> | Hunting Stick<br><sub>Flies out, turns, and hits again on the way back.</sub> | Strength | 8 / 12 / 18 / 27 | 12 / 19 / 60 / 103 | 250 | 19 |
| <img src="media/weapons/wedjat_eye.webp" width="40" alt=""> | Wedjat Eye<br><sub>A ray that hits every enemy in a line.</sub> | Magic | 15 / 23 / 35 / 53 | 8 / 13 / 22 / 37 | 330 | 21 |
| 𓃬 | **Sekhmet**, the red lioness | | Bonus: +7% Strength, +0.1/hit Life steal | | | |
| <img src="media/weapons/khopesh.webp" width="40" alt=""> | Khopesh<br><sub>Cuts in a wide arc and pushes enemies back.</sub> | Strength | 13 / 20 / 30 / 45 | 13 / 21 / 35 / 59 | 112 | 18 |
| <img src="media/weapons/lioness_claws.webp" width="40" alt=""> | Lioness Claws<br><sub>Very fast at close range. Every hit heals you a little.</sub> | Strength | 6 / 9 / 13.5 / 20 | 15 / 24 / 39 / 65 | 86 | 19 |
| <img src="media/weapons/red_beer.webp" width="40" alt=""> | Jug of Red Beer<br><sub>Leaves a pool that slows and hurts enemies.</sub> | Magic | 9 / 14 / 21 / 32 | 4 / 7 / 11 / 18 | 320 | 20 |
| 𓇶 | **Ra**, the sun | | Bonus: +8% Magic, +0.2/s Regeneration | | | |
| <img src="media/weapons/sun_disk.webp" width="40" alt=""> | Sun Disk<br><sub>Circles around you and burns what it touches.</sub> | Magic | 8 / 10.5 / 14 / 20 | 6 / 15 / 30 / 43 | 96 | 21 |
| <img src="media/weapons/ember_censer.webp" width="40" alt=""> | Ember Censer<br><sub>Sprays a short cone of fire.</sub> | Magic | 3.5 / 5 / 7.5 / 11 | 30 / 58 / 115 / 224 | 165 | 19 |
| <img src="media/weapons/noon_spear.webp" width="40" alt=""> | Spear of Noon<br><sub>Stabs through a whole line of enemies.</sub> | Strength | 14 / 21 / 32 / 48 | 18 / 29 / 49 / 82 | 165 | 18 |
| 𓅝 | **Thoth**, the ibis | | Bonus: +6% Attack speed, +6% Luck | | | |
| <img src="media/weapons/reed_pen.webp" width="40" alt=""> | Reed Pen<br><sub>Fires quick drops of magic ink.</sub> | Magic | 6 / 9 / 13 / 19 | 15 / 24 / 38 / 62 | 330 | 18 |
| <img src="media/weapons/breath_scroll.webp" width="40" alt=""> | Scroll of Breathings<br><sub>Sends out signs that chase enemies.</sub> | Magic | 7.5 / 9.5 / 12.5 / 16.5 | 16 / 28 / 49 / 84 | 420 | 20 |
| <img src="media/weapons/senet_sticks.webp" width="40" alt=""> | Senet Sticks<br><sub>Throws a random number of sticks.</sub> | Strength | 9.5 / 14 / 21 / 31 | 24 / 46 / 75 / 145 | 270 | 18 |
| 𓃢 | **Anubis**, the jackal | | Bonus: +4% Strength, +4% Magic, +2 Health | | | |
| <img src="media/weapons/embalmers_hook.webp" width="40" alt=""> | Embalmer's Hook<br><sub>Hooks distant enemies and pulls them in.</sub> | Strength | 12 / 18 / 27 / 41 | 11 / 18 / 29 / 49 | 185 | 18 |
| <img src="media/weapons/cracked_canopic.webp" width="40" alt=""> | Cracked Canopic Jar<br><sub>Explodes and throws enemies apart.</sub> | Magic | 19 / 29 / 44 / 66 | 9 / 14 / 23 / 38 | 330 | 21 |
| <img src="media/weapons/jackal_whistle.webp" width="40" alt=""> | Jackal Whistle<br><sub>Calls spirit jackals that hunt for you.</sub> | Magic | 8 / 11 / 15 / 21 | 11 / 32 / 46 / 107 | 340 | 22 |
| 𓆊 | **Sobek**, the crocodile | | Bonus: +5 Health, +2 Armor | | | |
| <img src="media/weapons/nile_harpoon.webp" width="40" alt=""> | Nile Harpoon<br><sub>One heavy throw that goes through a crowd.</sub> | Strength | 22 / 33 / 49 / 72 | 14 / 23 / 36 / 59 | 420 | 21 |
| <img src="media/weapons/crocodile_jaws.webp" width="40" alt=""> | Crocodile Jaws<br><sub>A slow, huge bite right in front of you. It heals you too.</sub> | Strength | 27 / 41 / 62 / 93 | 17 / 27 / 45 / 76 | 100 | 20 |
| <img src="media/weapons/flood_vase.webp" width="40" alt=""> | Vase of the Flood<br><sub>A slow wave that carries enemies away.</sub> | Magic | 10 / 15 / 22 / 33 | 6 / 9 / 15 / 50 | 300 | 20 |
| 𓃩 | **Set**, the storm | | Bonus: +5% Magic, +5% Critical chance | | | |
| <img src="media/weapons/storm_sceptre.webp" width="40" alt=""> | Storm Sceptre<br><sub>Lightning that jumps between enemies.</sub> | Magic | 12 / 17 / 25 / 37 | 9 / 14 / 22 / 37 | 290 | 21 |
| <img src="media/weapons/gale_fan.webp" width="40" alt=""> | Fan of Gales<br><sub>Blows away everything around you.</sub> | Magic | 8 / 12 / 18 / 27 | 5 / 8 / 13 / 23 | 132 | 18 |
| <img src="media/weapons/sky_iron_dagger.webp" width="40" alt=""> | Sky-iron Dagger<br><sub>Quick stabs with many critical hits.</sub> | Strength | 7 / 10.5 / 16 / 24 | 16 / 27 / 45 / 76 | 108 | 19 |
| 𓃠 | **Bastet**, the cat | | Bonus: +4% Dodge, +4% Speed | | | |
| <img src="media/weapons/sistrum.webp" width="40" alt=""> | Sistrum<br><sub>Its rattle hurts and slows everyone near you.</sub> | Magic | 6 / 9 / 13.5 / 20 | 5 / 9 / 14 / 24 | 118 | 18 |
| <img src="media/weapons/temple_cats.webp" width="40" alt=""> | Temple Cats<br><sub>Calls cats that attack for you.</sub> | Strength | 9.5 / 13 / 18 / 25 | 20 / 58 / 86 / 205 | 320 | 21 |
| <img src="media/weapons/ivory_darts.webp" width="40" alt=""> | Ivory Darts<br><sub>Throws a fan of darts.</sub> | Strength | 4.5 / 6.5 / 9.5 / 14 | 18 / 29 / 61 / 126 | 250 | 18 |

## Relics

Prices are those of the first hour. They rise by 14% with every hour. The signs are real
hieroglyphs. If your device has no font for them, look at the shop in the game.

### Common

| | Relic | Effect | Sin | Price |
| --- | --- | --- | ---: | ---: |
| 𓏐 | Barley Loaf | +4 Health |  | 13 |
| 𓏊 | Workman's Beer | +7% Strength, −2% Critical chance |  | 13 |
| 𓋸 | Reed Sandals | +5% Speed |  | 13 |
| 𓊮 | Oil Lamp | +0.4/s Regeneration |  | 12 |
| 𓆛 | Tilapia Charm | +9% Luck |  | 12 |
| 𓄏 | Ox Horn | +5% Strength, +2 Health |  | 14 |
| 𓅭 | Duck Decoy | +4% Dodge |  | 14 |
| 𓁹 | Pot of Kohl | +5% Critical chance |  | 14 |
| 𓏛 | Papyrus Scrap | +8% Magic |  | 13 |
| 𓌗 | Spare Bowstring | +6% Range, +2% Attack speed |  | 13 |
| 𓍊 | Copper Chisel | +6% Attack speed |  | 14 |
| 𓎺 | Bowl of Natron | +2 Armor |  | 14 |
| 𓆤 | Wild Honey | +0.1/hit Life steal, +0.2/s Regeneration |  | 15 |
| 𓌪 | Flint Knife | +6% Strength, +4% Critical chance, −2 Armor |  | 14 |
| 𓆏 | Frog of Heqet | +2 Health, +0.2/s Regeneration |  | 13 |
| 𓃘 | Stubborn Donkey | +5 Health, +1 Armor, −3% Speed |  | 14 |
| 𓋩 | Stolen Ring | +14% Luck | +1 | 10 |
| 𓊬 | Grave Goods | Gives 40 gold right away. | +1 | 8 |
| 𓅨 | Swallow Feather | +3% Speed, +2% Dodge |  | 14 |
| 𓇋 | River Reed | +4% Range, +4% Magic |  | 13 |

### Uncommon

| | Relic | Effect | Sin | Price |
| --- | --- | --- | ---: | ---: |
| 𓆸 | Blue Lotus | +0.3/s Regeneration. A linen scrap also gives 30% Attack speed for 4 seconds. |  | 26 |
| 𓆇 | Egg of the Great Goose | +10 Health |  | 27 |
| 𓃷 | Howling Baboon | +14% Attack speed, −3 Armor |  | 25 |
| 𓅐 | Vulture Collar | +5 Health, +3 Armor |  | 28 |
| 𓃒 | Oxhide Shield | +6 Armor, −4% Speed |  | 26 |
| 𓆓 | Cobra Tooth | +4% Magic. 1 in 4 hits poisons. |  | 28 |
| 𓊸 | Coals in Your Wake | +3% Speed. You leave fire behind you as you walk. |  | 27 |
| 𓃹 | Ears of the Hare | +9% Dodge, +5% Speed, −4 Health |  | 26 |
| 𓄂 | Lion's Tooth | +14% Strength |  | 28 |
| 𓅜 | Ibis Quill | +16% Magic |  | 28 |
| 𓈉 | Handful of Grave Dust | +5% Luck. 1 in 6 killed enemies explodes and hurts the others. |  | 29 |
| 𓋳 | Weaver's Shuttle | +3 Health. Linen scraps come back to you on their own. |  | 26 |
| 𓍝 | Tax Collector's Scales | After every hour, your gold grows by 8%, up to 25. | +1 | 22 |
| 𓌳 | Harvest Sickle | After every hour, you get 10 gold plus 2 for each hour survived. |  | 27 |
| 𓄯 | Bull's Foreleg | +9 Health, +10% Strength | +1 | 24 |
| 𓀭 | Loyal Shabti | A clay servant fights beside you. |  | 30 |
| 𓎿 | Burning Pitch | +7% Magic. Fire burns twice as long. |  | 25 |
| 𓅃 | Falcon's Hood | +9% Critical chance, +5% Range |  | 28 |
| 𓌟 | Barbed Point | +7% Strength, +0.2/hit Life steal |  | 27 |
| 𓍢 | Binding Rope | +4% Range. 1 in 12 hits stops a normal enemy for a second. |  | 28 |

### Rare

| | Relic | Effect | Sin | Price |
| --- | --- | --- | ---: | ---: |
| 𓁷 | Golden Mask | +6 Health. You deal 20% more damage while above 80% health. |  | 48 |
| 𓋾 | Crook and Flail | +16% Strength, +16% Magic | +1 | 46 |
| 𓌀 | Sceptre of Dominion | +8% Magic. Slowed enemies take 30% more damage. |  | 47 |
| 𓆗 | Crown Cobra | +5% Magic. A cobra on your head spits fire every 2 seconds. |  | 46 |
| 𓆣 | Heart Scarab | +5 Health | −3 | 40 |
| 𓍶 | Shen Ring | +16% Attack speed, +10% Range |  | 48 |
| 𓋧 | Menat Necklace | +24% Luck, +7 Health |  | 44 |
| 𓌂 | Sekhem Sceptre | +28% Strength | +1 | 46 |
| 𓅡 | Faithful Ba | +3% Dodge. A spirit bird attacks enemies near you. |  | 48 |
| 𓉶 | Obelisk Shard | +6% Magic. While you stand still, lightning strikes near you. |  | 45 |
| 𓋨 | Merchant's Seal | +6% Luck. Everything in the shop costs 12% less. |  | 42 |
| 𓋖 | Double Crown | One more weapon slot. 6 at most. | +2 | 55 |
| 𓎸 | Storm in a Jug | +2 Armor. When you are hit, a blast of sand hurts and pushes enemies. |  | 44 |
| 𓆙 | Scale of Apep | +10% Magic. Poisoned enemies explode when they die and poison the others. | +2 | 42 |
| 𓇳 | Bronze Mirror | +6% Dodge. When you dodge, six darts of light fly out. |  | 46 |
| 𓈍 | Ball of Khepri | +6% Strength. 1 in 7 killed enemies releases a golden scarab that fights for you. |  | 47 |
| 𓊵 | Incense of Dawn | +0.6/s Regeneration. The sun boat stays 60% longer. |  | 42 |

### Legendary

| | Relic | Effect | Sin | Price |
| --- | --- | --- | ---: | ---: |
| 𓋹 | Unbroken Ankh | +8 Health. When you die, you come back once with 60% health. |  | 88 |
| 𓉿 | Book of Gates | Every new hour gives you a strong random level-up. |  | 86 |
| 𓈌 | Horizon Stone | +10% Attack speed. The light of the sun boat stays on you for the first 12 seconds of every hour. |  | 84 |
| 𓆄 | Feather of Ma'at | +6 Health, +10% Strength, +10% Magic, +8% Attack speed, +3 Armor | −4 | 90 |
| 𓇼 | Fallen Star | +15% Magic. Every 20th kill makes a star fall on your enemies. |  | 88 |
| 𓋔 | Red Crown of Set | +36% Strength, +36% Magic, +15% Attack speed, −12 Health | +3 | 78 |
| 𓋑 | White Crown of Osiris | +26 Health, +8 Armor, +1/s Regeneration, −8% Attack speed |  | 86 |
| 𓍷 | The Unspoken Name | Every weapon you hold goes up one rank. | +2 | 95 |

### Gifts of the gods, only after a judgement

| | Relic | Effect | Sin | Price |
| --- | --- | --- | ---: | ---: |
| 𓅃 | Wings of Horus | +18% Range, +12% Speed, +10% Critical chance |  | — |
| 𓃬 | Thirst of Sekhmet | +28% Strength, +0.3/hit Life steal |  | — |
| 𓇶 | Ember of Ra | +12% Magic. You always have half the effect of the sun boat's light. |  | — |
| 𓅝 | Ledger of Thoth | +10% Luck. One more level-up after every hour. |  | — |
| 𓃢 | Hand of Anubis | +8% Strength, +8% Magic. You deal 25% more damage to bosses and golden enemies. |  | — |
| 𓆊 | Hide of Sobek | +20 Health, +7 Armor |  | — |
| 𓃩 | Tempest of Set | +10% Magic. Every 4 seconds, lightning strikes five enemies. |  | — |
| 𓃠 | Milk of Bastet | +12% Dodge. When you dodge, you heal 1 health. |  | — |

## Jars

Every level-up fills one of the four jars. A jar grants its first power at 3 level-ups
and its second at 7.

| | Jar | Stats | At 3 | At 7 |
| --- | --- | --- | --- | --- |
| 𓀾 | **Body**, guarded by Imsety | Health, Regeneration, Armor | Linen scraps last twice as long and give back 10% more of the lost health. | Once every hour, you survive a deadly hit with 30% health. |
| 𓃷 | **Breath**, guarded by Hapi | Speed, Dodge, Attack speed | After you dodge or pick up a scrap, you are 35% faster for 2 seconds. | Every 9 seconds you get a shield that blocks one hit. |
| 𓃥 | **Hunger**, guarded by Duamutef | Strength, Critical chance, Life steal | Critical hits heal 1 health, at most every 3 seconds. | Normal enemies below 15% health die at once. |
| 𓅃 | **Spirit**, guarded by Qebehsenuef | Magic, Range, Luck | Gold and scraps fly to you from twice as far. | 1 in 8 hits strikes twice. |

## Hours

After hours marked with a feather, the heart is weighed.

| Hour | Name | Countdown | Special | Boss |
| ---: | --- | ---: | --- | --- |
| 1 | **The Western Gate**<br>The sun goes down behind you. The gate closes. | 40 s |  | The Gate Baboon |
| 2 | **The Waters of Wernes**<br>A river without a far bank. | 45 s | Rivers cross the arena. Water slows you and your enemies. | The Red Hippopotamus |
| 3 🪶 | **Water of the Lone Lord**<br>Something with your face waits on the shore. | 50 s |  | The Double |
| 4 | **Rosetau, the Sunken Road**<br>The boat is dragged over sand. Nobody speaks. | 55 s | It is dark. Shades stay invisible until they are close. | The Walking Serpent |
| 5 | **The Cavern of Sokar**<br>The hill breathes. | 55 s |  | Colossus of Sokar |
| 6 🪶 | **Where Two Suns Meet**<br>At the bottom of the night, the sun finds its own body. | 60 s |  | The Black Sun |
| 7 | **The Sandbank**<br>The serpent drank the river here. | 60 s | Strong wind pushes you around. | Khamsin, the Red Wind |
| 8 | **Vaults of the Veiled**<br>Ten doors. She is behind all of them. | 60 s |  | The Veiled Queen |
| 9 🪶 | **The Oarsmen's Rest**<br>Twelve oars, laid down. Nobody to lift them. | 65 s | It is dark. Shades stay invisible until they are close. | The Last Oarsman |
| 10 | **The Blessed Drowned**<br>They float face down and wish you well. | 65 s | Rivers cross the arena. Water slows you and your enemies. | The Smiling Drowned |
| 11 | **Pits of Fire**<br>Here the enemies of the sun burn, and hold no grudge against you in particular. | 70 s | Fire bursts out of the ground. Leave the marked circles. | The Keeper of the Pits |
| 12 | **The Serpent's Spine**<br>Hold until dawn. | 60 s |  | Apep |

## Bosses

Health and damage are those of the hour of the boss on the first difficulty. How each one
fights, and what to do about it, is in the [boss guide](bosses.md).

| Hour | Boss | Health | Damage |
| ---: | --- | ---: | ---: |
| 1 | **The Gate Baboon**<br>It opens the gate at sunset. Nobody asked it to let you in. | 60 | 3 |
| 2 | **The Red Hippopotamus**<br>The river belongs to it. So does everything that stands in it. | 300 | 7 |
| 3 | **The Double**<br>It has your face. It wears it better. | 560 | 9 |
| 4 | **The Walking Serpent**<br>A snake with legs. It had to walk all this way. | 901 | 12 |
| 5 | **Colossus of Sokar**<br>The hill in the cavern stood up. | 1499 | 18 |
| 6 | **The Black Sun**<br>What is left of the sun after the day has used it up. | 950 | 18 |
| 7 | **Khamsin, the Red Wind**<br>It blows for fifty days. This is the last one. | 1651 | 26 |
| 8 | **The Veiled Queen**<br>Every scorpion in the vaults is her child. | 2597 | 55 |
| 9 | **The Last Oarsman**<br>Eleven of them got up and left. He is still rowing. | 2497 | 47 |
| 10 | **The Smiling Drowned**<br>Come in, he says. The water is lovely. | 2106 | 60 |
| 11 | **The Keeper of the Pits**<br>She keeps the fire. She does not keep prisoners. | 7603 | 58 |
| 12 | **Apep**<br>The serpent that swallows the sun every night, and fails every night. | 72020 | 127 |
| 4, 7, 10 | **Ammit**<br>Eater of hearts that weigh too much. | 1531 in hour 4 | 22 in hour 4 |

## Enemies

Health and damage are those of the first hour in which the enemy appears.

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Enemy | First hour | Health | Damage | Speed |
| --- | --- | ---: | ---: | ---: | ---: |
| <img src="media/foes/scarab.webp" width="56" alt=""> | **Tomb Scarab**<br>It rolled the sun once. Now it rolls whatever it finds. | 1 | 9 | 2 | 96 |
| <img src="media/foes/locust.webp" width="56" alt=""> | **Locust**<br>One is a nuisance. There is never one. | 1 | 5 | 1 | 142 |
| <img src="media/foes/asp.webp" width="56" alt=""> | **Asp**<br>It coils before it strikes. Move when it coils. | 2 | 18 | 5 | 84 |
| <img src="media/foes/shabti.webp" width="56" alt=""> | **Broken Shabti**<br>Made to work for the dead. It was never told to stop. | 3 | 60 | 6 | 64 |
| <img src="media/foes/jackal.webp" width="56" alt=""> | **Grave Jackal**<br>Circles until you look at another one. | 6 | 133 | 17 | 150 |
| <img src="media/foes/scorpion.webp" width="56" alt=""> | **Scorpion**<br>Throws its poison from farther than you expect. | 4 | 67 | 8 | 74 |
| <img src="media/foes/ba_bird.webp" width="56" alt=""> | **Lost Ba**<br>A soul that came back to its tomb and found it empty. | 3 | 30 | 6 | 178 |
| <img src="media/foes/ibis_scribe.webp" width="56" alt=""> | **Ibis Scribe**<br>Writes your name three times. Do not stand where it writes. | 6 | 165 | 17 | 82 |
| <img src="media/foes/crocodile.webp" width="56" alt=""> | **Bank Crocodile**<br>Opens its mouth, waits, and then crosses the river in one breath. | 7 | 583 | 33 | 62 |
| <img src="media/foes/jar_mimic.webp" width="56" alt=""> | **Hungry Jar**<br>Something moved in with the organs. | 8 | 465 | 37 | 0 |
| <img src="media/foes/shade.webp" width="56" alt=""> | **Shade**<br>Only light shows it. Only its eyes show without. | 4 | 84 | 13 | 112 |
| <img src="media/foes/guardian.webp" width="56" alt=""> | **Granite Guardian**<br>Slow. Patient. Very heavy. | 8 | 1982 | 65 | 46 |
| <img src="media/foes/apep_priest.webp" width="56" alt=""> | **Priest of Apep**<br>Sings the serpent's name and the others run faster. | 10 | 884 | 46 | 78 |
| <img src="media/foes/sand_wraith.webp" width="56" alt=""> | **Sand Wraith**<br>Falls apart in one place and gathers in another. | 7 | 319 | 29 | 90 |
| <img src="media/foes/uraeus.webp" width="56" alt=""> | **Fire Cobra**<br>It guarded a crown. The crown is gone and the fire is not. | 11 | 830 | 76 | 56 |

A golden enemy has 7 times the health and 1.4 times the damage. It always drops a chest.

## Difficulties

A win opens the next one.

| Difficulty | Health | Damage | Speed | Enemies | Golden enemies | Bosses rest |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Normal** | 100% | 100% | 100% | 100% | +0 | 100% |
| **Hard** | 115% | 110% | 100% | 100% | +0 | 100% |
| **Very hard** | 130% | 125% | 100% | 100% | +0 | 100% |
| **Brutal** | 150% | 140% | 103% | 105% | +1 | 80% |
| **Nightmare** | 175% | 160% | 107% | 115% | +1 | 75% |
| **Apep** | 200% | 185% | 110% | 125% | +2 | 65% |
