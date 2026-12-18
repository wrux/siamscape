# Siamscape skill design

The [live skill ledger](skill-ledger.md) lists all 99 levels, XP thresholds, explicit unlocks and direct payouts from the game. Use it to answer “what happens when my character gains this level?” The proposals below describe future content. They do not grant XP or appear in the client.

## Jade Pass

A Jade Serpent grants 54 combat style XP, 18 Hitpoints XP, 18 Slayer XP and a Jade Scale. At the Crest Loom combine one scale and one Blue Silk for a Naga Mantle and 38 Crafting XP. Kham sells the silk for 9 baht. The mantle is a cosmetic back item. Three limestone deposits west of the lane use the existing Mining level 10 requirement.

## Reading a level

Level 1 starts at zero. For each completed level n, add floor(n + 300 × 2^(n/7)) to a running sum, then divide the sum by four and round down. The server uses the resulting threshold for the next level. The last threshold is 13,034,431. Level 92 takes 6,517,253 XP, leaving almost half the progression for the last seven levels. Keep an interesting use for late materials beyond the first unlock.

A level can open a new activity, improve an existing ability or simply advance the next milestone. An activity that requires another skill's product should accept it from trading or storage. Owning the product does not grant the producer's XP. For example, someone can buy a Tamarind Log and burn it with Firemaking 15 and Woodcutting 1. The inverse also holds. Someone with Woodcutting 15 can supply logs before learning to burn them.

## Tree reference and live progression

