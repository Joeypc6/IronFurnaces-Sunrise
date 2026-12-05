# Parity audit: Iron Furnaces

Audited 2026-12-05. Original: Iron Furnaces 4.4.2 (Qelifern, XenoMustache, Astryxion), the version the port was checked against.

**Parity: 59% (34 of 58 rows are Same).**

Same 34, Differs 3, Missing 0, Engine-blocked 1, Untested 20.

Parity is the number of Same rows divided by all rows, rounded to a whole number. A row without test or in-game evidence is Untested and does not count as Same.

"Same" means the code follows the Java logic and an in-game test passed on an earlier Sunrise build (Dev f8aa80e or older, up to v4.4.10). For v4.4.18-alpha.1 on Dev 814d486 only a Linux release build, 11 unit tests and a placement check ran, so no row was re-tested on that build.

| Area | Feature | Status | Notes |
|---|---|---|---|
| Blocks | Copper Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Iron Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Silver Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Gold Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Crystal Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Emerald Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Diamond Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Obsidian Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Netherite Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Allthemodium Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Vibranium Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Unobtainium Furnace (placement, states, speed and tier from the config) | Same | In-game block placement test (v4.4.x builds) and config unit test; v4.4.18-alpha.1 re-checked iron placement only. |
| Blocks | Rainbow Furnace | Same | In-game: generates with one generator of each tier placed by its owner. |
| Blocks | Heater (wireless heat receiver) | Same | In-game: a receiver binds to a transmitter and heats a furnace. |
| Blocks | Smelting speed: Iron Furnace, raw iron with coal | Same | In-game: 160 ticks a piece, as in Java. |
| Blocks | Smelting speed of the other tiers | Untested | Taken from the same config code; no in-game timing was run for them. |
| Blocks | Allthemodium, Vibranium, Unobtainium and Rainbow multi-smelt (mult, 64 at once) | Untested | Code present; no in-game test. |
| Blocks | Experience from smelting; taking a result gives experience and recipes | Same | In-game test. |
| Blocks | Experience kept in a broken furnace and given as orbs | Same | In-game test. |
| Blocks | Comparator output | Differs | Reads the contents as of the furnace's last tick, so it can trail a change by a tick. Waits on [sunrise-org/sunrise#5473](https://github.com/sunrise-org/sunrise/issues/5473). |
| Blocks | Flames, smoke and furnace sounds | Untested | Code follows the original's animateTick; no check of the particles and sounds was recorded. |
| Blocks | Light from a lit furnace (including the misc.lightupdates option) | Untested | Code present; no in-game check. |
| Blocks | Loot tables (drops, with stored experience) | Same | Rewritten in 26.3 form in v4.4.7; breaking checked in game. |
| Blocks | Creative tab and the coal advancement | Untested | Present in the data; not checked in game. |
| Upgrades | Upgrade a vanilla furnace by sneak and right click, facing kept | Same | In-game test. |
| Upgrades | The 16 tier upgrade items and their recipes (Copper, Iron, Iron 2, Silver, Silver 2, Gold, Gold 2, Crystal, Emerald, Diamond, Obsidian, Obsidian 2, Netherite, Allthemodium, Vibranium, Unobtainium) | Untested | Recipes are the original's files; only the vanilla-furnace upgrade was run in game. |
| Upgrades | Recipes of Silver, Allthemodium, Vibranium and Unobtainium parts with the original's empty-tag load conditions | Same | Sunrise now answers them at startup ([sunrise-org/sunrise#5491](https://github.com/sunrise-org/sunrise/issues/5491), merged). |
| Upgrades | Upgrading an Iron Furnace with a blue augment drops its contents (kept as in Java) | Untested | Same code path as Java; not run. |
| Augments | Speed augment | Untested | Item and recipe present; effect not timed in game. |
| Augments | Fuel augment | Untested | Item and recipe present; effect not timed in game. |
| Augments | Blasting augment | Untested | Item and recipe present; not run in game. |
| Augments | Smoking augment | Untested | Item and recipe present; not run in game. |
| Augments | Factory augment (rows run on power) | Same | In-game: a diamond factory has four rows and runs on power. |
| Augments | Generator augment (fuel burns into energy) | Same | In-game: the gold furnace makes energy from coal. |
| Augments | The 12 generator fuels (generator_blasting recipes) | Untested | Recipes are the original's; only coal was run. |
| Augments | Augment slots move in place when the page or mode changes | Same | Fixed in v4.4.13, in-game. |
| Rainbow | Rainbow Core, Rainbow Plating and Rainbow Coal items and recipes | Untested | Items and recipes present; crafting not run. |
| Rainbow | A blast leaves the Rainbow Coal, not its core (as in Java) | Untested | Not run. |
| Items | Settings Linker copies one furnace's settings to another | Differs | The settings are kept in the item's custom data instead of the original's own item components. Waits on [sunrise-org/sunrise#1243](https://github.com/sunrise-org/sunrise/issues/1243). The copy itself works in game. |
| Items | Wireless Heat Transmitter (bind, energy, 2000 per furnace) | Differs | Works in game, but its energy is kept in the item's custom data instead of an item component ([sunrise-org/sunrise#1243](https://github.com/sunrise-org/sunrise/issues/1243)). |
| Items | Copy item, Heater item, Christmas and spooky items | Untested | Present in the data; not run. |
| Items | Item tooltips | Untested | Present; not compared with Java line by line. |
| GUI | Furnace screen: slot positions as in Java | Same | In-game test. |
| GUI | Shift-click moves (whole stack, fuel, augments, hotbar) | Same | In-game test. |
| GUI | Config tab: input and output per side, auto input and output | Same | Hopper and side behaviour tested in game. |
| GUI | Redstone modes (low, high, ignore) | Same | In-game test. |
| GUI | Transmitter screen | Same | In-game test. |
| GUI | The bare /ironfurnaces command that opens a menu for the player | Untested | Present; not run on this build. |
| Automation | Hoppers and pipes follow the sides (items capability) | Same | In-game: top feeds the input, bottom takes the result. |
| Automation | Energy capability (factory takes, generator gives) | Untested | Code follows the Java tick; only a generator's production was seen in game. |
| Multiplayer | A guest's whole-stack shift-click and disconnect right after one | Same | LAN test. |
| Config | Per-furnace speed, tier, generation, mult and energy-tier options | Same | Unit-tested values (iron speed 160, light-updates off, unobtainium tier 2). |
| Config | Config file name and location compared with the original's | Untested | Not compared. |
| Integration | JEI: generator recipe cards and catalysts | Same | In-game test on an earlier build; the built-in-JEI migration in v4.4.18-alpha.1 is not verified in the public launcher. |
| Integration | JEI: animated flame and energy bar on a generator card | Engine-blocked | A limit of the JEI port's recipe API; the energy is shown as text instead. |
| Integration | Jade overlay on furnaces (energy, contents) | Same | Screenshot on the page; Jade port reads the furnaces. |
| Integration | Languages other than English | Untested | Only en_us ships in the data; the original's other languages were not compared. |
| Recipes | Tag-based recipes use the c: convention tags | Same | Seeded by Sunrise ([sunrise-org/sunrise#1244](https://github.com/sunrise-org/sunrise/issues/1244), merged); 16 extra tags kept in data/c. |
