# Krung Thep Sape

A Bevy 0.20 starter for a Thai-themed, old-school MMORPG. This baseline focuses on the player loop and on keeping game content outside the engine code.

## Browser preview

Explore [Pak Nam](http://127.0.0.1:4173/?start=pak_nam), [Phrae Crossroads](http://127.0.0.1:4173/?start=phrae), [Jade Pass](http://127.0.0.1:4173/?start=jade_pass), [Popa Stair](http://127.0.0.1:4173/?start=popa), the [Court of Dawn](http://127.0.0.1:4173/?start=dawn_court), [Lotus Island](http://127.0.0.1:4173/?start=sa_si), [Thuriang Kilns](http://127.0.0.1:4173/?start=thuriang), [Royal Chedi Court](http://127.0.0.1:4173/?start=royal_court), [Cloth Quay](http://127.0.0.1:4173/?start=cloth_quay), [Shell Bay](http://127.0.0.1:4173/?start=shell_bay), [Khan Point](http://127.0.0.1:4173/?start=khan_point) or [Tiger Hollow](http://127.0.0.1:4173/?start=tiger_hollow). The [regional field guide](docs/regional-landscapes.md) lists district arrivals, map references and terrain generation steps. Use a test character for the tour because each arrival changes the saved position.

Run `./web/preview.sh` from the project root and open the [website](http://127.0.0.1:4173/) or go straight to [Chatuchak Market](http://127.0.0.1:4173/game). The launcher builds the real Bevy client for WebGL 2 and starts a loopback web server and WebSocket bridge in Node, the TanStack Start website (`site/`), and one Laravel Rust backend (`backend/`) that serves the account API and runs the world server.

## Website

The [website](http://127.0.0.1:4173/) is a TanStack Start app in `site/`. The gateway serves it on the same origin as the game and proxies every path it doesn't own to the site's Vite dev server (port `SIAMSCAPE_SITE_PORT`, by default the preview port plus 2000). Pages:

- **Home**: the game, the three steps from the page to the pier, a screenshot of Chatuchak Market, every skill and the top five adventurers.
- **Sign in** (`/signin`): sign in, create an account, reset a password with the recovery code, or use the test account. A new account is walked through four steps: account, recovery code, character, play.
- **Account** (`/account`): your characters, most recently played first, each with its total level, XP, overall rank and skills, plus a new character form. **Security** (`/account/security`) changes the password. Sign out is at the top of both.
- **Play** (`/play?character=Dao`): the game fills the window, joins straight away as that character, and has a **Fullscreen** button. Press Escape to leave fullscreen and **Leave game** to save and return to your account. The in-game **Account** menu also returns to the site.
- **Hiscores** (`/hiscores`, `/hiscores?skill=fishing`): characters ranked by total level and XP overall, or by level and XP in one skill. Test characters are left out.

Hiscores are a rollup. When a character signs out of the world (leaving the game, signing out of the account, an expired session, or a world stop or restart) the world replaces that character's rows in the `hiscores` table: one per trained skill and one `overall` row, using the game's own level table. Boards, ranks and the account page read only those rows, so a character in play shows its standings from its last visit. Characters saved before the table existed are added when the world starts. Run `laravel world:hiscores` in `backend/` with the world stopped to recount everyone after changing the level table or skill list.

The brand (mark, colours, type and voice) is described in [docs/brand.md](docs/brand.md).

The site reads accounts through the same `/api/*` gateway routes as the game, so sessions are shared. Some embedded browsers never answer fullscreen requests; the play page then suggests F11 or a normal browser tab. Older links such as `/?start=pak_nam` redirect to `/game`. If the website fails to start, the game and account API keep running. Type-check with `npx tsc --noEmit` in `site/`. Stop them together with Ctrl+C. Use [a second character](http://127.0.0.1:4173/?name=Dao) to test multiplayer. Browser saves live in `data/world.sqlite`.

For a quick start, press **Play test account** on the sign-in screen. Mali Test starts at total level 601 with 16 item types including 2,500 baht. Press **2** for the pack and **1** for skills. The preview remembers this character in the same browser for a year using a separate test cookie. Signing out ends the session. Choose **Resume test account** to continue with your saved progress. Other people using this browser profile can access it too. Test characters can browse the exchange but cannot trade with players. Set `SIAMSCAPE_TEST_ACCOUNT=false` when starting the preview to disable the shortcut.

Choose **Create account** for a personal save. Use a separate test password of 15–128 characters. To keep existing guest characters, register on the same browser and hostname and check **Bring my guest characters into this account**. This moves the saves and their market records together. Save the recovery code privately. **Forgot password?** needs that code and the account name. Password changes and resets replace the code and sign out prior sessions. There is no email recovery.

Select **Play** on an existing character or create a new one. Use **Account** in game to switch characters or sign out. Closing the tab keeps the browser signed in for up to seven days. Characters can be played from another browser connected to the same server after signing in. The loading screen waits for the first server snapshot to avoid temporary solo progress.

The preview revalidates files on every request. Unchanged models and WebAssembly can be reused from the browser cache. Run `node --test web/check-assets.mjs web/check-ticket-response.mjs web/check-models.mjs` to check file updates, ticket handling and GLB mesh data.

## A Glint of Gold

[Visit Carp Landing](http://localhost:4174/?start=carp_landing) on the south bank of Chiang Rai’s river, west of the bridge. Talk to Pim and scoop sticky rice from the bins twice. Feed one scoop at each pier. While both shoals are circling, click **Lantern Lookout** between them. Return to Pim for 12 baht and 30 Fishing XP. The quest is repeatable.

Each pier draws fish for 40 seconds. Friends can split the work. Each participant needs to feed at least one shoal and spot the golden carp themselves. The lookout becomes available again after 12 seconds. Feeding earns 12 Fishing XP and watching earns 24, even outside the quest.

Run `python3 tools/river_carp.py` to rebuild the six models. Run `node web/check-carp.mjs` against an isolated test world with the same `SIAMSCAPE_WEB_PORT` and `SIAMSCAPE_ACCOUNTS_DB` as its server.

## Regional world • Phase 1

Press **M** or click the **globe** at the lower right of the minimap to open the north-up travel chart. The red pin is your position. Click a city icon or label to teleport to its entrance. Click anywhere else on the chart to teleport to that point. If you click water or solid scenery, the chart looks for open ground within 12 units. Right-click a city or any point on the chart to walk there. Teleporting cancels movement and unfinished activities. The server checks the landing point and calculates the terrain height. Walking follows accessible terrain and can take shortcuts off the illustrated roads. Press **M** or **Escape** to close. Click closer ground or use WASD to change course.

The map key below the chart groups **Banks**, **Shops**, **Quests**, **Fishing**, **Groves**, **Mining** and **Cooking**. Select a category to centre its nearest location and filter the station markers. At zoom 4 and 5, service icons match the key. At zoom 2 and 3, markers shrink to dots, with icons retained for the active filter. If a shopkeeper inside a counter only repeats its actions, the map shows one marker. Search the keeper by name to select them individually. Click the same category again to browse farther locations or right-click it to go back. The order uses straight-line distance to the listed positions when you choose a category. The pink ring follows the selected location, including nearby moving traders. Browsing leaves your position, route and tracked quest alone. **All** restores the other markers at the current zoom. **Home** returns to the overview.

**Groves** centres the nearest tree in each stand. The status line lists the species, number of trees in the stand, area, Woodcutting level and tool. The count includes stumps. Select **Groves** again to move to the next stand, or right-click to go back. Use **Search** to select an individual tree.

Select **Saved** or press **B** while the chart is open. Each character can keep six private places. Choose **Save here**, type a name of up to 20 characters and press **Enter**. The game records where you stand when you confirm, even if the chart is centred elsewhere. Click a saved row to preview it, then left-click the pink ring to teleport or right-click to walk. Right-click a saved row and confirm on the red row to forget it. **Escape** cancels an edit. Run `node web/check-bookmarks.mjs` with the same port and test database as an isolated preview to check privacy, reconnects and travel.

Select **Search** or press **/** while the chart is open. Type a city, district, quest title, resident, station or action. Combine area, skill and tool names such as `phrae woodcutting`, `shell bay crab pot` or `shell bay mining`. Shop searches also accept districts, for example `sell shell bay pepper crab`. Matching names take priority and nearby results come first within a match category. Distances are straight lines to the published location, so a walking route may be longer.

Use **Up** and **Down** to browse all results. Click a result or press **Enter** to centre the map on a pink ring. This leaves your position, current route and tracked quest unchanged. Pink dots preview the walk to the ring. The preview names the selected destination and its area. **On foot** shows the route length and estimated minutes and seconds at your current run energy. Right-click the ring to walk or left-click to teleport. A quest result points to its start. Use the journal to track your current step. **Escape** cancels search. **Home** clears the ring and restores the overview.

Scroll over the chart to zoom into the terrain under the cursor. **+** or **=** starts at your character. **−** zooms out. On the zoomed map, hold the left mouse button and drag the terrain or use the **arrow keys** to pan. Release without dragging to teleport. Dragging on the overview cancels the click. **Home** returns to the illustrated overview. Closing the chart also resets zoom. The camera keeps its angle and distance.

At zoom levels 2–5, hover a dot for its name. Gold dots mark interactions and orange dots mark patrolling residents. Grey dots indicate nearby activity or recovery. Hover for availability. Left-click a dot to teleport within reach or right-click to walk there. A distant patrol appears at its starting position until you are close enough for live updates. The server resolves the actual location for teleporting, and walks adjust as you approach. Click the object in the world to interact.

The corner map shows live markers for nearby interactions. Gold dots mark residents, turquoise dots mark services and pale green dots mark other stations and resources. A grey dot means the primary action is in use or unavailable. Hover a dot for its name and distance. Right-click for the same action menu you get in the world. Scroll through overlapping targets. A white ring marks the selected dot and a gold arrow points to its object when in view. The menu shows offsets from your position when opened. For example, **10E 2N** means ten units east and two north. Hover a row in **Nearby stations...** to preview it. Selecting an action walks you into range first. Left-clicking anywhere on the map still walks to that point.

The corner map stays centred on the player and rotates with the camera. Click it to travel in the direction shown. Click the compass to face north or right-click it to choose north, east, south or west. The map shows nearby players, residents, interactions, bridges and the next stretch of your route. The red flag stays near the rim for a distant destination. Once you get closer, its pole marks the planned stopping point, including a riverbank or the edge of a solid object. Hover the red flag for distance and estimated travel time. Right-click the flag or press **Escape** with menus closed to stop walking and cancel the queued interaction. Press **R** to toggle running during the walk.

Press **N** or right-click the compass to cycle world labels. **Nearby** shows up to four residents and services within 16 units. Gold names identify residents, including characters you can talk to, and turquoise marks shops, exchanges and storage. **Expanded** includes gathering and crafting stations in pale green, up to nine names in total. **Off** hides these names while leaving player speech and quest books visible. Each character remembers their setting.

Click a name to perform the same action as clicking its model. Right-click for that target’s options. Try **Boon the Sick Buffalo** and **Harvest Cart** at [Buffalo Bend](http://localhost:4174/?start=buffalo). Switch to **Expanded** to find the nearest bamboo and hearth.

Press **R** or click the boot beside the minimap to switch between walking and running. Running doubles travel speed for up to 20 seconds at full energy. At zero you keep walking along the same route. Walking and standing still restore energy, faster at higher Agility levels. You need at least 5% to start running again. Logging back in starts you walking with your saved energy plus normal recovery for the time spent offline. New characters and older saves without an energy record start full. Teleporting keeps your current energy.

For a boost on the road, prepare **Basil Balm** at the herbal mortar west of Chatuchak. Open the pack with **2**, right-click the jar and choose **Apply**. Each jar restores up to 30 percentage points of run energy. At full energy the jar stays in your pack. By default, left-click selects it for delivery to Bua. Items opt in with `run_energy: Some(30)` in `gameplay.ron` (1–100).

At [Wat Saphan](http://localhost:4174/?start=temple), pick **Ginger Root** at Herblore 8 or **Lemongrass** at 18 from the pots beside the Herbal Mortar. Buy an **Empty Jar** for four baht from Da’s Provisions in Chatuchak or right-click Bagan’s Dome Kiln to fire two jars from one Red Clay. Right-click the mortar or combine a plant and a jar in your pack. The Garden Mortar beside the practice mat and the Moon Mortar near the northern chedi have recipes through level 90. See the [Herblore table](docs/skills.md#herblore-at-wat-saphan).

Run `python3 tools/temple_herbs.py` to rebuild the planters, pestle and icons. Run `node web/check-herbs.mjs` with the port and database of an isolated test preview to check two players, jar making, ingredient checks, shared harvests and saved progress.

Press **3** and choose **Character** for combat level, total level, lifetime XP and session XP. Click **Combat level** for combat options, **Session XP** for gains by skill, or **Total level** or **Total XP** for the level grid. **City diary** opens the stamp list. **Quests completed** clears any quest filter and opens the full list. The green bar counts unique quests completed. Click **In progress**, **Not started** or **Completed** to browse that list. Replaying a finished quest shows it in both In progress and Completed without adding a second completion to the bar.

Choose **Diary** in the same panel for ten city stamps. Select a city to see the activity and its destination. **Track** pins the station and **Walk there** starts a route. In Sukhothai, Lamphun and Chiang Rai the pin follows the quest from its start through each checkpoint. Cancelling a timed run returns the pin to the start. In Chiang Mai and Luang Prabang the diary leads you to local paper and bamboo before the bench. Reuse **Walk there** at each step. The route skips materials already in your pack. You can also use **M** and **Teleport to pin**. Complete the action yourself to earn the stamp. In Bangkok, right-click the Chatuchak Exchange and sort herbs. A saved stamp turns the city name green and marks it **Done**. The diary starts empty on existing characters and records successful activities from this update onward.

Look for a book above a nearby resident or station. Gold means a new quest, turquoise marks a tracked quest or work in progress, and lavender marks a completed quest you can repeat. Corresponding rings on the minimap rotate with the terrain. Click a book to open the matching journal page. Right-click it to track or unpin the quest without changing your route. Accept a quest by interacting with its starter.

Choose **Quests** to return to the full list. Choose a quest and click **Track** to pin the next destination. A turquoise diamond follows the target on the rotating minimap and stays on the rim when the target is far away. Press **M** and click the diamond or **Teleport to pin** to land beside the objective. Right-click either to walk there. The pin follows quest steps and missing ingredients. **Unpin** clears it. Walking from the journal also pins the quest. Click the resident or object yourself when you arrive.

Right-click a station that awards XP and choose **Training guide**. Try the Writing Desk east of the [Guardian Court entrance](http://127.0.0.1:4173/?start=guardians). Switch from Magic to Runecraft to see the copper bell recipes, their ingredients, timing and XP. **All methods** shows training options across the world. **Walk** and **Map** use the same routing as the Skills tab. Quest rewards that only trigger on a particular step appear in the full skill guide.

When a **Supplies** route or a quest ingredient needs a borrowed tool stored in your Lotus Chest, the map pin points to the nearest chest and names the tool. Open any chest and click **Take Workshop Hammer** (or the named tool) to withdraw one. The route returns to the next ingredient or workshop automatically. A usable upgraded tool in your pack skips this trip. Direct training visits still take you to the selected station.

Quest pins, training pins and guided walks can switch to a free station when another player is using the suggested one or it is recovering. The switch happens when the station enters the server’s nearby activity feed. If every station in the group is busy, the destination stays put. You still choose when to interact. Clicking a specific map dot or object always selects that exact target.

To choose another location yourself, right-click a grouped station and select **Nearby stations...**. The first row marks the clicked object with **>**. Identical names use compass directions and distances measured from that object. The list uses the original station’s left-click action, including batch mode. Availability updates in place without a countdown. Choosing a row walks over and requests that action. Another player can still get there first.

For a shared resource, choose **Nearby stations... → Use any free spot** to try the clicked spot first and switch within its group if someone takes it on the way. For example, a rice harvest can move to another plot in the same field. If every spot is occupied or depleted, the walk stops. The server checks the chosen spot on arrival. This option preserves the selected method and batch size setting.

A gathering batch leaves the spot open between harvests. If someone else takes it when it regrows, your batch stops and a private game message tells you how many rounds you finished. You keep the items and XP from those rounds.

Right-click **Lantern Lookout** and select **Feed river carp...** to choose a pier. **Active** means the shoal is present. When both are active, hover the lookout for the remaining time to start watching. The same controls link the Moon Moth to its beacons and the Lotus Shrine to its guardians.

The marker updates as you collect ingredients and complete steps. If you spend a required item, it points you back to its source. **Unpin** removes the marker. The pin lasts for this session or until completion. Your quest progress is saved separately.

These links put your character at a city entrance on login. Use a separate character name to leave your regular save where it is. The routes and distances are compressed for play. Bangkok retains the detailed starting district. The other nine cities are rough layouts for testing travel, sight lines and scale.

| Start | What to look for |
| --- | --- |
| [Bangkok](http://127.0.0.1:4173/?start=bangkok&name=Explorer) | Chatuchak, Wat Saphan, canal and orchard |
| [Ayutthaya](http://127.0.0.1:4173/?start=ayutthaya&name=Explorer) | Island brick towers, four crossings and the silk workshop |
| [Sukhothai](http://127.0.0.1:4173/?start=sukhothai&name=Explorer) | Join Lin on owl patrol or float a krathong with Nok at the southeast pond |
| [Lamphun](http://127.0.0.1:4173/?start=lamphun&name=Explorer) | Visit [Golden Court](http://127.0.0.1:4173/?start=hariphunchai), trade on [Cotton Bridge](http://127.0.0.1:4173/?start=kuang) or try Three Lotus Rings |
| [Chiang Mai](http://127.0.0.1:4173/?start=chiang-mai&name=Explorer) | Walk north to the parasol workshop and temple square, or enter through [Saen Pung Gate](http://127.0.0.1:4173/?start=saen_pung) beside the rice fields |
| [Chiang Rai](http://127.0.0.1:4173/?start=chiang-rai&name=Explorer) | Timed Drum Run, [Doi Chom Thong](http://127.0.0.1:4173/?start=chom_thong) and [Kok River Village](http://127.0.0.1:4173/?start=kok_bank) |
| [Bagan](http://127.0.0.1:4173/?start=bagan&name=Explorer) | Ivory hall, stepped brick sanctuaries, pottery court and the Sun Gate |
| [Luang Prabang](http://127.0.0.1:4173/?start=luang-prabang&name=Explorer) | Meet Kham, climb between flowering champa trees to light the summit lamp, then descend the north stair to [Lotus Court](http://127.0.0.1:4173/?start=lotus_court) |
| [Sipsongbana](http://127.0.0.1:4173/?start=sipsongbana&name=Explorer) | Visit the [Shade Tea Garden](http://127.0.0.1:4173/?start=shade_garden) or cross the river to [Bamboo Village](http://127.0.0.1:4173/?start=dai_village) |
| [Hatyai](http://127.0.0.1:4173/?start=hatyai&name=Explorer) | Follow peacock tracks through the palm market and bind a fan for Naree. Visit [Hat Yai Junction](http://127.0.0.1:4173/?start=junction) or trade your catch at the [Morning Fish Market](http://127.0.0.1:4173/?start=fish_market) |

### Streaming and authoring

The world covers 896 × 1,408 units in 77 chunks of 128 × 128. The first chunk is centred on Bangkok. East is +X and south is +Z. Inside each chunk the client groups small objects in 16-unit cells. Broad scenery such as river surfaces streams separately. Each group starts loading within 96 units of its footprint and unloads beyond 116. This gap keeps the same models resident when you turn around. The client rechecks distances after two units of movement, including teleports. Each active group owns its scenery, lights and residents. Despawning the parent releases its asset handles. The chart footer counts chunks with at least one active group.

Run `python3 tools/stream_bounds.py` after editing a large scenery model outside the region generator. It reads local XZ bounds from the GLB headers and updates the generated section in `world.ron`. The client rotates these bounds with the object and includes patrol waypoints. Run `python3 tools/stream_bounds.py --check` to detect stale bounds and `cargo test --locked --bin thai-runescape world::streaming -- --nocapture` to compare initial object counts across district entries.

The client keeps lightweight definitions, map textures and the collision index available to plan walks beyond the loaded area. The server runs one continuous simulation with a 16-unit spatial index and sparse path searches. Saves use world coordinates. A chunk crossing does not require a reconnect. The server groups players into 16 × 16 viewing cells. Each group receives players, patrolling residents and resource activity within 96 units of its cell. This includes a margin beyond the 90-unit avatar draw distance. A full local snapshot replaces the previous one each tick, so leaving the area removes distant actors automatically.

Define `station_groups` in `assets/definitions/world.ron` outside generated sections. Each group lists two or more stationary object IDs with the same default action and alternatives. Keep a group on the same side of a barrier. The nearest available substitute to the original station wins, with list order breaking ties. A free substitute remains selected when the original station recovers. The validator rejects unknown, repeated, moving or incompatible members.

Run `python3 tools/crossings.py` to rebuild just the three shared bridge models. The 8-unit spans use jade rails, the 12-unit spans use vermilion and the 16-unit spans use blue. The generator checks the carved rails against the same lane width used to place river barriers. Try the [Chiang Mai south gate](http://localhost:4174/?start=chiang-mai) and walk north across the moat.

Edit `tools/region.py` for city layout, roads and landmarks. `tools/terrain.py` builds the rolling colour variations, paving, river edges and roadside vegetation. Towns share a paving model and reuse the same bank and verge meshes. Keep the road and water edge heights separate so ground layers do not flicker. Chiang Mai's walls, bastions and gatehouses use low versions when the camera would hide the player. Harvestable trees and bamboo can use both `cutaway_model` with `sight_boxes` and a separate `depleted_model`. Camera rotation swaps the standing model for a leafy base locally. Harvesting replaces either view with the shared stump. Clicks follow the visible mesh in all three states. `tools/atlas.py` draws the overview. `tools/chart_terrain.py` draws the detailed travel layer at two pixels per world unit. Run `python3 tools/region.py` with Pillow to rebuild the GLBs, three map images and the marked sections in `world.ron` and `prefabs.ron`. Keep hand-authored content outside the generated sections. Run `target/debug/validate-content` before restarting. The hill profile drives server elevation, local movement and picking. Its mesh uses the same dimensions.

### Next phases

1. Playtest distances and gateways with multiple characters. Refine the terrain between cities, especially the long southern route and river connections.
2. Detail Chiang Mai and Luang Prabang first, with distinct architecture, local residents and useful destinations.
3. Expand the other cities in groups, connecting their resources, stories and trading routes to Bangkok.

### Across Still Water

[Visit Lotus Landing](http://localhost:4174/?start=lotus_landing) in Sukhothai. Talk to Nok, then click either lantern-lit bench to fold a krathong from banana leaves and flowers. Each bench awards 16 Crafting XP and needs eight seconds to restock.

At Candle Landing, release one krathong for 22 Prayer XP. The pier lights up while the float travels across the pond for 24 seconds. Everyone nearby shares the launch spot and sees the same crossing. Return to Nok for 10 baht and 25 Prayer XP. You can repeat the quest or make floats to sell at Chatuchak.

Artists can add `travel: Some((1.4,0.,7.6))` to a prefab's `recovery_parts` to move a model by that local offset over the interaction's recovery period. Its rotation remains independent. The station and click target stay on shore.

### Spell seals

[Visit Bagan](http://localhost:4174/?start=bagan) with a test character. Open the spellbook with **7**, turn off **Ready** and right-click **Wind Fold**. Choose **Make Wind Seal / Map** to follow the clay bed, kiln and Sun Desk in order. Right-click the desk to borrow a Bamboo Stylus and inscribe the seal. Cast Wind Fold with a sheet of Mulberry Paper to make a Star Kite anywhere.

Thiri sells tablets and seals near the square. See the [Runecraft levels](docs/skills.md#runecraft-in-bagan) and [spell costs](docs/hud.md#utility-magic). Run `python3 tools/seals.py` to rebuild the icons and stylus. Run `node web/check-seals.mjs` on an isolated test preview with demo accounts enabled to verify inscription, visible casting, purchases, repeated spells and saved rewards.

### Festival Fletching

[Visit Kite Meadow](http://localhost:4174/?start=kite_meadow) with the test account. Right-click the striped Kite Workshop east of the road, borrow a workshop hammer and choose **Split bamboo pins**. Sell the pins to Chom across the road or save them for a frame. Chom also sells the wearable kites, canopy and fan. Right-click an item in your pack and choose **Wear** to try it on.

The [Fletching table](docs/skills.md#fletching-in-kite-meadow-and-hatyai) covers all seven recipes and prices. The [Fan Bench in Hatyai](http://localhost:4174/?start=hatyai) handles the teak frames and ceremonial fans. Run `python3 tools/fletching.py` to rebuild the pack icons and back pieces. Run `node web/check-fletching.mjs` on an isolated test preview with demo accounts enabled to check batches, sales, visible equipment and reconnects.

### A Star at Noon

[Visit Kite Meadow](http://localhost:4174/?start=kite_meadow) halfway between Bangkok and Mill Bend. Talk to Fon beside the road. Cut bamboo near the granary and lift a sheet of mulberry paper from the screen across the road. Click the striped workshop to bind a star kite for 24 Fletching XP. The workshop also supports batches of up to ten.

Launch from either reel for 18 Agility XP. The west reel flies a scarlet star and the east reel flies a jade star. The kite stays aloft for 18 seconds for nearby players. If another player is using the reel, keep your kite and try the other one. Return to Fon for 14 baht and 36 Fletching XP. The quest can be repeated.

Run `python3 tools/region.py` to rebuild the meadow and maps from `tools/kite_meadow.py`. Prefabs with a `depleted_model` can declare `recovery_parts` using the same models, pivots and animation settings as `idle_parts`. These parts follow the shared recovery timer and disappear when the station is ready again. For a tethered part, place the mesh origin at the attachment point and supply a line model spanning local Y from zero to one. The `tether` offsets `from` and `to` are measured from the pivot. Each kite spends 2.4 seconds climbing and 2.4 seconds descending within the 18-second flight. The line stretches to the attachment point while the sail keeps its shape. Arriving midway through a flight resumes the current phase.

### The Mill Catch

[Visit Mill Bend](http://localhost:4174/?start=mill_bend) on the southern road where the trail turns west towards Hatyai. On the world map search for **The Mill Catch** or **North Lift Net**. Ask Lek for work, raise either red-flagged net beside the waterwheel and return one prawn to him. An existing prawn alone cannot complete a fresh order.

Each lift takes 2.5 seconds and awards one river prawn and 18 Fishing XP. Nearby players see the bamboo lever raise the loaded mesh. The empty mesh lowers over 1.6 seconds and the flag stays grey for ten seconds. Walking away mid-lift lowers the net without spending the catch. The nets recover independently. When tracking the quest, the route can switch to the other net if the first is occupied. Lek pays 7 baht and another 26 Fishing XP per order. Two orders bring a new character to Fishing level 2.

The models and placements live in `tools/mill_bend.py` and rebuild with `python3 tools/region.py`. An idle part with a unit `spin_axis` turns once per `period` in seconds around its local pivot. Leave `radians` unset for rotating parts. The frame and collision stay stationary.

### Sugar Palm Grove

[Visit Sugar Palm Grove](http://localhost:4174/?start=sugar_grove) halfway along the westbound road from Mill Bend. Collect sap from either rack with red bands and boil it in the copper pan between them. Cross the road, scoop sticky rice from the bins and glaze it with the sugar on the griddle. Right-click **Sweet Rice** in the pack and choose **Eat** for up to 25 percentage points of run energy. The Sugar Merchant pays five baht per portion.

Collecting sap earns 12 Herblore XP. Boiling it earns 12 Cooking XP and glazing the rice adds 22 Cooking XP. These activities are available from level 1. The two racks refill independently for everyone. Run `node web/check-sugar-grove.mjs` with the isolated preview's test port and database environment to verify the two-player route. Rebuild the grove and map layers with `python3 tools/region.py`.

### Lift Net Cove

[Visit Lift Net Cove](http://127.0.0.1:4173/?start=net_cove) between Painted Shore and Hat Yai. Hold Left to look east through the palms. Right-click either bamboo frame to borrow a fine net. Fishing 15 earns 40 XP per anchovy. Take the catch to the drying rack by the road for 55 Cooking XP at level 10.

Edit `tools/yo_yak.py` and run `python3 tools/region.py` to rebuild the rigs and chart. With the isolated preview variables set, run `node web/check-net-cove.mjs` for the two-player fishing and save test.

### Painted Shore

[Visit Painted Shore](http://127.0.0.1:4173/?start=painted_shore) or follow the sandy track east across the road from Salt Gardens. The two flags mark anchovy jetties. Borrow a fine net and fish at level 15 for 40 Fishing XP per catch. Take the anchovies west to the drying rack for 55 Cooking XP at level 10. Maliwan buys each batch for 9 baht under the striped sail.

### Before the Rain

[Visit the Salt Gardens](http://localhost:4174/?start=salt_gardens) on the west side of the southern road, one chunk north of Hatyai. Search the map for **Mook** or **Before the Rain**. Accept an order, walk along the boardwalk to either salt basket and scoop sticky rice from the woven bins. Use the clay griddle beside Mook, then hand her a cracker. Each order requires a fresh harvest and a fresh batch.

The two baskets refill independently after nine seconds. Each harvest earns 14 Mining XP. Toasting one cracker uses one sea salt and one sticky rice and earns 24 Cooking XP. Mook pays 12 baht and another 32 Cooking XP per delivery. Extra crackers restore 4 HP in a bout. The griddle accepts batches of up to ten.

Run `python3 tools/region.py` to rebuild the windpump, salt beds, boardwalk, griddle, icons and maps from `tools/salt_gardens.py`. Run `node web/check-mill.mjs` on an isolated test preview with SIAMSCAPE_WEB_PORT and SIAMSCAPE_ACCOUNTS_DB set to exercise both southern districts.

### Thieving at Chatuchak

[Start at the exchange](http://127.0.0.1:4174/?start=exchange) in the isolated preview, or use [the regular preview](http://127.0.0.1:4173/?start=exchange). Right-click the striped exchange counter and choose **Start Magpie Run**. You have 45 seconds to collect the tail feather at Mangoes, the wing at Paper Lanterns and the brass beak at Orchard Fruit, then hand them in at the exchange. Click the timer once for each stop, or click the stall yourself. The token action takes priority only for the current checkpoint. Right-click to access the ordinary stall options.

Each completed lap awards 48 Thieving XP and 6 baht. Two laps take a new character to level 2. The game saves your best time and completion count. Teleporting or disconnecting ends the attempt. You can start again at the counter.

Open the Thieving guide in Skills for directions. Right-click the stalls for the higher-level options. Stock recovers separately at each stall, and both grades at Indigo Textiles draw from the same stock. A red cloth and gold hourglass cover a depleted counter for everyone nearby. Hover to check whether stock is available. You can still talk to the vendor or browse during restocking.

| Level | Item | Stalls | XP |
| --- | --- | --- | --- |
| 1 | Holy Basil | Herb Stall, Fresh Limes | 8 |
| 2 | Coconut | Mangoes, Orchard Fruit | 14 |
| 3 | Mulberry Paper | Paper Lanterns | 20 |
| 5 | Raw Silk | Silk and Lantern Stall, Indigo Textiles, Cotton and Cloth | 28 |
| 10 | Blue Silk | Indigo Textiles | 42 |
| 15 | Spice Token | Herb Stall | 48 |
| 25 | Silk Token | Indigo Textiles | 60 |
| 40 | Jade Token | Fresh Limes | 85 |
| 55 | Gold Token | Silk and Lantern Stall | 115 |
| 70 | Palace Token | Woven Shawls | 150 |
| 85 | Mask Token | Cotton and Cloth | 190 |
| 95 | Moon Token | Paper Lanterns | 235 |

Talk to **Kwan** just north of the exchange to start **Seven Feathers**. Right-click a stall to swipe its token or trade with other players. The quest pin follows the next missing token and returns to Kwan when you have all seven. There’s no time limit. Kwan takes one of each and gives you a wearable **Magpie Sash**. You can repeat the quest and keep any spare tokens.

Run `python3 tools/magpie.py` to rebuild the icons and sash. Run `node web/check-magpie.mjs` with the isolated preview variables to check shared stock, level requirements, an incomplete collection and reconnecting.

For a timed quest using an existing shop, add the checkpoint interaction to the object's alternatives and set the step's `action` to its ID in `gameplay.ron`. The validator checks that the action advances that exact step and includes a message for visits out of order. Timed checkpoints without an override use the object's usual action.

### Moon Garden

[Enter Moon Garden](http://localhost:4174/?start=moon_garden) on the west bank of Bagan’s plaza. Light the two beacons south of the lotus. Each grants 16 Firemaking XP and shines for 30 seconds for everyone. While both burn, click the Moon Moth for 36 Slayer XP. The moth rests inside the lotus for 8.5 seconds before it returns. Another player can light either beacon or take the next turn. Both steps are also playable solo.

Open **Skills → Slayer** and map **Calm the Moon Moth** to follow the lights as they change. The pin skips a beacon another player is lighting and returns to the moth once both are lit. The same rules guide **Twin blessing** at Wat Saphan. Players already performing a blessing or calming the moth can finish when a light goes out.

Run `python3 tools/region.py` to rebuild the garden from `tools/moon_garden.py`. A prefab with a depleted model can use `idle_parts` for moving pieces on the full model and `recovery_parts` on its replacement. Test the shared encounter with `node web/check-moon-garden.mjs` using an isolated preview and the same test database and port environment.

### Guardian Court

[Start at Wat Saphan](http://127.0.0.1:4173/?start=guardians). Click the Jade and Indigo Guardians to light their lotus lamps, alone or with another player. Each grants 14 Firemaking XP and burns for 40 seconds for everyone. Right-click the Lotus Shrine east of the steps to see how many lamps are lit. When both are burning, choose **Twin blessing** for 46 Prayer XP. The window shows **Open** while both lamps burn. The blessing recovers in nine seconds. Left-clicking still offers ordinary prayer for 18 XP.

The optional `requires_active` field in `gameplay.ron` names an interaction and the objects that must all be in recovery when the action starts. Rebuild the court and both guardian variants with `python3 tools/guardians.py`.

### The Last Ray

[Start in Bagan](http://127.0.0.1:4173/?start=bagan) and speak to Mya in gold beside the southern entrance. Choose **Show me how**. Track **The Last Ray** in the journal to follow each ingredient in turn.

1. Dig Red Clay from either bed on the west side. The beds recover independently after eight seconds. Right-click to dig up to three times.
2. Fire the clay at the Dome Kiln. Take the Clay Tablet across the square to the turquoise Sun Desk. The kiln and desk can each process up to ten items per batch.
3. Fit the inscribed Sun Tile into the Sun Gate south of the desk. The light lasts 20 seconds for everyone nearby. Return to Mya for 15 baht and 32 Runecraft XP. The light can fade before you return.

Making and fitting a tile earns 16 Mining, 18 Firemaking and 36 Runecraft XP before the quest reward. The three items are tradable. You can use the court independently of the quest and accept another order after completion. Rebuild the models and icons with `python3 tools/sun_gate.py`.

### Tamarind Walk

Follow the road east from Bagan or [start at Tamarind Walk](http://127.0.0.1:4173/?start=tamarind). Look north for the calf beside the road. Click the adult beside it to **Watch the herd** for 18 Hunter XP. The observation takes 2.6 seconds and the herd rests for 12 seconds before another player can study it. Lower the camera with the down arrow to see the balloons above the temples.

Borrow a hatchet from a tamarind beside the calf. At **Woodcutting 15** each successful cut gives a Tamarind Log and 38 XP. The 22 trees around the plain, town and Moon Garden share their harvest state across players.

Run `python3 tools/region.py` to rebuild the models, placements and terrain maps. The elephant meshes in `tools/bagan.py` use optional `idle_parts` on a prefab. Each part rotates about its local origin at the specified pivot, with angular limits in radians and a period in seconds. The game keeps collision and click targets on the stationary parent.

### Tea for the Ferry

Visit [Sipsongbana](http://127.0.0.1:4173/?start=sipsongbana) and speak to Paan, just northwest of the Lotus Chest. Pick pale shoots from either bush on the east side of the lane. Picking earns 14 Herblore XP. A picked bush stays dark for eight seconds for everyone. The second bush has its own supply.

Steep a bunch at the brass kettle on the west side for two cups of River Tea and 18 Cooking XP. Serve one cup to Paan for 6 baht and 24 Herblore XP. The order is repeatable. Right-click a spare cup and choose **Drink** to recover up to 20 percentage points of run energy. A full energy bar leaves the cup in your pack. The shoots and tea can also be traded at Chatuchak.

The hillside west of town has seven tea bushes and a second kettle. Follow the lane down to Paan or go east across the bridge. Cut bamboo south of the weaving table and sell baskets to the Lancang Fisher by the bridge for six baht each. The golden paddies north of the village yield sticky rice.

The quest and supplies are defined in `gameplay.ron`. Use `energy_action: Drink` or `energy_action: Eat` on a consumable with `run_energy` to change its inventory action and journal message. Other energy items default to **Apply**. Run `python3 tools/ferry_tea.py` to rebuild the garden, stove and icons.

### Carvers' Grove

See [skill design](docs/skills.md) and the [live level and reward ledger](docs/skill-ledger.md). Try [Tamarind Fields](http://localhost:4174/?start=paddies), [Padauk Forest](http://localhost:4174/?start=rainforest) or [Khasi Pass](http://localhost:4174/?start=highlands). Right-click a harvestable tree to borrow a hatchet, or the Copper Outcrop to borrow a pickaxe. Tools stay in your pack between uses.

Open Mining or Woodcutting → **Unlocks** to see tool tiers, prices and seller locations. The first upgrades cost 12 baht at [Forged Tools](http://localhost:4174/?start=temple) just north of the Bangkok kiln. The fastest eligible tool in your pack applies automatically. View your current gathering times in **Training**. On an isolated preview with demo login enabled, run `node web/check-tools.mjs` to check shopping, shared timers, reconnects and Firemaking.

[Visit Carvers’ Grove](http://localhost:4174/?start=carvers) and look south for the two lantern-lit benches. The **Inlay Bench** unlocks Silver Thread, Teak Relief and Padauk Chest at Crafting 20, 35 and 50. The **Festival Bench** unlocks Ironwood Loom, Agarwood Case and Spirit Mask at 65, 80 and 92. Right-click either bench for a Workshop Hammer. See [recipes and prices](docs/skills.md#crafting-in-lamphun).

To try the cosmetics without levelling, trade with the **Lamphun Collector** between the benches. The Padauk Chest is on page one and the Spirit Mask is on page two. Right-click the item in your pack, choose **Wear** and open **Gear** to see it on your back. Run `node web/check-artisans.mjs` on an isolated test preview to verify the workshop and equipment with two players. Run `python3 tools/region.py` to rebuild the benches, wearable models and icons from `tools/artisans.py`.

[Start in the grove](http://localhost:4174/?start=carvers) or follow the road west from Lamphun's chedi. The red-fruited paper mulberries grow on the grass beside the paving. Each harvest gives one Mulberry Wood and 26 Woodcutting XP. Walk between trees while the stumps regrow or right-click to queue up to four harvests.

- Press one bundle at the **Paper Vat** for two sheets of Mulberry Paper and 31 Crafting XP. Use the paper for kites, parasols or boat lanterns.
- Burn a bundle at the **Grove Hearth** for 42 Firemaking XP. The flames last 12 seconds for everyone nearby.
- At Woodcutting 5, cut **Golden Teak** for 37 XP and a log. A new character needs 15 mulberry harvests to reach that level. Shape the log at the **Carving Table** for 54 Crafting XP. Trade the elephant or offer it at the shrine to the east for 58 Prayer XP. The carving stays on display for 16 seconds.

The interactions and rewards live in `assets/definitions/gameplay.ron`. Run `python3 tools/region.py` to rebuild the models, icons and map from `tools/carvers.py`. With an isolated preview and the test database environment set, run `node web/check-carvers.mjs` for the two-player progression and persistence check.

### Three Lotus Rings

In [Lamphun](http://127.0.0.1:4173/?start=lamphun), click the rack under the red pennants just northwest of the entrance. Ring **Rose**, **Amber** and **Jade** in order within 45 seconds. Count the pale bands on each post from one to three. Click the next post or click the timer once per toss. Let the hoop settle before moving.

A completed circuit gives 70 Ranged XP. The journal keeps your fastest time and total finishes. Nearby players see the same two-second toss. Teleporting cancels the attempt. Use the Ranged guide to find the starting rack again.

The course uses timed quest steps in `assets/definitions/gameplay.ron`. The `Toss` motion allows an interaction from 4.5 units away and lands a hoop 1.51 units above the station. Regenerate the rack and posts with `python3 tools/region.py` through `tools/ring_court.py`.

### Agility courses

| Course | Agility | Start | Flags | Limit | XP |
|---|---:|---|---:|---:|---:|
| The Drum Run | 1 | [Chiang Rai plaza](http://localhost:4174/?start=chiang-rai) | 4 | 60s | 72 |
| Khlong Dash | 10 | [Khlong Market](http://localhost:4174/?start=canal), west end of the teak bridge | 4 | 60s | 95 |
| Lanna Wall Run | 25 | [Chiang Mai](http://localhost:4174/?start=chiang-mai), just inside the south gate on the west side | 5 | 90s | 180 |

Strike a drum, then click the timer once per flag to travel and touch it. In Bangkok, cross to the east bank for Sun and Jade before returning to Indigo. In Chiang Mai, follow the inside of the walls clockwise from the southwest corner. The last red flag is beside the south gate. Each finish pays XP once. The journal saves separate records for each course.

Run `node web/check-laps.mjs` on an isolated test preview with demo accounts enabled to check level gates, checkpoint order, completion XP and saved records for Bangkok and Chiang Mai.

### The Drum Run

In [Chiang Rai](http://127.0.0.1:4173/?start=chiang-rai), strike the festival drum near the arrival point. You have 60 seconds to touch Ruby (west), Sun (north), Jade (east) and Indigo (south) in order. Click each standard directly or click the timer once per checkpoint to travel there on foot. Press **R** to toggle running.

Each lap awards 72 Agility XP and 9 baht. The journal records your best time and lap count. Teleporting, disconnecting or running out of time cancels the current lap and preserves past results.

To add a course in `assets/definitions/gameplay.ron`, set `repeatable: true`, `time_limit_ms: Some(60000)` and `start_at` on a quest. Give each step an `at` target and an ordered `AdvanceQuest` interaction with a `required_message`. Put rewards in the final step's `on_advance`. The server measures time in 50 ms ticks. Run `python3 tools/region.py` to regenerate the course models and placements from `tools/drum_run.py`.

### The Owl Watch

Meet Lin at the [Sukhothai ponds](http://127.0.0.1:4173/?start=sukhothai) and take a watch. Wake the blue owl on the west bank, then the red owl across the path. A vacant perch means another player has just visited. The owl returns after about six seconds. Report to Lin for 48 Slayer XP, 22 Prayer XP and 12 baht. Speak to Lin again to repeat the patrol. The journal remembers your count and the skill guide estimates runs to a training goal.

In `gameplay.ron`, set `repeatable: true` on a quest and offer its start action again through a dialogue choice for the completed state. Set `required_message` on a top-level `AdvanceQuest` action to reject a visit outside the listed step before work begins. Omit it for activities that can also be performed outside a quest. The models and layout come from `tools/pond_watch.py` via `tools/region.py`.

### The River Weft

Enter [Ayutthaya](http://127.0.0.1:4173/?start=ayutthaya) and talk to Sai, the weaver in cream and blue beside the southern towers. Follow the lane south to [Silk Landing](http://127.0.0.1:4173/?start=silk_landing). The quest appears on the fourth journal page.

1. Take two skeins from the silk rack on the east side. Nearby players see the rack empty for 8.5 seconds.
2. Dye one skein at the indigo vats. Keep the second pale. If you dye both, gather more from the rack.
3. Select Blue Silk and Raw Silk in the pack. Choose **Weave a river sash** to use the loom across the lane. Extra supplies support batches of up to ten.
4. Bring the sash to Sai. She fits a cream coat with a blue shoulder cloth and a matching headband. Return to Sai after changing outfits to wear it again for free.

Making your own sash and completing the quest awards 83 Crafting XP and 21 Herblore XP. The two threads and the finished sash can also be traded at Chatuchak. Buying a sash skips the gathering and workshop XP. The 40 Crafting XP reward is paid once.

Run `python3 tools/region.py` to regenerate the workshop models, map markers, silk icons, and river outfit from `tools/silk_landing.py` and `tools/characters.py`.

### The Morning Call

[Visit North Gate Gongs](http://localhost:4174/?start=gongs) just inside Chiang Mai’s north wall. Talk to Dao beside the mosaic to learn the call. Play Rain, Leaf and Sun in order for 48 Prayer XP. Count the gold diamonds on the stands or press **N** for expanded names. You can return to Dao to repeat it.

Every gong is also playable outside the quest. A struck gong glows for three seconds while the bronze settles. Nearby players hear the note and share that cooldown. Each character keeps their own progress. **Music → Volume** controls both the soundtrack and the gongs.

Run `python3 tools/gong_court.py` to regenerate the painted models and the three notes with FFmpeg. Other timed stations can use `recovery_sound: Some("music/rain.ogg")` with a positive `recovery_ms`. The client plays a fresh recovery once within 20 world units. Run `node web/check-gongs.mjs` against a disposable preview with its test database and port set to check two characters, shared cooldowns and saved progress.

### Marigold garlands

[Visit Parasol Lane](http://localhost:4174/?start=parasol) in Chiang Mai. Click the yellow flowers in a blue-green pot to string a **Marigold Garland** for 20 Crafting XP. Four pots line the north and south approaches. Each blooms again after 18 seconds.

Right-click the garland in your pack and choose **Wear**, or take it to an empty red and gold tray beside the east or west road. An offering uses one garland and grants 36 Prayer XP. If you offer your last garland, it comes off your waist. Everyone nearby sees the candle for 30 seconds. Try another tray while it burns. Malee walks around the centre mosaic and gives directions.

Run `python3 tools/garlands.py` for the five models and inventory icon. Run `node web/check-garlands.mjs` against a separate preview with `SIAMSCAPE_WEB_PORT` and `SIAMSCAPE_ACCOUNTS_DB` set to its port and test database. The test covers two players, worn items, shared timers, saving and reuse.

### A Patch of Sky

Enter [Parasol Lane](http://127.0.0.1:4173/?start=parasol&name=Painter) or cross Chiang Mai’s southern bridge and walk north beneath the coloured parasols. Speak to Dara in marigold on the west side of the lane.

1. Lift mulberry paper from the screen and cut bamboo on the east side. You can also bring these materials from other towns.
2. Paint a paper parasol at the bench beside Dara. The bench supports batches of up to ten and completed parasols can be traded at Chatuchak.
3. Go north through the arch. Display the parasol on either stand in the square. The journal initially marks the west stand. If another player has taken it, the pin moves to the open east stand.
4. Return to Dara for 22 baht and 29 Crafting XP. Starting with no supplies, gathering and crafting locally and completing the quest grants 83 Crafting XP in total.

An open parasol stays in the shared square for 45 seconds. Its lantern lights up after dusk. Each stand recovers independently. The quest remembers your display even after the parasol disappears or you log out.

### Borrowed Colours

In [Hatyai](http://127.0.0.1:4173/?start=hatyai&name=Explorer), speak to Naree in green beside the fan bench. Press **3** and turn to the third journal page to track **Borrowed Colours**. Study the prints across the road and follow them west between the market stalls to the canal. Gather shed plumes, bind them at the bench and give Naree a fan.

Doing every step yourself earns 38 Hunter XP, 83 Fletching XP and 20 baht. The peacock stays on the bank while the fallen feathers replenish for everyone after 9.5 seconds. Feather gathering and fan making remain available after the quest. Both items can be traded at Chatuchak. The models and pack icons come from `tools/peacock.py` via `tools/region.py`.

### A Light for the Boats

Teleport to [Luang Prabang](http://127.0.0.1:4173/?start=luang-prabang&name=Explorer) and speak to Kham in pink at the foot of the stairs. Follow the garlands east to the river, take mulberry paper from a screen, cut bamboo and fold a boat lantern at the bench by the turquoise roof. Climb the south stairs and light the brass stand on your right. Return to Kham for 18 baht and 47 Crafting XP. Making the paper and lantern yourself brings the total to 83 Crafting XP.

The lamp shines for everyone for 30 seconds. You can make more offerings for Firemaking and Prayer XP, or trade paper and lanterns in Chatuchak. Press **L** to preview the lane after dark. The workshop and models are generated by `tools/lantern_lane.py` through `tools/region.py`. A prefab with a depleted model can attach `recovery_lamps` to that model. These lights appear during shared recovery and disappear when the resource is ready again.

## Fishing landings

[Visit Silver Barb Landing](http://127.0.0.1:4173/?start=jetty_silver_barb) with the test character. Right-click the jetty to borrow a bamboo rod. Each successful catch uses one Sticky Rice from the paddies or the nearby bin. Cook the catch at the bank hearth. [Hatyai’s waters](http://127.0.0.1:4173/?start=jetty_anchovy) have four more landings along the western bank. The [Fishing and Cooking table](docs/skills.md#fishing-and-cooking) lists all ten catches. With an isolated preview database, run `node web/check-fisheries.mjs` with the same port and test database environment variables.

## Regional mineral works

[Visit Temple Crystal Works](http://localhost:4174/?start=works_temple_crystal) or cross Luang Prabang’s western bridge and follow the lamps north. Cast a Shrine Chime at the kiln or buy one from the merchant for 63 baht. Hang it at the River Shrine for 64 Prayer XP. Nearby players can see the chime light up and hear it ring.

[Start at the Iron Sand Works](http://127.0.0.1:4173/?start=works_iron_sand) south of Sukhothai. The demo character meets both level 15 gates. Right-click a deposit to borrow a pickaxe, mine iron sand and right-click the kiln to borrow a workshop hammer. Forge an iron fitting, then sell it to the local merchant for 10 baht or save it for steel at Hatyai. The [skill design](docs/skills.md#mining-and-smithing) lists all eight workshops. With a fresh isolated preview database, run `node web/check-quarries.mjs` using the same port and test database environment variables.

### The First Load

Teleport to **Chiang Mai** and walk south from the moat, or [start on Rice Road](http://127.0.0.1:4173/?start=rice_lane&name=Explorer). Talk to Nim in the straw hat, next to the cart. Take sticky rice from the woven bins on the west side, cut bamboo to the east and roast both at the brick hearth. Bring the first tube back to Nim for 16 baht and 36 Cooking XP. Additional tubes heal 5 HP each during a bout and can be sold at Chatuchak.

The bins and bamboo regrow for everyone. You can also pick sticky rice by hand from any golden field. Each of its four plots yields one portion after 1.5 seconds and regrows over 14 seconds for everyone. Green shoots emerge from the stubble before the grain turns gold. Guided walks can switch to an available quarter of the same field. Green fields are decorative. No tool or Farming level is required.

### Buffalo Bend

[Visit Buffalo Bend](http://localhost:4174/?start=buffalo) on the road north from Sukhothai. Pat a water buffalo or right-click to feed it one sticky rice. Talk to the buffalo with the ice pack if you have a spare baht. Each payment is optional and costs one in-game coin.

To earn your first coins, pick rice east of the road and cut bamboo on the same side. Take one of each to the **Bamboo Hearth** just south of Boon. Roasting one khao lam gives 24 Cooking XP. Keep it for a bout or sell it for four baht at the striped **Harvest Cart** opposite. Boon will happily take one coin at a time.

After cutting bamboo, only the visible stump catches clicks. Click above it to reach the hearth behind it. The HUD shows **Unavailable** while a resource recovers. Prefabs with depleted models or changing stock automatically use their visible meshes for picking. Set `mesh_pick: true` on other prefabs with gaps, such as the hearth.

Nearby players see you gather golden rice in one hand, lift a tied bamboo bundle and turn a roasting tube between both hands at the hearth. These props follow the current action and disappear when you stop.

Right-click the hearth and choose **Roast khao lam / Amount...** to cook a specific number. You can also click sticky rice and bamboo in your pack in either order. Hover a quantity to see the ingredient cost, output and XP for the full batch. The server checks your supplies when you arrive and refuses a batch you can no longer afford. Each completed round pays separately. **Stop** keeps completed servings and leaves unused ingredients in your pack. The same controls work for other repeatable stations with at least three rounds available.

Run `node web/check-paddies.mjs` against a fresh isolated preview with demo login enabled and the matching test database and port. This checks shared crops, cooking, shop payouts and Boon’s memory after reconnecting.

The village layout and models come from `tools/rice_lane.py` and `tools/paddy_farms.py`, called by `python3 tools/region.py`. The quest, recipe and rewards live in `assets/definitions/gameplay.ron`.

### Storing items between cities

Look for the red **Lotus Chest** with gold trim by each city arrival, or select **Banks** on the map to see the pack symbol with a turquoise rim. Click the chest to open your character’s private storage. A deposit in Bangkok can be collected at any of the ten cities. Other characters have separate chests, even on the same account.

Press **/** or click **Search items** to filter both grids by name. The pack heading counts stacks. The chest heading counts stocks and reserved slots together. Press Enter to keep the filter or Escape to cancel typing. **Clear** returns to the previous pages. Bulk deposits are hidden while filtering.

Turn on **Keep slots** before taking the last item in a chest stack. Its faded icon and zero count reserve that spot until you store the item again or click the faded icon to release it. Turning the option off stops creating new reservations. Existing reservations and the setting follow your character between cities and sign-ins. Right-click a stocked chest slot to take all but one, regardless of the current quantity.

Choose **1**, **5**, **10** or **All**. For another amount, click **Set X**, type a positive whole number and press Enter. The number stays available beside the presets until you close the chest. Click a stack in your pack to store it or a stack in the chest to withdraw it. If a stack is smaller than the selected quantity, the entire stack moves. Depositing the last copy of a worn item takes it off. **Store spare items** moves everything including baht while keeping one copy of each worn item equipped. Only items in the pack are available for crafting, trading and quest deliveries. Escape or movement closes the window.

Each chest uses the same `storage: true` interaction. The server checks the station and distance for every transfer. Pack and chest counts are saved together in the character record. When a chest blocks the camera, the tall sign gives way to a low lid with a jade and brass lotus. Click the lotus to open storage. Regenerate both chest models with `python3 tools/storehouse.py` or rebuild regional placements with `python3 tools/region.py`.

### Wearing items

Press **2**, right-click an item and choose **Wear** or **Remove**. A teal slot and a **W** in the upper right mark worn items. By default, left-click selects them for crafting and deliveries. Selling or spending the last item in a worn stack removes it from the character. Other players can see equipped models without seeing stack counts.

| Slot | Item | Where to find it |
| --- | --- | --- |
| Hands | Muay Thai Wraps | Win a practice bout against Kru Dao. Adds one point of Guard from the start of the next bout. |
| Hands | Festival Bands | Buy from a gym trainer to practise Ranged. |
| Back | Woven Basket | Weave bamboo at the canal. The basket is cosmetic. |
| Back | Dance Fan | Bind shed plumes at the Fan Bench in Hatyai. Wear the fan or give it to Naree. |
| Back | Paper Parasol | Paint bamboo and mulberry paper at the Parasol Bench in Chiang Mai. Wear it folded or place it on a stand. |
| Waist | Marigold Garland | String fresh flowers in Chiang Mai. Wear the garland or offer it for Prayer XP. |
| Waist | River Sash | Weave blue and raw silk at Silk Landing. The sash is cosmetic. |

Open **Gear** and right-click any slot to switch items or find missing gear. **Find** opens its collection entry with a route to the ingredients. A chest count means you already have a stored copy. Equipping a back item turns the portrait to show it. Click the portrait to inspect it from another angle. Back items are cosmetic. Using the last copy for a quest clears the slot.

Run `node web/check-accessories.mjs` on a fresh isolated preview with the same test database and port environment to check crafting, swapping, visibility to a second player and saved equipment.

During sparring, watch the green health bars above both characters. Red numbers show damage taken and a blue zero means you blocked the hit. Nearby players can watch the exchange too.

Press **7** for the spellbook. Choose **All**, **Combat** or **Utility**. Toggle **Ready** to show only spells that meet your Magic level and current ingredient counts. Turn it off to inspect missing requirements. Filters stay with your character across sessions. They leave your active autocast selection alone.

Gold names indicate combat spells. Select one before challenging a trainer and open **4** to check your spell power. Each damaging cast earns Magic and Hitpoints XP. Click the selected spell again or choose a melee style between bouts to return to melee. The heavy bag always trains the saved melee style.

Hover over a utility spell to check its level, ingredients, result and XP. Click to cast once or right-click to cast up to ten times. Walk away or press Escape to stop. Only finished casts consume materials. Try **Lotus Dew** with two Holy Basil from the Bangkok market to make one Basil Balm and earn 9 Magic XP.

Press **5** for worn equipment. Click the character to turn the preview a quarter turn or right-click to turn back. Click an occupied slot to remove its item. Click an empty slot to wear a matching item from inventory. If several match, choose one from the menu. Right-click an occupied slot to examine the item or switch directly to another. Power, Guard and maximum HP show the next bout's starting stats. The training line follows your selected style.

The test account starts with wraps and baskets. You can wear one item per slot. Changes persist through outfit fittings, logout and travel. Practice bouts use the Guard bonus from equipment worn at the start. Changing gear during a bout updates the available styles and special immediately.

To add another wearable to an item in `gameplay.ron`, use `equipment: Some((slot: Hands, model: "models/crimson-wraps.glb", guard: 1))`. Hand models attach at both elbows. Back and waist models use torso coordinates. Run `python3 tools/accessories.py` to regenerate all three overlays.

### Inventory shortcuts

Right-click gear or a run energy supply in your pack and choose **Set left-click to Wear / Remove**, **Apply**, **Drink** or **Eat**, depending on the item. Each character remembers the choice for that item across slots and logins. Dragging only moves the stack.

**Shift-click** selects the item for a recipe or delivery. When you already have an item selected, clicking a second item tries to combine them. To restore the default, right-click the item and choose **Set left-click to Select**.

### Changing clothes

Right-click **Woven Shawls** just east of the [exchange](http://127.0.0.1:4173/?start=exchange) or any of the five textile stalls and choose **Change outfit**. Pick jade cotton, lotus silk, marigold or the original indigo travelling clothes. Fittings are free. Nearby players see the change immediately, and your choice follows your character across sessions.

To add another style, define a character rig in `assets/definitions/prefabs.ron`, then add a fitting choice and an action such as `WearOutfit(prefab: Some("outfit-jade"))` in `gameplay.ron`. Use `None` to restore the default player rig. Run `python3 tools/characters.py` to regenerate the character models.

### Buying and selling supplies

Open the pack with **2** and right-click an item. **Sell prices** lists the highest payout first and **Buy prices** lists the lowest cost first. Each result shows baht per item, the trader, the way to trade and approximate distance. **Bulk** opens a shop. For single items, **Right-click** opens the trader’s menu and **Talk** opens a conversation. Equal prices are sorted by distance from you to the trader's usual position. You can also press **M**, then **/** and type `sell basket` or `buy tea`.

Choose a result to centre the map. Click the pink ring to teleport or right-click it to walk. A moving trader's ring follows them while nearby. Prices cover permanent NPC trades. Visit the exchange separately for player listings.

At [Chatuchak](http://localhost:4174/?start=market), click **Da’s Provisions** just southeast of the exchange. At [Mill Bend](http://localhost:4174/?start=mill_bend), try the **Mill Bend Supplies** cart across the road from Lek. Both shops buy prawns for 3 baht each. The cart also sells River Tea for 6 baht, enough to spend part of your first fishing reward on the trip south.

Prices are per item. **Buy** and **Sell** open a preview showing your pack count, the total and your balance after the trade. Use **Max** for up to 99 items at once. A worn item stays equipped. Only **Confirm purchase** or **Confirm sale** moves items. Shops have unlimited supplies at fixed prices and work without another player online.

To author a shop, give a stationary object's primary interaction a `shop` list in `gameplay.ron`. For example, `(item: "river_prawn", buy: 5, sell: 3)` lets a player pay 5 baht or receive 3. The server checks range, catalogue, price, quantity and available stacks on each order. Player listings at the exchange remain separate.

### Dropping and picking up supplies

Press **2**, right-click a tradable item or baht and choose **Drop…**. Confirm one item or the available stack. Borrowed tools and the last copy of worn gear stay in your pack. Click the ground icon to walk over and recover it. Right-click overlapping piles to choose one. Scroll through the menu to reach any player or station behind the drop. Each pickup row updates from **Private** to **Public** when shared. A vanished pile stays in place as **Gone** until you close the menu, so another action never slides under your pointer. If it disappears while you walk, a game message explains why you stopped.

A red ring on the minimap marks dropped items visible to your character within 24 units. Hover to see the item, quantity, distance and whether it is private or public. Right-click and choose **Take** to walk into range and collect it, even when the item is off screen. Left-click still walks. If markers overlap, scroll through the menu for other piles, players and stations. Each pickup page groups items at one location and shows its direction from you.

**Drops disappear after two minutes or when the world restarts.** A gold rim means only you can take the item. After 20 seconds it turns jade and nearby players can take it. Test accounts and local preview characters have private drops only and cannot collect other players’ items. For a guaranteed handoff, use direct trade.

Each character can leave up to 12 stacks across the world. A drop spot with 256 stacks within 48 units is full. Picking up an item or letting it expire frees capacity. The server indexes stacks in 48-unit cells and checks exact distances and ownership before sending a private update.

Run `node web/check-ground-crowd.mjs` against a fresh isolated preview with the same test environment to fill Chatuchak with 256 stacks, recover a slot, and check drops and personal limits in Carvers’ Grove.

Run `node web/check-ground.mjs` with the isolated preview’s `SIAMSCAPE_WEB_PORT` and `SIAMSCAPE_ACCOUNTS_DB` (a test database). It checks privacy, range, reconnects and two players racing for one pile.

### Trading at Chatuchak

For a direct trade, use two regular accounts in separate browser profiles. Meet within six world units and right-click the other player to choose **Trade with**. Click the request at the bottom of All or Game chat to review it. Right-click the request, the **Trade!** tab or the sender to accept or decline. Private chat settings and ignores apply. Test accounts cannot trade.

Each side can offer up to five stacks of baht or goods with a market price. Worn copies stay equipped. Use **+1**, **+10**, **All**, **-1** and **Remove** to adjust your side. Both players choose **Accept offer**, review the locked quantities and choose **Confirm trade**. Check for **Nothing** on either side before confirming a gift. Esc or Decline cancels before completion. Leaving range or disconnecting closes the trade. Completed trades record the items, quantities and partner in each character’s rolling journal. Run `node web/check-trades.mjs` against an isolated preview on port 4174 to exercise the two-character flow.

Open the [exchange counter](http://127.0.0.1:4173/?start=exchange) and a [second character](http://127.0.0.1:4173/?start=exchange&name=Dao) in separate tabs. Right-click the counter and choose **Sort herbs** to earn basil and 2 baht. Wait for the work to finish. Click the counter or press **E** to open the market.

- **Sell** lets you set the quantity and total price for one lot. Changing quantity keeps that total fixed. Check the price per item or choose **Use guide total** to recalculate it for the entire lot. The counter holds the goods until someone buys them or you cancel. Each character has six slots. A lot contains 1–99 items and costs 1–9,999 baht in total.
- **Browse** shows other characters’ offers. Press **/** to search by item name. **Enter** keeps the filter and **Esc** clears it while typing. Toggle **Lowest total** to **Lowest per item** to compare lots before rounding. New listings, purchases and cancellations update automatically while you have the exchange open at the counter. **Refresh** reloads the full list. Choose **Buy** and confirm the whole lot. If the lot disappears during review, **Back to listings** returns to the filtered results without selecting a replacement. Test accounts can **View** lot details and compare prices. Trading and direct invitations require regular accounts on both sides.
- **My offers** lets you cancel unsold lots or collect baht, including sales made while offline. A completed sale appears in the seller's All and Game chat, including Brief mode. An open exchange updates the sold row and shows the baht ready to collect. Signing in shows a reminder of outstanding proceeds. Press **Esc** to leave.

Trading requires the accounts-backed world. The standalone JSON server supports gathering but has no exchange. Define a suggested unit price with `market_price: Some(2)` on an item in gameplay.ron to allow trading.

### The Evening Bell

Start at [Wat Saphan](http://127.0.0.1:4173/?start=temple). Read the plaque at the small pavilion north of the kiln, or start by casting a bell. The quest appears on page two of the journal.

1. Mine the copper outcrop south of the kiln. Dark stone means another player has already mined it. The vein recovers after 5.4 seconds.
2. Smelt the ore at the kiln, then right-click the kiln and choose **Cast a copper bell**.
3. Right-click the writing desk west of the gym and choose **Engrave a lotus**.
4. Right-click the bell pavilion and choose **Hang a lotus bell**.

Each offering pays 12 baht and 26 Prayer XP. Completing the quest also grants 30 Smithing, 55 Runecraft and 57 Prayer XP once. At level 2 in the corresponding skill, the outcrop offers a deep seam, the kiln can smelt two ingots and the desk can engrave two bells at once. Both bell types can be traded through the exchange.

### Supper for the Pickers

Visit [Coconut Court](http://127.0.0.1:4173/?start=orchard) or walk south from the gym between the two teak houses. Talk to Ploy in yellow and offer to cook for the crew.

1. Take a coconut from a full basket. Each basket refills after 11 seconds for everyone.
2. Click the wooden press to the right of the kitchen to make coconut milk for 16 Crafting XP.
3. Follow the lanterns east and turn north at the canal to catch a river prawn. A prawn from another trap or the exchange also works.
4. Return to the curry pot and simmer the milk and prawn for 36 Cooking XP. Talk to Ploy and give her the bowl for 24 baht and 55 bonus Cooking XP.

The quest pays once. Make more bowls to trade at the exchange or eat during a bout for up to 9 HP. Pressing and cooking are available outside the quest too. Run `python3 tools/orchard.py` with Pillow to regenerate the court, cook, stations and inventory icons. Run `python3 tools/landscape.py` to rebuild the surrounding ground cover.

### Other starting points

Open [Khlong Market](http://127.0.0.1:4173/?start=canal) to start on the canal bridge or [Wat Saphan](http://127.0.0.1:4173/?start=temple) to start near the temple. Native players can set `SIAMSCAPE_START=canal` when connecting to the server. The server chooses coordinates from `districts` in world.ron. New characters start at Chatuchak Market. Opening a district link or launching with `SIAMSCAPE_START` overrides the saved location on the first successful connection. Automatic reconnects use the character’s last saved position. Open the [regular preview](http://127.0.0.1:4173/) without a district to resume a previous session.

At the canal, click a bamboo trap under a striped red flag to catch a prawn and earn 15 Fishing XP. Right-click a trader in purple to sell the prawn for 3 baht. The catch takes 2.4 seconds. A grey flag marks a depleted trap for 7.2 seconds. A second player can use it once the striped flag returns.

Right-click a station and choose **Change left-click...** to make a different action the default for that particular station. Try **Check prawn trap (batch)** at the [canal](http://localhost:4174/?start=canal). Hover to see the current count. The preferred action moves to the top of the menu. Select the row marked **(default)** to reset it. Online characters retain their choices after signing out. **E** still performs the usual nearby interaction.

Right-click bamboo, a prawn trap or a mineable ore deposit and choose **x3** for three rounds. The original default gathers once. Each round earns its own items and XP. After recovery, other players have one second to claim the resource before your next round starts. Press **Esc** with menus closed or walk away to stop. Completed rewards and shared recovery timers stay in place. Set `rounds` to 2–10 on a timed, renewable resource interaction in `gameplay.ron` to enable this option.

For repeated gathering the panel above chat shows completed rounds without forecasting resource returns. Recipes and spellcasting without shared recovery also show an estimated finish time. The bar turns gold while a shared resource recovers and green during work. Click **Stop** to cancel the unfinished part without moving. Try **Dig red clay x3** on either clay bed west of the [Bagan entrance](http://127.0.0.1:4173/?start=bagan).

With enough ingredients for two or more rounds, right-click a crafting station and choose the recipe with a multiplier. For example, four bundles of bamboo offer **Weave basket x4**. Each round takes its usual time. Press **Esc** with menus closed or walk away to keep completed items and any unused ingredients. Other players can craft at the same bench. The original default makes one round.

To enable batches on a timed recipe in `gameplay.ron`, set `rounds` to a limit from 2 to 10. Include the inputs and outputs as direct `ConsumeItem` and `GiveItem` actions and omit shared resources and recovery timers. The server calculates the number of rounds from the scarcest ingredient and rechecks the recipe at each payout.

Cut bamboo beside the west quay, click the weaving table by the bridge and right-click a fisher in orange to sell the basket for 6 baht. Gathering and weaving grant Woodcutting and Crafting XP respectively. Walking away cancels unfinished work.

The first build needs Node.js 22 with npm and the following Rust tools. The CLI version must match wasm-bindgen in Cargo.lock.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

To measure browser travel latency locally, open [the timing preview](http://127.0.0.1:4173/?start=market&timings=1), press **M** and right-click a city. Every two seconds the panel reports Bevy updates per second, the 95th percentile interval between updates and separate world and HUD resolutions. Resizing the canvas or switching graphics presets starts a fresh sample. It resets the sample after a pause of one second or longer. It also shows the elapsed time from pointer input to route planning, the path search itself, the time from planning to WebSocket submission and the next browser animation callback. These are client timings. They exclude server confirmation and do not measure when the display finishes drawing. Reload without `timings=1` to turn the panel off.

For art and interface textures, refresh the page. After changing client Rust, run `./web/preview.sh --build-only` in another terminal and refresh. Restart the launcher after editing server code or world definitions so the server and client use matching data. The browser loads the three RON files over HTTP. F12 capture is native only.

To connect a native player to the same world use `SIAMSCAPE_SERVER_ADDR=127.0.0.1:7788 SIAMSCAPE_PLAYER_NAME=Mali cargo run`. To use an already running local server, launch with `SIAMSCAPE_EXTERNAL_SERVER=1 SIAMSCAPE_GAME_PORT=7777 ./web/preview.sh`. Override the preview port with `SIAMSCAPE_WEB_PORT`. The account service port defaults to the preview port plus 1000 and accepts `SIAMSCAPE_API_PORT`. Run `node web/check.mjs` against the preview to exercise nearby chat, all 21 skills, NPC movement, quest completion, shared gathering, cancellation, recovery and trading with eight test clients.

## Browser profiles and saves

The server saves each online character’s position and run energy every two seconds when either changes, and on disconnect. On Ctrl+C or SIGTERM, the world stops accepting connections and writes the complete state of every connected character and pending save. The preview waits for the world to exit. A failed final write gets two retries and a persistent error produces a nonzero exit status. A crash or forced kill can still lose movement since the last checkpoint. Movement and unfinished tasks stop on logout. If the saved spot becomes blocked, the server looks for a safe district entry, starting with the market. The server saves the whole character on disconnect and after progression changes. It retries failed writes while running and prevents a stale login while a final write is pending. Permanent storage errors or terminating the server during a failed write can still lose unsaved changes.

Character data includes item counts, private chest contents, pack layout, worn equipment, outfit, skill XP, training goal, XP display settings, private chat preference, ignore list, quest status and steps, map pin, flags, journal, location, run toggle and energy. Levels are calculated from XP. Market offers and proceeds use the same character ID. Chat, animations, camera position, UI panels, active bouts, follow targets and unfinished actions are temporary.

After an online disconnect, the client pauses gameplay and clears pending commands until the server restores the character. The browser retries every two seconds and reconnects after 12 seconds without a world snapshot. The initial district override only applies to the first successful join in that page. The server may still finish an action before detecting a lost connection.

The default preview builds and starts the backend and runs its migrations automatically. For a manually managed SQLite world, set `SIAMSCAPE_ACCOUNTS_DB` and run `laravel migrate --force` in `backend/` before starting the updated server. Account names are case-insensitive. Display names are unique within each account. The backend stores bcrypt password hashes (Laravel's `hash` module, `BCRYPT_ROUNDS` in `backend/.env`), recovery code digests and session digests. A strict HTTP-only cookie holds the browser session. The Rust server checks revocation and expiry every two seconds. The preview runs on loopback HTTP. Before hosting publicly, configure HTTPS, secure cookies, a trusted gateway with per-client limits, and database backups.

The account service issues a single-use world ticket lasting 30 seconds. Rust consumes it in SQLite before sending character state and rejects a second live session for the same character. The loopback native client can request a ticket with `laravel world:ticket NAME` in `backend/` for a separate native profile. To override the database path set `SIAMSCAPE_ACCOUNTS_DB` to the same absolute path for every component. The standalone JSON server and an external server started without this setting use the original development login.

To copy a pre-migration save, open the intended new character once, then disconnect it. Run `laravel world:characters` in `backend/` to find the new ID. Run `laravel world:import 1 Wayfarer` in `backend/` with that ID and the old name, then reconnect. This command reads `target/browser-players.json` or a file supplied with `--file=PATH`. It leaves the original untouched and refuses to replace progress.

### Reload the local Rust world

For a server-only change, build the replacement with `cargo build --locked -p siamscape-backend && cargo build --locked --no-default-features --bin validate-content` in a second terminal. In the terminal running `./web/preview.sh`, type `restart` and press Enter. A managed preview without a terminal also accepts SIGUSR2 on the Node gateway process.

The gateway checks the executable and validates content before requesting a save. If validation fails, a disconnected character still has a pending save, or a live character cannot be saved, the current world keeps running. Resolve the error and request another restart. On success the backend saves everyone, shuts down gracefully and exits with code 75. The gateway keeps HTTP running and launches the rebuilt backend on the same ports. Sign-in is unavailable for a moment, but sessions live in SQLite, so nobody is signed out. Browser clients reconnect with fresh tickets. Completed rewards, pins and positions persist. In-progress actions, timed runs and temporary world state reset, so finish those first.

A client or shared protocol change also needs `./web/preview.sh --build-only` and a browser refresh. Refresh after changing definitions so the client reads the same content as the world. Gateway changes require a full preview restart. The gateway never restarts an externally managed backend.

Run `node web/check-shutdown.mjs` after building both binaries to test with two connected characters. It starts its own preview on temporary ports and uses a disposable SQLite database. The check simulates a failed save, tests another movement command, then reloads the world and checks both characters after reconnecting.

The gateway forwards one account request at a time. The gateway can hold up to 32 waiting requests for six seconds each, with a separate four-second timeout once processing starts. If the queue fills, the form reports that the service is busy. The browser retries world tickets automatically. It never resubmits a registration form automatically.

To run the multiplayer suites without filling the preview database with test characters, launch a separate world and run the tests from another terminal.

```sh
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 SIAMSCAPE_GAME_PORT=7789 node web/serve.mjs
```

```sh
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-auth.mjs
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-unlocks.mjs
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-guardians.mjs
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-accounts.mjs
SIAMSCAPE_WEB_PORT=4174 node web/check-market.mjs
SIAMSCAPE_WEB_PORT=4174 node web/check-demo.mjs
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-chat.mjs
node --test web/check-world-link.mjs
SIAMSCAPE_WEB_PORT=4174 node web/check-region.mjs
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-dialogue.mjs --expiry
SIAMSCAPE_WEB_PORT=4174 node web/check.mjs
```

To test a burst of 20 new players, use a fresh isolated preview database. The check creates disposable accounts and verifies each ticket and character roster.

```sh
SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/check-arrivals.mjs
```

## Comparing skills

When players overlap each other or a stall, right-click once and scroll or use **Prev** and **Next** to cycle through targets under the cursor. Pickup pages come first, followed by the closest visible target. Hover an arrow to preview the next name. Check the name at the top before choosing an action. With no item selected, left-clicking a player walks to their position at the time of the click.

Right-click a player within 24 units and choose **Compare skills**. Green highlights the higher level in each pair. The server sends a snapshot of their skill levels only to you. Click anywhere or press Escape to close. The panel also closes when they leave range or sign out.

## Walking together

Right-click a nearby player's character and choose **Follow**. Their name turns green and the HUD shows who you are following. Press **Escape** with menus closed or right-click them again to stop. You can also click a destination, use WASD, or start an interaction to take control.

The server chooses the route. The browser keeps four recent positions for each nearby player and for your character while following. It draws movement between those positions on each frame, including camera motion. If updates pause, characters stop at the last confirmed position. Teleports and gaps longer than three ticks reset the trail immediately.

The server accepts a leader within 24 units and rejects loops. It routes you to their starting point, then follows their steps at your selected pace with a short gap. A leader who teleports or logs out leaves the follower behind. Following ends on reconnect and never changes your saved character profile.

To test with two characters, open [the south gate](http://127.0.0.1:4173/?start=chiang-mai&name=Guide) and [Rice Road](http://127.0.0.1:4173/?start=rice_lane&name=Walker) in separate tabs. In the Rice Road tab, look north towards the gate. Right-click Guide and select Follow, then move Guide through the gate.

## Music player

Click **Music** under chat. Choose **Canal at Dawn** to repeat it, or **Shuffle** to play from your unlocked tracks. Hover a locked song for a hint. Click its **Diary** row to open the matching task without changing your current pin or interrupting playback. Use **Track** or **Walk there** in the diary to follow the task. Earning the stamp unlocks the song on that character, including stamps from older saves. Playback starts off each session. **Volume** cycles through 30%, 60%, 10% and mute. **Stop** ends playback. Click the current track to pause or resume at the displayed time. The clock follows playback from the audio device. **Retry** appears if the file fails to load or the audio player cannot start. Use **Esc** to close the panel and keep listening.

| Track | Diary task |
| --- | --- |
| Canal at Dawn | Available from the start |
| Silk Shuttles | Collect silk in Ayutthaya |
| Lotus Bells | Ring Jade in Lamphun |
| Clay and Ember | Gather clay in Bagan |
| Tea Terrace | Pick tea in Sipsongbana |

Run `python3 tools/music.py` with FFmpeg installed to render the original scores. The `music` list in `assets/definitions/gameplay.ron` pairs each recording with its icon and optional diary action.

## Gestures

Players keep facing the direction of their last step, gesture or interaction. Someone entering the area later sees the same heading. A normal sign-out saves that direction for your next session.

Stand still and click **Wai** or **Wave** below the chat log to face the camera and perform a gesture. Right-click another player within 24 units and choose **Wai to** to turn towards them and bow. Nearby players see the same gesture. Walking, teleporting, following or starting work ends it. Gestures are unavailable during work or travel. A gesture in progress ends when you leave the game.

Click **More** beside Music or right-click any quick gesture to open the gallery, including **Cheer**. Hover a locked gesture to see the required quest. Click **View quest** to open its journal entry. **Perform** plays an unlocked gesture while you stand still.

| Gesture | Complete | Start |
| --- | --- | --- |
| Lotus dance | A Basket for Mali | Niran on the canal bridge |
| Big catch | The Mill Catch | Lek at Mill Bend |
| Drum roll | The Drum Run | Festival drum in Chiang Rai |

Each quest can grant a gesture through its optional field in `assets/definitions/gameplay.ron`, for example `emote: Some(reel)`. The server checks saved quest completions on every request. Returning characters with completed quests already have the rewards and starting a replay keeps them unlocked. The content validator checks for duplicate rewards and protects the three starter gestures.

## Meeting points

While online, right-click walkable ground within 18 units and choose **Mark for nearby players**. Everyone within 18 units of you sees a pink flag and a pulsing ring on the minimap. Click the ring to walk to the exact spot or right-click it to hide it for yourself. Marking ground leaves everyone’s current actions and saved quest pins alone.

Only the latest marker appears. It lasts 12 seconds and clears when you disconnect or move more than 36 units from the point. The server accepts one mark every three seconds per player.

## HUD

With the default shortcuts, open **Skills** with **1**. Read the current value above the slash and your base level below it. During a bout, Hitpoints and Prayer show current and maximum resources. Hover for XP details or click for the training guide. The footer shows your total level and XP. Use **2** for the pack, **3** for quests, **4** for Combat, **5** for worn equipment, **6** for Prayer and **7** for the spellbook. See the [HUD reference and design notes](docs/hud.md).

Right-click a side-panel tab and select a **Graphics** preset. **Full** keeps four-sample edge smoothing, shadows and the longest lighting range. **Balanced** keeps shadows and reduces the range of dynamic lights. **Fast** also turns off sun shadows and lights only the closest surroundings. Both lighter modes turn off edge smoothing. Lantern glow, camera range, world streaming and gameplay remain available in all three. This preference stays in the browser when local storage is available. Native sessions start on Full.

The browser renders the HUD at display resolution on every preset. On high-density screens, Balanced caps the 3D scene at 1.5 pixels per CSS pixel and Fast at 1. Full uses the entire display resolution. With no saved preference, browsers above 1.5× density start on Balanced and other browsers start on Full. For a controlled comparison, enter the market and press **L** once to hold night lighting. Switch presets without moving the camera and wait for a fresh timing sample after each change.

Right-click any side-panel tab to change its number key or move the whole row of tabs to the bottom. Select an unused digit to assign it, or choose an assigned digit to swap shortcuts. Hover a tab to see its current key. **Reset tab settings** restores the top row and default keys without changing XP preferences. Character saves include both settings when connected. Offline changes last for the session. Chat and dialogue retain their own number input.

The interface uses [Alegreya Sans](https://github.com/google/fonts/tree/main/ofl/alegreyasans) under the [SIL Open Font License](assets/fonts/OFL.txt). Run `python3 tools/lacquer.py` with Pillow to regenerate the wood, parchment, brass trim and buttons.

## Nearby, private and group chat

Open the [temple gym](http://127.0.0.1:4173/?start=yard&name=Anan) and [temple courtyard](http://127.0.0.1:4173/?start=temple&name=Dao) in separate tabs. Cyan dots on the ward map show other players.

Press **Enter** or click the chat bar to start typing. **Enter** sends and **Escape** cancels. Other players within 18 world units see your message above your character for five seconds and in their **Nearby** tab. **All** combines game events, nearby speech, private messages and group chat. The other four tabs show one stream each. Scroll the log or drag its brass handle to review older entries. Select the channel again to return to the latest message.

Right-click **Nearby** and select **Show overhead only** to keep new speech out of the log for this session. You can still speak and other players can still hear you. Right-click the same tab and select **Show speech in chat** to resume logging new speech.

Right-click **Game** and choose **Summarise work**. The tab changes to **Brief**. All and Brief show one item and XP summary per successful round of repeatable work. Level-ups, quest steps and errors stay visible. Right-click **Brief** and choose **Show full messages** to expand the original lines again. The server remembers the setting for each character.

Right-click a channel and choose **Search history**. Type part of a name or message to filter the last 32 entries per channel. The search stays local. Switch channels to reuse the query. Press **Enter** to see the newest match in context, or scroll first to choose the bottom result. **Escape** restores the latest messages. Both actions return you to any draft you started before searching.

Right-click any channel to clear its history from your screen, including its entries in **All**. Clearing **All** clears every channel. This keeps your draft, last private reply target, group membership and saved game journal intact. Saved game events may return on your next login.

In crowds, a message stays with the speaker’s name. The player selected in an open menu gets space first, then speakers, then the player you follow, group members, friends and visitors. When there is no room near a character, their overhead label hides until space opens up. With normal logging enabled, **Nearby** still shows the conversation. Within 24 units, hover a name, speech bubble or character to highlight the matching name. Left-click a character, name or speech bubble to walk to that player’s current position. Choose **Follow** for a moving target. Right-click a name or bubble to open only that player’s options. Right-click the characters themselves to browse a crowd, including players whose names are hidden.

Right-click another player within 24 world units and choose **Message**. The input shows the recipient. Switching tabs while typing preserves the draft and its destination. **Shift+Enter** opens the latest private conversation from any tab. On **Private**, Enter replies to the name shown in the input bar. Click a purple message to reply to that specific player. With no recipient, the Private tab never sends to Nearby. Messages appear only in the two participants’ logs.

After the first message you can continue across cities while both players stay connected. Right-click **Private** to choose **On**, **Receive from friends only** or **Off**. Friends only accepts incoming private messages and group invitations from characters on your saved list. It also applies to earlier conversations and teammates. You can still send messages, but a recipient outside your list cannot reply until you add them or change the setting. Existing group chat continues. Switching off closes existing contacts and prevents sending and receiving private messages. This setting is saved per character. Conversations end when either player disconnects. Select the player again after reconnecting, either nearby or through Friends. Display names can be shared by separate guest profiles, so delivery uses live player IDs.

Right-click a player or one of their chat messages and choose **Ignore**. Ignored characters remain visible in the world. Their nearby speech, overhead bubbles and meeting markers stop reaching you. Private messages and following stop in both directions. Your own nearby speech is still public. Earlier messages stay in your log. Recent messages can be used to ignore a speaker who has just signed out.

Right-click **Private** to review up to 16 saved entries and choose **Unignore** by name and entry number. This also works while that character is offline. The server matches characters independently of their display names. Choosing **Ignore** again on the same character tells you which list entry belongs to them.

The server accepts up to 80 characters per message, with a shared 900 ms delay across nearby, private and group messages. Chat stays out of character saves. Each client keeps up to 32 entries per stream until disconnect.

### Friends

Right-click a nearby player or a recent chat line and select **Add friend**. Right-click **Private** and choose **Friends** to see up to 12 saved characters. Each entry has a number so you can distinguish players who share a name.

Both players must add each other and enable private chat to see each other online. Click a green **Online** row to message that player from any city, even after reconnecting. Hidden and one-way contacts appear offline. Friends never share their location through the list.

Cyan dots on the minimap show other players. Right-click a dot within 24 units for player actions. Trade invitations appear within six units and the server checks account eligibility. Left-click still walks to the map point. When several players or resources overlap, scroll the menu or use **Prev** and **Next**. The white ring follows the chosen marker and the matching player name lights up when visible. **Walk to** uses the position when the menu opened. **Follow** keeps moving with the player.

A violet square on the rotating minimap identifies a mutual online friend within 50 units. Hover for a name and distance. Right-click to walk to their current spot or send a private message. Within 24 units you can also follow or invite them if you can lead a group. Use **Prev** and **Next** when markers overlap. Party symbols take priority while grouped.

Choose **Manage friends** to remove an entry, including while offline. Removal hides presence. An existing conversation stays open for that session. **Ignore** also removes the friend, ends contact and blocks messages. Unignoring does not restore the friendship.

### Group chat

Right-click a player within 24 units and choose **Invite to group**. The recipient can right-click **Invite!** to accept or decline. Invitations last 30 seconds and expire if either player moves out of range or the roster changes. The leader can invite up to four other players, one at a time. Wait two seconds between offers.

Select **Group** and press **Enter** to write. Switching tabs keeps the draft addressed to the same group. A roster change cancels an unfinished group draft. The server also rejects messages addressed to an old roster. Group messages reach members across cities and never appear in overhead speech.

On the minimap, a gold diamond marks the group leader and green dots mark other teammates. Hover to see a name and distance. Right-click to walk to their current spot, message them or follow within 24 units. Teammates outside the circle stay on its edge while their characters are still loaded nearby. Group chat continues across cities even when markers disappear.

For a moving meeting point, right-click **Group** and choose **Share live for 5 min**. Only current group members can see your in-game position. Click the **[Map]** message or right-click **Group** and choose **Live map** beside a name. The pink ring follows that player across cities. Click to teleport or right-click to walk to the current location. Travel targets a single spot, so use **Follow** once you meet up.

Sharing starts off. During sharing your Group tab reads **Live**. Right-click it and choose **Stop live sharing** to end early. A change in membership or leadership ends all live links. The server sends movement updates up to twice per second and discards sharing status on disconnect.

To meet in another city, right-click an interactive station or resident and choose **Share place with group**. You can also right-click **Group** and choose **Share my map pin** to share the current stop of a quest or training route. The server accepts one place per player every three seconds.

To meet away from a landmark, right-click **Group** and select **Share my spot**. The server sends your current in-game position once to the current roster. The marker stays there when you move. It shares the three-second cooldown with landmark links. Click a **[Map]** line to preview the route, then left-click the pink ring to teleport or right-click it to walk. The map uses the nearest safe landing. A new roster or leader retires these links and clears the spot marker.

For a quick meeting point, right-click **Group** and choose **Share Bangkok bank** or the equivalent for the nearest Lotus Chest. The menu uses straight-line distance and names the destination city before you share. Teammates receive only the public landmark. Your position, bank contents and quest progress stay private.

Click a **[Map]** line in All, Group or chat search to open that exact place on the chart. The city label distinguishes places with the same name. The pink ring shows the meeting point and the dotted route previews the walk. Your turquoise pin and current walk stay intact until you choose a destination. Right-click **Group** and select **Map** to revisit the latest share. Older links in chat stay usable until a membership or leadership change turns them into plain text.

Right-click **Group** to view members, select a teammate for a private message or **Leave group**. Disconnecting, turning private chat off or ignoring a teammate takes you out of the group. Leadership passes to the longest-serving remaining member. The group closes when fewer than two members remain. Group membership and history are temporary.

Leaders can right-click **Group** and choose **Manage members**. Use **Next** and **Prev** to select a teammate. Choose **Make group leader** to hand over control and stay in the group, or **Remove from group** to end that player's membership. Check the name before confirming. Both actions cancel pending invitations, clear the shared place and cancel unfinished group drafts. Reopen the menu if the roster changes.

## Headless server

Use `cargo build --locked --no-default-features --bins` to build the server and validator with Bevy math for navigation. This skips the rendering, windowing and audio dependencies. Run `cargo test --locked --no-default-features --bins` for the headless suite. The browser launcher uses the same headless build before compiling the Bevy client for WebAssembly. Plain `cargo run` still launches the native client.

The simulation advances in 50 ms steps. After a stall of a full step or more it drops the missed time so new activities cannot get credit for time before they began. Long stalls can therefore stretch an activity in real time. Each tick shares one encoded snapshot across viewing cells with exactly the same visible players, NPCs, work and hits. Inventory, quest and market updates still go to individual connections. Each connection has a separate writer with space for ten queued updates. If a connection falls further behind, the server disconnects it and the browser retries with a new ticket. Reconnecting restores saved progress and cancels unfinished work.

Completed actions and expired trials share one progress transaction per simulation step. The server still queues the individual state changes for each player. If that transaction fails, the server keeps the live state and retries each affected character individually at the next two-second checkpoint. A process crash before a successful retry can lose unsaved changes.

For click-to-walk, a clear path of up to 16 world units can start on the current tick. Other clicks use a background worker with 32 queue slots and one outstanding search per player. A full queue retries on the next tick. A search can add a tick or more to the start of a walk. The server discards results if the player has moved or changed destination.

The client and server plan walks in 16 × 16 tile pages. A step inside one page checks its local obstacles. A step across a boundary checks all intersected cells, including diagonal crossings. Local walks search up to 32,000 tiles. Walks longer than 128 world units use weighted A* and can search up to 64,000 tiles to find distant bridges. After 4,096 expansions, the search stops revisiting tiles as it settles them. This keeps detours around rivers affordable, though long routes can be slightly longer than the shortest path.

Run `cargo test --locked -p siamscape-world mixed_walks -- --nocapture` to time 640 walks and verify their segments against world collisions. Compare timings on the same machine and map, with other builds idle. The timings measure route planning alone.

Run `node web/check-routes.mjs` with the same isolated preview variables described below. Sixteen characters start in Hatyai. The check records snapshot intervals during a burst of regional walks and verifies that stopping, redirecting and teleporting override earlier clicks. A second pair checks the approach to Fresh Limes in Chatuchak. A witness sees the shopper stop within reach of the counter while leaving space for Mae Som, and the shopper receives Thieving XP.

The server and client read character rigs from `prefabs.ron` to identify stationary residents. At a crowded counter, the route planner looks for an open spot along the same edge, preserving interaction distance. Map landings and guide walks also prefer a free spot. If space is tight, the usual reachable spot still works. A player can deliberately walk through a resident. Players and moving patrols do not reserve space. After 200 ms at rest, nearby players sharing a spot can appear up to 2.5 units apart from their server positions. When space runs out, extra visitors share the least crowded spot they can reach within those 2.5 units. Your own spot stays clear whenever another legal spot exists. Right-click a shared spot and scroll to choose a player. Minimap dots, interaction ranges and walking to a name still use server coordinates.

For a visual check, set `SIAMSCAPE_WEB_PORT` and `SIAMSCAPE_ACCOUNTS_DB` to an isolated test preview’s port and database. Run `node web/preview-crowd.mjs --market` and open the printed link. The 36 test visitors gather at Chatuchak for just over two minutes. Right-click a group and choose **Next** to check that the highlighted name and actions change together.

Run `node web/check-cells.mjs` on an isolated test preview to walk across a viewing cell boundary during a bamboo harvest, check that a player in Bagan no longer sees Buffalo Bend, and verify that the returning player sees depleted bamboo. Start with the bamboo available.

Run `node web/check-crowd.mjs` against a fresh test preview with `SIAMSCAPE_WEB_PORT` and `SIAMSCAPE_ACCOUNTS_DB` set to the preview’s port and test database. Twenty disposable demo characters cast Lotus Dew ten times each. The check verifies uninterrupted snapshot sequences, private rewards and saved balances while connected. It prints the intervals between received snapshots on reward ticks, including gateway and client scheduling time.

## Native client

Start the backend, which runs the world on `127.0.0.1:7777`, in one terminal:

```sh
cd backend && cargo run -- migrate --force && cargo run
```

Start one or more clients in another terminal:

```sh
cargo run
```

The server listens on `127.0.0.1:7777` by default. Set `SIAMSCAPE_BIND` to expose another address, then point clients at it with `SIAMSCAPE_SERVER_ADDR=host:7777`. Set `SIAMSCAPE_PLAYER_NAME` per client to choose a name. For two clients on one machine, run `SIAMSCAPE_PLAYER_NAME=Second cargo run` in a second terminal. `SIAMSCAPE_ACCOUNT_ID` selects the saved progression key; by default, the player name is used. The server writes state to `data/players.json`, or to `SIAMSCAPE_SAVE_PATH` when set.

## Skills and assignments

Click the **XP** orb beside the minimap to show or hide the tracker. Right-click it to choose **Total XP**, **Session XP** or any skill. A skill shows its current level, lifetime XP, and progress toward the next level. **Detailed drops** gives each skill its own progress bar. **Group drops** returns to one total and a row of skill icons per action. **Hide XP drops** silences the floating notifications while the tracker and chat keep updating. Each character remembers the selected view, tracker visibility and drop preference.

Right-click **XP** and choose **Left**, **Centre** or **Right**. Reopen the menu to choose **Compact**, **Normal** or **Large**. Both choices show the tracker and save to your character. Compact keeps the skill bar and hides the extra progress line. The centre tracker moves below the scoreboard while sparring and leaves room underneath for XP drops. Session XP starts at zero on login or reconnect. **Reset session XP** clears the session total, per-skill gains and the rate timer. It leaves skill levels, saved XP and goals untouched.

Press **1** and hover a skill to see total XP, the next threshold, XP remaining and progress within the level. The turquoise line shows how much XP you earned in that skill this session. After one minute, skills with gains also show XP per hour and an estimated time to the next level. The average includes travel and idle time. Level 99 keeps the rate and omits the time estimate. The **Session XP** counter shows your combined rate across skills.

Click a skill for its training guide and XP table. Select a future level in the table to track a goal and see how many successful actions each available method would take. Use **Clear goal** in the guide to remove it. Close with **Esc** or **X**. The shared level curve reaches 99 at 13,034,431 XP. A brief notification groups recent XP gains for each skill. Level-ups stay visible for six seconds and show newly unlocked actions. Right-click training stations for alternate actions. At level 2 (83 XP) Woodcutting yields two bundles from mature bamboo, Crafting lets you weave two baskets together, Fishing lets you trade a basket for four prawns at a trap, and Cooking lets you fry one prawn with basil for two servings.

A gold diamond on Skills means you have new unlocks. Click a marked skill to see its first unread page. Each **NEW** label stays until you leave that page. Your character remembers the other unread entries across sign-ins, even with XP drops muted.

Skills with level requirements have an **Unlocks** tab. Hover a skill to preview the next unlock. Open the tab to see which activities, prayers and spells become available at each level. Choose **Set goal** on a locked entry to track the XP remaining. Available entries link to the map, prayers or spellbook.

Set `requirement: Some(("fishing", 2))` on an interaction in gameplay.ron to gate it by skill level. The guide reads its XP, ingredients and rewards from the action list. Set the same `resource: Some("catch")` on alternative methods that should share a reservation and cooldown on one object.

| Location | Training |
| --- | --- |
| South market | The heavy bag trains your selected equipment style and Hitpoints. Right-click for Strength, Defence or Agility drills. The straw target trains Ranged. |
| Market stalls | Swipe basil for Thieving, then cook it at the Street Wok or take it to the temple mortar for Herblore. |
| Canal | Gather bamboo for Woodcutting, weave it for Crafting, check traps for Fishing or look for tracks for Hunter. |
| Temple grounds | Use the lotus shrine for Prayer. The writing desk offers Magic, Runecraft and Fletching. |
| Temple workshops | Prospect for copper, smelt it for Smithing or tend the kiln for Firemaking. |
| Slayer | Right-click the temple notice to take an assignment. Pacify the blue river spirit north of the board. Each assignment pays once and can be repeated. |

Press **4** to choose which skill to train. Punch, Kick and Block train Attack, Strength and Defence respectively. Equip Muay Thai Wraps from the pack to switch to Jab, Hook, Guard and Balanced. Press **5** to take the wraps off. Each category remembers its last selection.

For **Ranged**, right-click Somchai at the [Market Gym](http://localhost:4174/?start=gym) or Kru Dao at the Temple Gym. Buy Festival Bands for 8 baht. Open the pack with **2**, right-click the bands and choose **Wear**. In Combat, **Glide** gives all style XP to Ranged. **Shelter** splits it between Ranged and Defence. Both use a golden ring of light and gain one power every two Ranged levels after level 1. Against Somchai, Shelter awards 17 Ranged, 17 Defence and 12 Hitpoints XP. Switching from wraps clears their queued special. An active autocast takes priority until you select a style.

The strip below the combat category shows the selected skill, its level and XP to the next level. Hover another style to preview it. Move away to see your current choice again. Balanced shows three meters in order from left to right for Attack, Strength and Defence. Each meter shows progress through the current level and turns gold at level 99. Right-click a style to inspect exact XP remaining and open a training guide without selecting the style.

The [Market Gym](http://localhost:4174/?start=gym) is a short walk from Chatuchak. Press **4** for Combat, select Kick and press **E** beside Somchai. Other players see the chosen animation. Equip the wraps for Hook, Guard and Balanced. Balanced alternates its animation each turn you attack. Each style can define an optional `icon` in `gameplay.ron`. Run `python3 tools/styles.py` with Pillow to rebuild the combat sprites.

**Balanced** divides melee XP across Attack, Strength and Defence. The heavy bag gives 4 XP to each, plus 5 Hitpoints XP. A win against Somchai gives 12 Attack, 11 Strength, 11 Defence and 12 Hitpoints XP. Check the Skills guide for each share. With four styles visible, Spellbook and the manual turn button share the row beside Auto retaliate.

Auto retaliate starts on. With it off, click Strike or Cast for each turn after the opener. With Muay Thai Wraps equipped, click the green special bar or the fist orb to queue four extra points of damage for one turn per bout. Click either control again to cancel. You can queue the opening turn before approaching the trainer. That choice survives signing out and stays queued if the trainer is busy. A successful start transfers the charge into the bout. Gold petals mark the charged turn for nearby players.

Removing the wraps or selecting autocast clears a queued opener. Equipping wraps during a melee bout makes an unused special available. Swapping gear cannot restore a spent special. Each hit grants XP to the style selected when it lands, plus separate Hitpoints XP. A style change only affects later hits. The wraps special is unavailable while autocasting.

Try a practice bout with Somchai at `?start=gym` or Kru Dao at `?start=yard`. Press **E** near the coach and **P** to toggle your selected prayer. Press **6** or right-click the lotus orb to choose a prayer. Lotus Ward is the default. Higher Prayer levels unlock stronger wards, bonus damage and healing. Click a prayer during combat to activate it or switch, and click it again to turn it off. Health and charges reset each bout. Walking away cancels the bout. You keep XP earned before a retreat, defeat or disconnect. Only wins grant items and baht.

Cook Pad Kra Pao at the market wok before heading to the gym. During a bout, press **2** to open the Pack and click the meal to recover up to 6 HP. You can eat again after four turns. The server checks your health and inventory, and a meal stays spent if you walk away. Outside a bout you can still select the dish for quest deliveries.

At Attack level 2, right-click Kru Dao and choose **Take the endurance test**. Both challenges share the same trainer and recovery time slot. Winning the endurance test earns 10 baht and 95 style XP plus 30 Hitpoints XP. Balanced divides the 95 into 32 Attack, 32 Strength and 31 Defence.

To try a delivery, talk to Niran on the bridge, weave a basket and find Mali in red in the market.

## Market conversations

Open [Chatuchak Exchange](http://127.0.0.1:4173/?start=exchange) and click the orange Woven Shawls stall on the east side of the lane to speak to Bua. Choose a reply by clicking it or pressing its number. Space returns from a follow-up answer. Esc, Goodbye or moving with WASD closes the conversation. On green stalls, right-click and select **Talk** to buy basil instead of taking it.

In **Silk and Basil**, accept Bua’s request, prepare one jar of balm at the herbal mortar west of the market, then return to Bua. The Herblore skill guide has Walk buttons for both destinations. Bua pays 18 baht and 55 Herblore XP once. Press **3** outside a conversation to select a quest and read its current step. Gold marks active quests and green marks completed ones.

## Controls

- Click **Skills**, **Pack** or **Quests**, or press **1**, **2** or **3**. Hover over an item to read its description. Drag to swap stacks. Hold **Shift** while dragging to insert a stack at the highlighted slot and shift its neighbours along. Empty slots always move just the dragged stack. Right-click the Inventory tab to save **Swap** or **Insert** as your default. Shift temporarily reverses that choice. Release outside the grid or press **Escape** to cancel. Each character keeps their layout between sessions. When you carry more than 28 item types, click the page arrows or hold a dragged item over an arrow to turn the page.
- **Combine ingredients** by clicking one item in the pack and then a green slot. Select a recipe to walk to its station and make one or a batch. **Map** pins the station for teleporting. Try river prawn with holy basil, or bamboo with mulberry paper for two different workshops. The server checks the recipe on arrival.
- **Click an item**, then a person or station. Try holy basil on the wok, bamboo on a weaving table, or a finished dish on Mae Som during her delivery step. The hover label shows the action or missing requirement. Choose from a menu when several recipes are available. Click the item again or press **Esc** to cancel.
- **F12** saves a screenshot to `target/market.png`.

- The gold arrow changes to a gloved hand over an interaction. The label beneath the district shows the default action and how many additional interactions are available by right-click. A red X marks an action and a white X marks walking. World clicks and right-click menus use the point where you pressed, even if the cursor moves again before the next frame. Inventory drags use the slot where you release.
- **Left click** on the ground or ward map to walk around obstacles. The white circle marks your position, the diamond shows where the camera faces and gold marks interactions. The dotted trail follows the current route toward the red destination flag. Click the compass to face north.
- The skill guide shows pack counts for each ingredient. For example, **1/2 Bamboo Bundle** means you need one more bundle to weave a pair of baskets. Choose **Supplies** beside a workshop recipe to pin its next missing ingredient. The pin checks your pack after each action and points to the workshop once you have enough for one round. You can gather the materials without starting the associated quest.
- Open a skill guide and choose **Map** beside a training method to pin the closest listed location by straight-line distance and open the chart. **Walk** goes there directly on foot. Quest reward entries use the next objective and show XP already earned once complete. There is one shared pin for quests and training. Click the object on arrival to start training. Walk routes adjust as a moving resident comes into view. For a distant resident the diamond initially shows their usual starting point. Teleporting to the pin uses their current position on the server, even before the area loads. You still need to talk to them, and they can keep walking.
- **Left click** a person or object to approach and use its default action.
- **Right click** to see available actions. Left click a choice to select it. **Examine** prints a description in the journal. **Walk here** uses the ground under the pointer. Press **Escape** or click outside to dismiss the menu.
- **Left / Right** rotate the camera. **Up / Down** raise and lower the viewing angle.
- **L** cycles through night, daylight and the shared clock. This preview changes only your view. The server starts at 16:45 and a full day lasts 32 real minutes. Solo play uses the time since launch.
- **WASD**: optional direct movement
- Drag with the middle mouse button to orbit and tilt. Scroll over the world to zoom.
- Scroll over the journal, diary, collection log, skill guide, pack or spellbook to turn pages. Scrolling stops at either end. Scroll over chat to read older messages.
- **E** near an interactable: use its configured action

## Content architecture

World objects with character rigs can specify `patrol: Some((speed: 1.5, pause: 2., points: [(32., 12.)]))`. Each resident follows the listed X/Z points in order and returns home, pausing in seconds at each stop. The checker tests every leg for collisions. The server streams live positions and pauses a walking resident during dialogue. Try [Malee in Chiang Mai](http://localhost:4174/?start=chiang-mai). Players turn to face their speaker. Nearby clients see the resident turn to the visitor with the lowest session ID when several people are talking. Only the resident ID is shared alongside the visitor, so dialogue choices and quest progress stay private. Goodbye, movement and disconnect release the visitor’s hold. Each hold expires after one minute so an idle browser cannot keep a resident in place indefinitely.

Run `python3 tools/skills.py` and `python3 tools/pointers.py` to regenerate the icons with Pillow. Run `python3 tools/workshop.py` to regenerate the temple and training props.


- `src/content.rs`: shared schemas and definition loading
- `src/world.rs`: generic prefab rendering and world setup
- `src/game.rs`: generic movement, camera, interaction, and action dispatch
- `src/ui.rs`: classic MMO-style HUD driven by current game state
- `tools/hud.py` draws the HUD frames and inventory symbols in `assets/ui`. Regeneration requires Pillow. The game loads the supplied PNGs directly. An item's optional `icon` field selects its texture.
- `src/protocol.rs` and `src/network.rs`: newline-delimited JSON client protocol and Bevy networking
- `src/follow.rs` tracks the steps between a follower and their leader.
- `src/interest.rs` groups dynamic objects by chunk and prepares local snapshots.
- `src/social.rs` routes local speech, private messages, and ignore requests. The server keeps recent speaker identities in memory for each session and stores the ignore list with character progress.
- `src/delivery.rs` handles ordered snapshot and private message delivery on each connection.
- `world/src/lib.rs`: authoritative movement, collision, player snapshots, interaction range checks, and content-defined player state changes
- `assets/definitions/gameplay.ron`: skills, items, quests, and interaction action lists
- `assets/definitions/prefabs.ron`: reusable low-poly models assembled from primitive parts
- `assets/definitions/world.ron`: placed objects, prefab IDs, and interaction IDs

To add a market stall, NPC, landmark, skill, item, quest, or interaction, edit the definition files and restart the game. World objects can select a prefab, interaction, and collision radius. Interactions compose generic actions such as `ShowMessage`, `GiveItem`, `GrantExperience`, `StartQuest`, `AdvanceQuest`, and `SetFlag`. Their IDs are checked against the catalogs.

For a lantern, add `lamps: [(kind: Paper, position: (0., 2.4, 1.), size: 0.76, lumens: 55000.)]` to the prefab. Positions are relative to the model origin. Use `Window` for a pane facing local +Z, `Flame` for a warm glow or `Spirit` for a blue glow. Omitting `lumens` keeps the glow without adding a point light. The optional `reflection: true` adds a ripple on the water plane. To move it clear of a quay, set a local X/Z offset such as `reflection_offset: (0.59,0.)`. Lamps and reflections follow the full model when roofs cut away.

For moving lights, put the same `lamps` list inside an individual `idle_parts` or `recovery_parts` entry. Set the lamp position relative to that moving model. The candle on Sukhothai’s krathong rocks with its basket while the ripple stays flat on the pond. The light and ripple disappear when the float finishes its crossing or its chunk unloads.

For a tall prefab, define `sight_boxes` in local coordinates. Each box uses `(bottom_center_x, bottom_y, bottom_center_z, width, height, depth)`. When a box blocks the view of the player, the client shows the optional `cutaway_model` or hides the scenery until the camera clears it. For interactive scenery, use `cutaway_pick_box` in the same coordinates for the exposed counter. It replaces both the primary and extra click boxes while the model is lowered. The validator warns when an interactive cutaway still uses the full click area. Collision and server state stay unchanged. Rebuild the model pairs with `python3 tools/ward.py` and `python3 tools/market.py`.

A hillside stops the pointer at the first visible slope or summit. Hover, left-click and right-click share this limit. Terrain also hides overhead labels, quest books, dropped items and rally flags on the far side. Minimap markers remain available for navigation.

Players and residents with a character rig use the visible meshes under the hips for pointer hits. This includes clothing, hats and worn items. An outstretched arm is clickable and gaps between limbs let you target scenery behind them. Held work props, flying rings and spell effects sit outside the skeleton and never take a click.

For resources with a `depleted_model` or separate stall stock, clicks and hover use the triangles of the currently visible meshes, including moving parts. Hidden variants do not block clicks. The label and quest book follow the visible height. Movement still uses the authored collision radius.

Set `duration_ms` on an interaction to reserve the object for that action until the player finishes. Set `working` to a progress label and `recovery_ms` to the delay before reuse. A prefab can supply a `depleted_model` GLB to display during recovery. Reservations and recovery are shared among connected players. They reset when the world server restarts.

Journal guidance is optional. In `gameplay.ron`, set a quest’s `start_at` and each step’s `at` to world object IDs wrapped in `Some(...)`. List the item IDs required by the step in `needs`. Define each item once in that quest’s `supplies` list with its `item`, source object `at` and any ingredients in `needs`. List ingredients before the recipes that use them. Each ingredient check requires one item. See `first_load` for an example. The validator checks references and ordering. Quest rewards and progress remain governed by server interactions.

An interaction can open a conversation with `dialogue: Some((speaker: "Bua", text: "...", choices: [...]))`. Each choice has a label and either an `Ask("...")` reply for local dialogue or an `Act("interaction_id")` reply for a gameplay action. A choice can include `when: Some(("silk_balm", "started"))`. The states are `new`, `started` and `completed`. The server validates the chosen action against the object, quest state and distance. Keep rewards inside the relevant quest step. See `talk_08` in gameplay.ron.

Pack actions use the existing `ConsumeItem` costs, including those inside an active quest step or a visible dialogue choice. Set `confirm_use: true` on an item to require a second click when using it from the pack. Baht has this enabled. Actions still run through the normal server checks.

Solo and multiplayer share `src/actions.rs`. Use `ConsumeItem` to deduct ingredients. If a cost cannot be paid, all changes from the interaction roll back. `AdvanceQuest` requires a matching `quest_id` and `step_id`. Its optional `on_advance` list runs only when the step advances. See `greet_mae` for a one-time reward.

Set `SIAMSCAPE_CONTENT_DIR` to load a different definitions directory in native builds. The web preview uses `assets/definitions` by default.

In `world.ron`, set `interaction: Some("greet_mae")` for the default action, `alternatives: ["ask_mae"]` for additional menu entries and `examine: Some("A local cook.")` for an optional description. Menu labels come from the corresponding prompts in `gameplay.ron`. The server checks each requested action against the selected object's list and the player's distance.

Run the content checker without opening a graphics window:

```sh
cargo run --no-default-features --bin validate-content
```

Run `python3 tools/market_lane.py` to rebuild the lantern garlands and inlaid stone paving. Run `python3 tools/market.py` to rebuild the four 3D market stalls and exchange counter. The exported GLB files are loaded directly by Bevy. Set `model` on a prefab to select a GLB scene and `pick_size` to define its local clickable width, height and depth. For offset parts, add `extra_pick_boxes` entries in the form `(x,y,z,width,height,depth)` using the local bottom centre. The Mill Bend lift nets use separate boxes for the handle and mesh. All parts keep one menu entry and the same approach point. The herb stalls offer basil and Thieving XP. To test the starter quest, speak to Mae Som, collect basil, cook at the street wok and return to Mae Som. Silk and fruit stalls offer browsing.

Run `python3 tools/characters.py` for the player and vendor, and `python3 tools/ward.py` for houses and palms. The generators share `tools/geometry.py`, which indexes the geometry and smooths normals across shallow angles. Python 3.9+ and rustc are required to regenerate the models. The exporter compiles `tools/shade.rs` in target to bake ambient occlusion into the vertex colours. The game loads the supplied GLBs directly. Character prefabs supply body, arm, thigh and shin meshes. Optional `head`, `forearm` and `foot` meshes rotate about the neck, elbow and ankle. Export these meshes relative to their pivots using `save_joint` in the character generator. Walking uses distance travelled, with independent knee and ankle motion. Other players interpolate between position snapshots.

Set `motion: Lift` on a timed interaction to reuse the trap-lifting animation. Other options are `Weave`, `Stir`, `Bow`, `Drill`, `Study`, `Gather` and the default `Reach`. These are visual gestures. The world server controls timing, reservations and rewards. Each client uses the job's remaining time to follow the same gesture, even when joining halfway through an activity.

To give a timed activity a visible prop, add `prop: Some((model: "models/work-creel.glb", grip: Both, pitch: 0.0))` to its interaction in `assets/definitions/gameplay.ron`. Use `Left` or `Right` for a single palm. Models face local +Z with +Y up. Pitch is in radians around the handle axis. For `Both`, centre the model between the palms and place grips at ±0.27 along X. The rig adjusts the shoulders to keep a fixed grip while lifting. The prop disappears during recovery, cancellation or movement away from the job. Inventory and worn gear stay independent. For a two-handed prop, set `turn: 1.12` to rock it about the grip by up to 1.12 radians in time with the hands. Run `python3 tools/work_props.py` to regenerate the fishing gear, basket, paper screen, field book, ladle, herb bundle and harvest props.

Run `python3 tools/landscape.py` to rebuild the ground cover and quay paving. The shared `tools/surfaces.py` generates seamless stone and timber textures and embeds them in the GLB files. Use `long_skirt: true` with the narrow leg lining for characters in long garments.

Run `python3 tools/canal.py` to regenerate the boats, quays, bridge, traps, ripples, lotus plants and orchard groves. A prefab with `floating: true` rolls and bobs in place.

Run `python3 tools/temple.py` to rebuild the hall, courtyard, chedis, handcart and flowering trees in `assets/models/`. Some small set dressing and ground layout remain generated blockout geometry. The server and client share a grid route planner. Each blocked rectangle in world.ron uses minimum X, minimum Z, maximum X and maximum Z. Production login and combat beyond practice bouts remain future work. When no server is available, the client keeps local interactions enabled for solo iteration.