Selected permanent resources from the OSRS Wiki [Woodcutting experience table](https://oldschool.runescape.wiki/w/Woodcutting/Experience_table), [tree list](https://oldschool.runescape.wiki/w/Woodcutting) and [Firemaking table](https://oldschool.runescape.wiki/w/Firemaking). Reference XP is base XP per successful cut and per log burned, before any bonuses. The game awards whole XP. Its working times, quantities and recovery windows are independent design choices.

| Level | Reference tree | Reference cut / burn XP | Live resource | Yield | Cut XP | Burn XP per log | Cut / recovery in seconds |
|---:|---|---:|---|---|---:|---:|---:|
| 1 | Normal | 25 / 40 | Paper Mulberry | 1 wood | 26 | 42 | 2.7 / 9.2 |
| 1 | — | — | Bamboo | 1 bundle | 20 | — | 2.4 / 9 |
| 2 | — | — | Mature culms | 2 bundles | 36 | — | 3.4 / 9 |
| 5 | — | — | Golden Teak | 1 log | 37 | 105 at level 35 | 3.8 / 14 |
| 15 | Oak | 37.5 / 60 | Tamarind | 1 log | 38 | 60 | 3 / 9.8 |
| 30 | Willow | 67.5 / 90 | Rain Tree | 1 log | 68 | 90 | 3.7 / 12.1 |
| 35 | Teak | 85 / 105 | Old Teak | 2 logs | 85 | 105 | 4.4 / 15.1 |
| 45 | Maple | 100 / 135 | Khasi Pine | 1 log | 100 | 135 | 4.7 / 16.4 |
| 50 | Mahogany | 125 / 157.5 | Padauk | 1 log | 125 | 158 | 5.3 / 18.2 |
| 60 | Yew | 175 / 202.5 | Ironwood | 1 log | 175 | 203 | 6.5 / 22 |
| 75 | Magic | 250 / 303.8 | Agarwood | 1 log | 250 | 304 | 8.2 / 27.5 |
| 90 | Redwood | 380 / 350 | Spirit Fig | 1 log | 380 | 350 | 11 / 34.5 |

The original roadside groves have three trees and a local hearth. At Popa Stair the tamarind and old teak groves each have nine trees and a hearth. A tree pays once per cut, even when it drops two logs. Each hearth consumes one matching log, takes 2.4 seconds and rests for six seconds. Mulberry uses the separate grove hearth. Golden and Old Teak share the same log, allowing both to supply the carving table. Golden Teak stays available early for the workshop. Its former 62 XP exceeded the next tree's reward, so new cuts give 37. Bamboo remains a hand-gathered material for baskets, kites and cooking.

The reference also has specialist branches. Examples include achey at 1 (25 XP), jatoba at 40 (92), hollow bark at 45 (82.5), arctic pine at 54 (40), blisterwood at 62 (76), camphor at 66 (143.5), ironwood at 80 (175) and rosewood at 92 (212.5). These show how a high level can unlock a specific material with modest XP. Local Ironwood occupies the level-60 role. Reserve future branches for recipe needs such as lacquer, dyes and incense. [Wiki source](https://oldschool.runescape.wiki/w/Woodcutting/Experience_table)

## Equipment and materials

**Live.** Right-click a harvestable tree for a Hatchet or the Bangkok Copper Outcrop for a Pickaxe. One reusable tool can be borrowed at a time per type. A stored tool must be withdrawn. The server checks the pack before reserving a resource and again when paying a reward. A tool is never spent by that interaction. Loans have no market price. Bamboo, loose salt and soft clay remain accessible by hand. Traps and lift nets are fixed equipment. Hauling four prawns spends a basket. A regular catch spends nothing.

**Live upgrades.** The [axe levels](https://oldschool.runescape.wiki/w/Axe) and [pickaxe levels](https://oldschool.runescape.wiki/w/Mining) informed the equipment milestones. Each town counter sells both tools. A Hatchet checks Woodcutting and a Pickaxe checks Mining. Players can buy or trade a tool before meeting its level requirement. The server automatically uses the fastest eligible tool in the pack. Stored tools give no benefit and multiple copies never stack. The free loan remains usable at every resource.

| Level | Quality | Work time | Baht each | Seller location |
|---:|---|---:|---:|---|
| 1 | Village loan | 100% | Free | Right-click a tree or outcrop |
| 6 | Forged | 97% | 12 | Bangkok, beside the copper kiln |
| 11 | Tempered | 94% | 35 | Ayutthaya, near Silk Landing |
| 21 | Inlaid | 90% | 90 | Sukhothai, near Lin |
| 31 | Folded | 86% | 180 | Lamphun, south road |
| 41 | Blue Steel | 82% | 420 | Chiang Mai, inside the south gate |
| 61 | Meteor | 78% | 1,250 | Chiang Rai, by the drum circuit |
| 71 | Temple | 75% | 2,800 | Luang Prabang, south of Lantern Walk |

Open a skill's Unlocks tab to find a seller on the map once eligible. The Training tab shows working time with the current pack. The times in the tables and ledger are base values. The public job carries the adjusted work time so observers see the same animation and the player sees an accurate countdown.

**Live mastery.** Each level above a resource's unlock reduces its work time by 0.2% up to a 6% cap. This covers tree cutting, bamboo, Mining and the prawn trap, lift net and basket haul. Fishing observation and feeding stay on fixed times. Multiply the base duration by 1 − 0.002 × min(30, level − requirement) and the tool's work multiplier. Round up once to the next 50 ms server tick. Individual level gains can fall within the same tick.

At level 45 a borrowed hatchet takes 2.85 seconds on Tamarind after rounding. A Blue Steel Hatchet brings this to 2.35 seconds. The same character has just unlocked Khasi Pine, so the corresponding times are 4.70 and 3.90 seconds. Timing is fixed at the start of each batch. A level gained mid-batch applies on the next order. XP, yield, the shared recovery period and the one-second window for other players between repeated rounds stay unchanged.

## Mining and Smithing

The [Mining reference](https://oldschool.runescape.wiki/w/Mining/Experience_table) and [bar table](https://oldschool.runescape.wiki/w/Bars) use independent skill gates. Reference copper and tin give 17.5 XP each at 1, iron 35 at 15, silver 40 at 20, coal 50 at 30, gold 65 at 40, mithril 80 at 55, adamantite 95 at 70 and runite 125 at 85. A processed item needs an explicit use. Avoid unlocking an ore with no buyer, recipe or commission.

| Level | Local material | Mining XP / yield | Downstream use | Status |
|---:|---|---|---|---|
| 1 | Sea salt | 14 / 1 | Rice crackers | Live |
| 1 | Red clay | 16 / 1 | Tablets and sun tiles | Live |
| 1 | Copper | 18 / 1 | Smithing 1, one ingot for 23 XP | Live |
| 2 | Deep copper | 32 / 2 | Smithing 2, two ingots for 46 XP | Live |
| 10 | Limestone | 27 / 1 | Crafting 10, plaster for 22 XP | Live |
| 15 | Iron sand | 35 / 1 | Smithing 15, iron fitting for 32 XP | Live |
| 20 | Silver | 40 / 1 | Smithing 20, silver wire for 36 XP | Live |
| 30 | Coal | 50 / 1 | Smithing 30, one iron fitting + coal → steel fitting for 48 XP | Live |
| 40 | Gold | 65 / 1 | Smithing 40, gold leaf for 55 XP | Live |
| 55 | Blue ore | 80 / 1 | Smithing 55, blue ingot for 68 XP | Live |
| 70 | Star stone | 95 / 1 | Smithing 70, inlaid bell for 90 XP | Live |
| 85 | Temple crystal | 125 / 1 | Smithing 85, shrine chime for 115 XP | Live |

Right-click a deposit to borrow a pickaxe and the local kiln to borrow a reusable Workshop Hammer. The Bangkok copper kiln retains its built-in tools. The original regional works have two independent deposits each. Popa Stair has three. Apply one Gold Leaf to the shrine at the top for 42 Prayer XP. The Leaf Merchant sells a sheet for 31 baht. A player can request three rounds at one deposit or process up to ten items at a kiln. [The live ledger](skill-ledger.md) lists base work and recovery times.

| Works | Location | Finished item | Local sale (baht) |
|---|---|---|---:|
| Limestone | South of Ayutthaya | Lime Plaster | 7 |
| Iron Sand | South of Sukhothai | Iron Fitting | 10 |
| Silver | North of Lamphun | Silver Wire | 13 |
| Coal | North of Hatyai | Steel Fitting | 27 |
| Gold | East of Bagan and Popa Stair | Gold Leaf | 21 |
| Blue Ore | North of Chiang Mai | Blue Ingot | 27 |
| Star Stone | South of Chiang Rai | Inlaid Bell | 34 |
| Temple Crystal | Luang Prabang, west bank | Shrine Chime | 45 |

In Chiang Rai, climb the stairs at Doi Chom Thong and offer an Inlaid Bell at the Hilltop Shrine for 48 Prayer XP. The Star Stone Merchant sells bells for 49 baht.

The River Shrine next to the crystal works accepts one Shrine Chime for 64 Prayer XP. The merchant sells finished chimes for 63 baht.

The local merchant buys both raw material and finished goods. Smiths can buy materials directly, including iron fittings at the coal works. A player who already has the ingredients only needs the production skill and hammer. Recipe pins follow missing materials, including the iron fitting subrecipe, and direct players to tool loans when needed. Stored loans must be withdrawn at a Lotus Chest.

## Fishing and Cooking

The [Fishing table](https://oldschool.runescape.wiki/w/Fishing) pairs catch level, method and cooking level. For example, trout gives 50 Fishing XP at 20 and 70 Cooking XP at 15. Lobster gives 90 at Fishing 40 and 120 at Cooking 40. [Cooking burn thresholds](https://oldschool.runescape.wiki/w/Cooking/Burn_level) illustrate a separate benefit from gaining levels after a recipe opens. Keep the current guaranteed results on quest food.

Live prawn traps give 15 XP and one prawn, lift nets 18 and one prawn, and a basket haul at 2 gives 45 and four prawns. The [ledger](skill-ledger.md#direct-rewards) lists the kitchen recipes. The ten catches below are live. Rod fishing spends one Sticky Rice on a successful catch. Other methods use reusable gear alone. Each hearth consumes one local catch per dish and cooking always succeeds at the required level.

| Fishing | Catch | Required item | XP | Cooking | Dish | XP | Landing region | Healing |
|---:|---|---|---:|---:|---|---:| --- | ---: |
| 5 | Silver barb | Rod and rice bait | 20 | 5 | Salted barb | 40 | Lamphun | 4 |
| 10 | Gourami | Cast net | 30 | 8 | Grilled gourami | 50 | Bagan | 5 |
| 15 | Anchovy | Fine net | 40 | 10 | Dried anchovies | 55 | Hatyai, Painted Shore | 6 |
| 20 | River catfish | Rod and rice bait | 50 | 15 | Catfish salad | 70 | Sipsongbana | 7 |
| 30 | Snakehead | Basket trap | 70 | 25 | Clay-pot fish | 90 | Ayutthaya | 9 |
| 40 | Mud crab | Crab pot | 90 | 40 | Pepper crab | 120 | Hatyai, Pak Nam, Shell Bay | 12 |
| 50 | Sea bass | Coastal net | 100 | 45 | Lime sea bass | 140 | Hatyai | 14 |
| 65 | Giant prawn | Reinforced trap | 125 | 60 | Grilled river prawn | 165 | Luang Prabang | 17 |
| 80 | Golden pomfret | Offshore net | 150 | 75 | Steamed pomfret | 200 | Hatyai | 20 |
| 92 | Moonfin | Moon basket | 180 | 90 | Moonfin banquet | 235 | Chiang Rai | 22 |

Each landing has two jetties. The raised pennant and ripples indicate an available catch. A single cast reserves one jetty. A repeat order requests up to three catches, limited by bait on hand. Each successful round lowers the flag for the shared recovery period. Other players may take the next turn during the handoff. Each cooked meal restores the listed HP in a bout.

Borrow gear from the jetty’s right-click menu. Both rod sites accept the same bamboo rod and any Sticky Rice, including rice picked in the paddies. Bins on the bank supply single portions. Bringing a raw catch directly to its hearth or drying rack only checks Cooking and the ingredient. A batch makes up to ten portions. See the [live ledger](skill-ledger.md#direct-rewards) for exact work times and cooldowns.

## Crafting in Lamphun

The Inlay Bench and Festival Bench stand south of the Carving Table in [Carvers’ Grove](http://localhost:4174/?start=carvers). Right-click either bench to borrow a reusable Workshop Hammer. Each round spends one of each ingredient listed below. A batch produces up to ten pieces. The Lamphun Collector trades in finished pieces and silver thread. The two price columns show baht per piece from the player’s perspective.

| Crafting | Piece | Bench | Ingredients | XP | Buy | Sell |
|---:|---|---|---|---:|---:|---:|
| 20 | Silver Thread | Inlay | Silver Wire | 38 | 32 | 19 |
| 35 | Teak Relief | Inlay | Teak Log and Mulberry Paper | 65 | 26 | 15 |
| 50 | Padauk Chest | Inlay | Padauk Log and Silver Thread | 95 | 75 | 45 |
| 65 | Ironwood Loom | Festival | Ironwood Log and Raw Silk | 125 | 56 | 33 |
| 80 | Agarwood Case | Festival | Agarwood Log and Silver Thread | 160 | 101 | 60 |
| 92 | Spirit Mask | Festival | Spirit Fig Log and Gold Leaf | 215 | 131 | 78 |

The Padauk Chest and Spirit Mask share the cosmetic Back slot. Neither changes pack capacity or combat stats. Bring ingredients from other players or choose **Supplies** in the Crafting guide to gather them yourself. For example, to make an Agarwood Case, the guide can lead you to the agarwood grove, the silver deposit, the kiln, the Inlay Bench and finally the Festival Bench. Owning Silver Thread skips the silver work.

## Herblore at Wat Saphan

Each level below unlocks a planter and its matching recipe. Picking one plant gives the harvest XP. Combining it with one Empty Jar at the listed mortar gives the mixing XP and one tradable supply. You can buy the plant from another player and earn only the mixing XP. Both actions check Herblore separately.

| Level | Plant | Harvest XP | Mortar | Product | Mixing XP | Run energy restored |
|---:|---|---:|---|---|---:|---:|
| 8 | Ginger Root | 8 | Herbal | Ginger Paste | 30 | 35% |
| 18 | Lemongrass | 11 | Herbal | Lemongrass Oil | 42 | 40% |
| 30 | Indigo Leaf | 14 | Garden | Indigo Wash | 58 | 50% |
| 45 | Camphor Leaf | 18 | Garden | Camphor Balm | 85 | 60% |
| 60 | Pink Lotus | 23 | Garden | Lotus Perfume | 115 | 70% |
| 75 | Jasmine | 28 | Moon | Incense Paste | 145 | 85% |
| 90 | Moon Blossom | 36 | Moon | Moon Cordial | 190 | 100% |

Da’s Provisions sells Empty Jars for four baht each. The Dome Kiln in Bagan and Thuriang Kiln outside Sukhothai each fire one Red Clay into two jars for 16 Crafting XP at level 1. Right-click Thuriang Kiln for jars. Its primary action fires one Red Clay into a Celadon Bowl for 20 Crafting XP. Pim buys bowls nearby. The guide’s **Supplies** button follows the clay route when you have no jar. Basil Balm still needs only one Holy Basil and awards 28 Herblore XP.

Each planter supports three gathering rounds, with a shared recovery after each harvest. Mortars allow independent batches of up to ten. **Apply** uses a finished jar, except for Moon Cordial which uses **Drink**. Each percentage is a fraction of maximum run energy. At full energy you keep the item.

## Fletching in Kite Meadow and Hatyai

At level 1, bind a Star Kite at the Kite Workshop south of Bangkok for 24 XP or a Dance Fan at the Fan Bench in Hatyai for 32 XP. The recipes below require a reusable Workshop Hammer. Right-click either bench to borrow one. Each row makes one stackable item, consumes one of each ingredient and supports up to ten rounds per batch. A recipe pin follows the missing parts through the supply chain.

| Level | Item | Bench | Ingredients | XP | Chom pays |
|---:|---|---|---|---:|---:|
| 10 | Bamboo Pins | Kite | Bamboo Bundle | 18 | 4 |
| 25 | Rain Tree Ribs | Kite | Bamboo Pins, Rain Tree Log | 45 | 15 |
| 40 | Teak Fan Frame | Fan | Bamboo Pins, Teak Log | 65 | 15 |
| 55 | Festival Kite | Kite | Rain Tree Ribs, Khasi Pine Log, Mulberry Paper | 95 | 38 |
| 70 | Padauk Canopy | Kite | Rain Tree Ribs, Padauk Log, Raw Silk | 130 | 45 |
| 85 | Ceremonial Fan | Fan | Teak Fan Frame, Shed Plumes, Blue Silk | 175 | 51 |
| 95 | Spirit Glider | Kite | Festival Kite, Agarwood Log, Blue Silk | 210 | 82 |

Chom trades all seven goods beside the road in Kite Meadow. The last four are cosmetic back pieces. The level requirement applies to making them. Anyone can wear them. Making a Spirit Glider uses up a Festival Kite, including a worn copy if it is the only one in your pack. The level 1 Star Kite is the one you fly at the reels.

## Agility courses

The Drum Run in Chiang Rai starts at level 1 and awards 72 XP and 9 baht. Khlong Dash in Bangkok unlocks at 10 and awards 95 XP. Both require four flags within 60 seconds. The Lanna Wall Run in Chiang Mai unlocks at 25 and awards 180 XP for five flags within 90 seconds. Strike the drum to start. Only the final flag pays XP, after the earlier flags have been touched in order. Teleporting, leaving the world or missing the deadline cancels the lap. See [courses and starting points](../README.md#agility-courses).

## Runecraft in Bagan

Dig Red Clay on the west side of the square and fire it at the Dome Kiln. Each seal consumes one Clay Tablet. Borrow a reusable Bamboo Stylus from either desk. The Sun Desk still makes Sun Tiles at level 1 without a stylus. Right-click for its seal recipes. The Moon Desk is on the north side of the square. Thiri trades Clay Tablets and all seven seals.

| Runecraft | Seal | Desk | Runecraft XP | Magic | Spell |
|---:|---|---|---:|---:|---|
| 10 | Wind | Sun | 25 | 20 | Wind Fold |
| 20 | Tide | Sun | 36 | 26 | Tide Pot |
| 35 | Rain | Sun | 48 | 40 | Rain Charm |
| 50 | Dawn | Sun | 66 | 52 | Dawn Gilt |
| 65 | Mountain | Moon | 85 | 65 | Crag Fire |
| 80 | Lunar | Moon | 105 | 78 | Moon Weave |
| 95 | Eclipse | Moon | 135 | 96 | Star Echo |

Making a seal grants Runecraft XP. Each completed cast spends one seal plus its [other ingredients](hud.md#utility-magic) and grants Magic XP. Players can buy seals and cast with the required Magic level regardless of their Runecraft level. Walking away cancels the unfinished cast and keeps its ingredients.

## Thieving at Chatuchak

The [stall table](../README.md#thieving-at-chatuchak) lists the available items, levels and XP. Seven Feathers adds seven tradable tokens from level 15 through 95. The gate applies to swiping the token. Anyone with a complete set can give it to Kwan for a cosmetic sash. The hand-in grants no additional XP.

## Remaining skills

All rows below describe **proposed extensions** to the shipped activities. Lime plaster at Crafting 10 is live. A number before a name is the required skill level. A number in parentheses is XP for completing the named action once. Each production action spends its named material and produces one item. A listed workstation is reusable. Progression between milestones preserves the base rewards. At 99 offer a cosmetic guild mark for each skill with no further level gate.

| Skill | Inputs or station | Proposed milestones and XP |
|---|---|---|
| Agility | Courses with ordered checkpoints | 40 river stairs (275), 55 hill race (385), 70 ridge traverse (510), 85 summit circuit (680), 95 temple relay (810) |
| Hunter | Field journal and observation hides | 10 kingfisher (26), 20 gibbon (40), 35 hornbill (64), 50 tapir (90), 65 clouded leopard (125), 80 forest elephant (165), 95 white stag (225) |
| Slayer | Guild assignment and matching spirit | 10 reed wisp (30), 20 clay sentinel (48), 35 rain dancer (82), 50 gate guardian (125), 65 cloud lion (180), 80 moon naga (240), 95 eclipse guardian (320) |

### Combat progression

The current server computes these effects at every level. Integer divisions round down. The last column lists **future** milestones. Keep experience tied to participation, with completion rewards paid once. For example, the live tiger gives a total of 45 style XP, 15 Hitpoints XP and 15 Slayer XP. Balanced divides the 45 equally between Attack, Strength and Defence. The seal drops on victory.

| Skill | Live effect | Proposed milestone unlocks |
|---|---|---|
| Attack | Base power 3 plus (Attack + Strength − 2) / 3 | 10 courtyard trials, 25 city league, 45 regional league, 65 royal league, 90 master exhibition |
| Strength | Shares the power calculation with Attack | 12 temple bell test, 30 mill wheel, 50 cargo lift, 70 stone festival, 90 great bell |
| Defence | Base guard (level − 1) / 3 plus equipment | 10 cotton sash, 25 woven vest, 45 lacquer vest, 65 guild sash, 85 guardian mantle |
| Hitpoints | Health 11 + level | 15 stamina challenge, 35 relay, 60 endurance exhibition, 85 mountain festival |
| Ranged | Festival ring power 3 + (level − 1) / 2 | 10 moving hoops, 25 river rings, 45 wind court, 65 lantern course, 90 moon rings |
| Prayer | Charges 2 + (level − 1) / 2 | 40 quiet mind, 55 river ward, 70 shared blessing, 85 guardian light, 95 first sunrise |
| Magic | Spell power plus (level − 1) / 3 | 52 valley recall, 65 cloud bridge, 90 eclipse, 96 star gate |

## World distribution and review

Central rice plots, forested northern passes and southern palm clusters draw on [Thailand's country report](https://www.adrc.asia/aboutus/vrdata/CR/FY2023_Thailand_CountryReport.pdf#page=5) and [national communication](https://unfccc.int/sites/default/files/resource/Thailand%20NC4_22122022.pdf#page=35). The map compresses travel and blends in fictional species. It is a game setting with broad regional cues. Specific stands and road alignments are authored for play.

| Grove | Map centre (east, south) | Region |
|---|---|---|
| Tamarind | −9, −205 | North of Ayutthaya |
| Rain Tree | 9, −238 | Fields east of Sukhothai |
| Old Teak | −137, −347 | Road toward Lamphun |
| Khasi Pine | −186, −503 | East of Chiang Mai |
| Padauk | 9, 179 | South of Kite Meadow |
| Ironwood | −137, 302 | North of the salt gardens |
| Agarwood | −9, 220 | North of Mill Bend |
| Spirit Fig | 26, −521 | Western approach to Luang Prabang |

Check region access, tool availability, a missing tool, a stored tool, one XP below the gate, exact threshold, recipe costs and simultaneous claims before accepting a new tier. Review whether players still use earlier materials and whether a shared site stays contested. Adjust yield, active time and recovery independently. The OSRS figures are reference points. Their economy, success rolls and depletion rules differ from these fixed rewards and shared timers.

Edit `assets/definitions/gameplay.ron` for rewards and `tools/hinterland.py` for grove placement. Run `python3 tools/region.py` after placement changes. Regenerate tool icons, hand props and shop models with `python3 tools/gathering_icons.py`. Regenerate the live ledger after balance edits with the following commands.

```sh
(cd backend && cargo run --locked -- world:skill-book) > target/skill-ledger.md
cp target/skill-ledger.md docs/skill-ledger.md
cargo test --locked --no-default-features --bins
```
