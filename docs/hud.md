# Siamscape interface notes

The reference screenshots show a compact side panel and a fixed set of controls around the world view. These notes distinguish reference behaviour from features available in the prototype.

Start with the [fourteen desktop controls](#desktop-hud-reading-guide) or [how to get help without losing your place](#getting-help-without-losing-your-place). Follow [a click](#how-a-click-becomes-an-action), [a private reply](#chat-and-privacy), [a training reward](#what-happens-when-the-player-is-busy) or [a keyboard shortcut](#which-control-receives-the-input). The examples below distinguish the standard desktop interface from optional client features.

| Area | Reference behaviour | Siamscape implementation |
| --- | --- | --- |
| [Interface](https://oldschool.runescape.wiki/w/Interface) | Inventory, skills, quests, equipment and combat share the side area. Other panels include prayer, magic, social controls and settings. | Seven icon tabs share one cabinet. Hover for names and shortcuts. The bout panel and the Prayer orb both control the saved prayer. |
| [Skills](https://oldschool.runescape.wiki/w/Skill) and [total level](https://oldschool.runescape.wiki/w/Stats) | The upper number shows the current value, the lower the underlying level. XP details are available on hover. | Three columns of seven. Hitpoints and Prayer show remaining and maximum resources in a bout. Elsewhere both numbers show skill level. Hover for the exact threshold, click for activities, travel and goals. The footer includes total XP. |
| [Combat options](https://oldschool.runescape.wiki/w/Attack_style) | Gear category determines available styles and which skill gains XP. The last choice is remembered per category. | Unarmed has three styles. Hand wraps add a fourth that shares XP. The server validates the active category and uses the selected style when awarding the melee portion of training XP. Existing skill IDs remain stable. |
| [Combat level](https://oldschool.runescape.wiki/w/Combat_level) | Combine the defensive base with the strongest contribution from melee, Ranged or Magic. Round down at the end. | Calculated from saved skill XP. New characters start at level 1 in Hitpoints. The gym grants additional health for a bout. |
| [Auto retaliate](https://oldschool.runescape.wiki/w/Auto_Retaliate) | Controls automatic responses to an attack. | Bouts begin by mutual interaction. With automatic responses off, the opening turn still happens. Click Strike to queue each following turn. The wraps grant one special per bout. |
| [Chat](https://oldschool.runescape.wiki/w/Chat_interface) | Filters separate game messages, nearby speech, private conversations, channels and trade. The send channel may differ from the displayed filter. | All merges Game, Nearby, Private and Group. A draft keeps its original recipient when filters change. Shift+Enter opens the latest private conversation. Group is invite-only and supports five players. Chatuchak uses exchange listings. Nearby requests appear in Game chat and the sender’s player menu. |
| [Inventory](https://oldschool.runescape.wiki/w/Inventory_slot) | A 28-slot inventory limits what can be carried. | Four columns of seven stacks per page. Hover for a description and exact count. Additional pages keep larger inventories accessible. Preserves existing item storage, drag, swap, combinations and equipment. |
| [Minimap](https://oldschool.runescape.wiki/w/Minimap) and [XP drops](https://oldschool.runescape.wiki/w/Update%3AXP_Drops%2C_Jad_Pet_%26_Slayer) | Compass, world map, XP control and status orbs share a corner. The orbs show health, Prayer, run energy and special energy. | Circular local map, rotating compass with four camera directions, globe for region travel, four status orbs, configurable XP tracker and optional XP drops. |
| [Quick prayers](https://oldschool.runescape.wiki/w/Quick_prayers) | Choose a prayer set through a context menu and toggle it with a click. | Pick one quick prayer from the Prayer tab. The character remembers it between sessions. |

## What happens when the player is busy

Imagine finishing a practice bout with the pack open. A single reward can change several skills, unlock an activity and advance a goal. The player has a few seconds to read the XP drop, but might only check the new activity after the next bout.

### From a reward to an unread unlock

1. **Show the gain immediately.** The [XP display controls](https://oldschool.runescape.wiki/w/Update%3AXP_Drops%2C_Jad_Pet_%26_Slayer) let players combine simultaneous gains into one number with several skill icons. The counter can stay on a chosen skill, follow the most recently trained skill or show the total. A combined reward can therefore exceed the change on a pinned counter.
2. **Leave a way back.** The [Skills change log for 4 March 2026](https://oldschool.runescape.wiki/w/Skills#Changes) describes a chat prompt, a glow on the Skills tab and a highlight on the affected skill. The guide groups unlocks by level and indicates whether the player meets other requirements. Reaching the level alone may leave another requirement outstanding.
3. **Let the player choose interruptions.** The same change log records a later option to show unlock details in a pop-up. [Settings](https://oldschool.runescape.wiki/w/Settings) also documents how to suppress the interrupting interface while keeping other feedback. Older screenshots can show a different level-up flow.

In Siamscape the [XP tracker](../src/xp.rs) gives a normal gain three seconds and a level gain six. Muting drops still counts session XP. A steady gold diamond on Skills and the affected tile marks new unlocks even when drops are hidden. A level without new content leaves the grid unchanged.

Click a marked tile to open the [guide](../src/ui/guide.rs) at the first unread page. The **NEW** labels remain while the page is open. Only the visible entries count as read. Right-click **View guide** to go straight to training instead. The server saves unread activity, prayer and spell IDs with each character. Signing back in restores outstanding markers without replaying XP drops. Older saves start with an empty unread list.

**Acceptance check.** With drops hidden and the pack open, earn unlocks in two skills. Wait ten seconds. Open one guide, return to the grid and verify the second marker remains. A restored character's existing XP should never generate fresh markers.

### Which information survives a filter?

| Situation | Wiki behaviour | Proposed Siamscape check |
| --- | --- | --- |
| Repeating a gathering action | The [Game filter](https://oldschool.runescape.wiki/w/Chat_Interface#Filters) can suppress routine reports while retaining important alerts and levels. All respects active filters. | Right-click Game and select **Summarise work**. Check a trap and verify one line per catch in both Brief and All. Right-click Brief and select **Show full messages** to recover the original entries. |
| Looking for a particular speaker or topic | The [public chat filter](https://oldschool.runescape.wiki/w/Chat_Interface) can restrict incoming lines to a phrase. | Keep live filtering distinct from Siamscape's existing **Search history**, which navigates past messages. Test with a new message arriving while reading an old one. |
| Waiting for a sale away from the counter | The [Grand Exchange](https://oldschool.runescape.wiki/w/Grand_exchange) reports offer changes through chat. Offer history and collection remain available separately. | Have a second character buy a listing while the seller is fishing. The seller receives the sale in All and Game, even in Brief mode. Clear chat, reconnect and check the reminder against **My offers**. Collect the baht and verify the next sign-in omits the reminder. |
| Reviewing valuable finds | [Settings](https://oldschool.runescape.wiki/w/Settings) separates a value threshold for chat alerts, collection log notices and optional loot tracking. | Keep reward history independent of chat preferences. A player who spends or sells a reward should still be able to see where it came from. |

In Siamscape the [chat history](../src/chat/history.rs) builds summaries from repeatable activity definitions. Only complete matches are condensed. If a level notification splits a receipt or the saved journal starts mid-reward, the original lines stay visible. Search uses the current display mode. Switch to full messages to find a phrase from a hidden line. Each saved character has an independent display preference.

### When a visible panel lets input through

The [display settings](https://oldschool.runescape.wiki/w/Settings) separate transparency from permission to click through chat. They also provide separate chat colours for opaque and transparent backgrounds. Only certain windows support moving or resizing, including the newer skill guide. These options matter when comparing the same HUD at different window sizes.

For a browser layout, test an empty patch of chat over walkable ground, then a player name, the scrollbar and the text input at the same camera angle. Only the empty patch should allow walking when click-through is enabled. Test light paving and dark water behind the same message before choosing text and shadow colours.

The wiki labels several [overlay controls](https://oldschool.runescape.wiki/w/Settings) as mobile or Steam features. Examples include minimap zoom under the pointer, loot history and ground-item labels. An item's remaining lifetime and the time until other players can see it are separate timers. If Siamscape adds shared ground items, the server should determine visibility and expiry before the client draws either timer.

## Desktop HUD reading guide

The [interface overview](https://oldschool.runescape.wiki/w/Interface) groups fourteen controls around the side panel. Several lead to more than one view. For example, someone looking for a quest opens Character Summary, then the quest list. The table groups the controls by what the player is trying to do.

| Player task | Reference controls | Siamscape equivalent |
| --- | --- | --- |
| Change how the next turn plays out | Combat Options, Prayer, Spellbook | [Bout feedback](#reading-a-bout), [styles](#from-a-combat-style-to-a-skill-guide), [Prayer](#prayer-and-charge-costs), [Magic](#spellbook) |
| Check progress or pick a task | Skills, Character Summary | [Skill guides](#from-a-combat-style-to-a-skill-guide) and Quest journal. Character and Diary share the journal. The diary has one task for each city. |
| Use or inspect possessions | Inventory, Worn Equipment | [Pack slots](#what-counts-as-a-slot) and equipment preview |
| Find or contact another player | Chat-channel, Friends List | [Chat and privacy](#chat-and-privacy), group roster, ignore list and minimap markers. Right-click Private for the saved friends list. |
| Manage the session | Account Management, Logout, Settings | Browser account controls and [tab preferences](#tab-shortcuts). No world switcher. |
| Perform or listen | Emotes, Music Player | Open **More** for the gesture gallery or **Music** for the track list under chat. |

The world remains a separate input surface. See [minimap and orbs](#reading-the-corner-of-the-screen), [world actions](#world-actions-and-recovery) and [destination flag](#walking-and-the-destination-flag). The [layout notes](#how-controls-share-the-screen) cover temporary interfaces and keyboard focus.

### Getting help without losing your place

A player sees a prawn trap across the canal. They may want to learn what it produces, find another trap, or actually check it. These intentions can start on the same object. The desktop HUD distinguishes them by what the player selected **before** clicking.

| What the player knows | OSRS Wiki behaviour | Siamscape today |
| --- | --- | --- |
| “I can see it.” | Enable [Wiki lookup](https://oldschool.runescape.wiki/w/Wiki_lookup) in interface settings. Select **Lookup-entity** below the world map. The highlighted control lets the next target open a browser article, even for an unreachable NPC or object. Inventory and worn items work too. | **Examine** prints a description where available. A station’s **Training guide** shows its rewards. There is no general lookup mode. |
| “I know the name.” | **Search** uses the chatbox for a query. The [chat command](https://oldschool.runescape.wiki/w/Wiki_lookup#Other_wiki_lookup_features) `::wiki <term>` also works. | Map search finds places. Chat history search finds earlier messages. Neither searches a general knowledge base. |
| “I know which quest I’m doing.” | The quest context menu links to both a short walkthrough and a full guide. Diary entries link to the relevant diary. [Wiki lookup shortcuts](https://oldschool.runescape.wiki/w/Wiki_lookup#Other_wiki_lookup_features) | The [journal](../src/ui/journal.rs) tracks the next objective. A diary task tied to a quest can reuse its route. |
| “I want to see what’s left.” | [Character Summary](https://oldschool.runescape.wiki/w/Character_Summary) links quest, diary, combat task and collection totals to their detailed records. Clicking time played offers a visibility choice. | **Quests completed** opens all quests. **City diary** shows earned stamps and opens the diary. Collection and filtered quest lists have their own buttons. |

**Character shortcuts.** Press **3** and choose **Character**. Click **Session XP** to see gains by skill. Return with **3**, then click **Total XP** to restore the level grid. Hover a skill for exact XP. **Combat level** opens the current combat options. To check the quest counter, choose a populated filter, return to Character and click **Quests completed**. Check that the full list returns, including quests outside the previous filter. The total also works at zero completions.

**Suggested lookup check.** Start walking, then inspect a trap across the water. The destination should stay put and the trap should remain available to another player. Inspect a worn item and verify it stays equipped. Cancel lookup and click the trap normally. Only the last click should request work. Use local item and interaction definitions for these answers so the information describes Siamscape’s own world.

### How a click becomes an action

The [Choose Option guide](https://oldschool.runescape.wiki/w/Choose_Option) describes a useful way to read a crowded scene. The first row normally tells you what a single click or tap will do. Remaining actions follow in priority order. A player can open the menu to check the default before committing to it.

The [official client and mobile controls](https://oldschool.runescape.wiki/w/Old_School_RuneScape_Mobile#Menu_Entry_Swapper) go a step further. Players can promote another available action to the default, hide some common entries and increase row spacing. This changes which action gets the easiest input. It gives no extra permission to perform that action.

**Worked example at the canal with the original defaults**

| Player input | Current Siamscape result | What to check |
| --- | --- | --- |
| Hover a ready prawn trap | The cursor and hint identify the interaction. | Open the menu and compare its first action with the hint. |
| Left-click the trap | Approach it and attempt one catch. | The red click marker acknowledges the request. Wait for the reward before counting the catch. |
| Right-click and choose the three-round entry | Start a batch on this trap. | The progress panel counts completed catches. A second player can claim the recovered trap between rounds. |
| Click Stop during recovery | End the remaining work. | Keep the first catch and its XP. The trap keeps its shared recovery timer. |
| Left-click a player standing in front of the trap over walkable ground | Walk to the ground under the pointer. | Right-click to inspect overlapping targets. A player crossing the view should never turn a walk into a social request. |

**Changing a station’s default**

Choose **Change left-click...** and select **Check prawn trap (batch)**. The arrow in the settings menu marks the saved action. Hover the same trap and check that both the prompt and the first menu row show three rounds. The next trap retains its own setting. Choose **(default)** to restore a single catch.

The [pointer handler](../src/pointer.rs) uses the [character’s preferred action](../src/protocol.rs) for hover, left-click and menu ordering. A recipe batch shrinks with available ingredients. With fewer than two rounds available the same recipe becomes a single attempt, subject to the usual requirements. Temporary checkpoint actions take priority. Item targeting and the nearby **E** shortcut keep their own rules.

The [server](../src/bin/game-server.rs) validates each preference against the station’s ordinary menu before saving. Choosing a preference neither queues a job nor reserves a resource. The usual range, XP, inventory and shared recovery checks still apply when a player performs the action. Offline choices last until the session ends.

### Reading the map at two scales

The [minimap](https://oldschool.runescape.wiki/w/Minimap) answers who and what is close. In the wiki legend, a white square marks the player. White dots are other players, yellow denotes NPCs and red denotes dropped items. Green identifies friends, purple chat-channel members and orange clan members. The same colour can mean something else on another surface, such as the red position pin on Siamscape’s travel chart.

The [world map](https://oldschool.runescape.wiki/w/World_Map) answers where to go. Clicking a symbol in the key highlights matching locations. Search, pan and zoom change the view. The player marker offers a way to return the view to the character. Opening the fullscreen map also gives nearby players a visual cue that someone is consulting it.

In Siamscape, try **M → / → North Lift Net → Enter**. Enter centres the chart while leaving the character in place. **Home** clears the ring and restores the overview. Clicking the result ring teleports and right-clicking it starts a walk. Teleporting from the chart is a prototype convenience. The icon row below the chart filters the visible station markers and centres the nearest matching location. Repeated clicks on the active category step forward, while right-click steps back. **All** clears the filter and ring without changing zoom.

For a spot between named destinations, stand there and open **M → B → Save here**. Name the spot and press **Enter**. [Saved places](../src/ui/wayfinding/search/saved.rs) shows the district and straight-line distance for each of six private entries. Selecting one previews a walking route without replacing an active quest pin. A right-click opens a removal prompt. **Esc** keeps the spot. A saved spot uses fixed coordinates even when a nearby resident moves.

The [map index](../src/chart/search.rs) gets banks from storage actions, shops from exchange counters and NPC prices, quests from their start locations, and training stations from direct skill XP rewards. One shop can have many prices and one station can support several skills. A station appears only once within each training or shop category. Quest results use quest titles. The list includes locations with unmet requirements. The key is a directory, so existing level and material checks apply on arrival.

When zoomed in, a station uses the icon from the map key. A bank has priority, followed by quest starts, shops and training sites. A filter shows the requested service even when the same counter serves another purpose. The pink ring marks the selection. Read its name and area above the walking estimate. A white rim follows the pointer and a grey rim indicates a busy station.

### Controls beyond the seven tabs

| Reference | What the player can do | Implication for Siamscape |
| --- | --- | --- |
| [Mobile side panels and hotkeys](https://oldschool.runescape.wiki/w/Old_School_RuneScape_Mobile#Hotkeys) | Assign five shortcuts, choose which side opens a panel and long-press for secondary actions. Collapsed chat keeps filters available through the speech bubble. | The current number bindings work on desktop. A touch layout would need a visible route to secondary actions, including batches and private chat controls. |
| [Emotes](https://oldschool.runescape.wiki/w/Emotes) | Perform a gesture from a visual list. Some are available immediately and others come from quests or events. | Choose **More** beside the three quick gestures for a six-tile gallery. Hover a locked tile for its quest name or click to open the journal. |
| [Music Player](https://oldschool.runescape.wiki/w/Music_Player) | See the playing track, select an unlocked title or shuffle unlocked tracks. Exploring places unlocks music. Looping lives in audio settings. | The [music player](../src/music.rs) checks saved city diary stamps. Click a locked track for its task. Playback, shuffle and volume are local to the session. |
| [Account Management](https://oldschool.runescape.wiki/w/Account_Management) | Switch between Account, Community and Links. Looking up an available display name and confirming a change are separate steps. | Keep account actions separate from the character’s progression journal. If renaming is added, friends and private delivery should continue to use character identity. |

These observations come from the wiki pages linked above. The mobile controls describe a different layout from the desktop screenshots. The proposed changes and test cases are design notes.

### Chat and privacy

The [Chat Interface](https://oldschool.runescape.wiki/w/Chat_interface) separates four decisions. A useful example is a player reading game messages at Chatuchak who wants to reply privately without broadcasting to the market.

| Decision | Wiki behaviour | Consequence for Siamscape |
| --- | --- | --- |
| Which history am I reading? | All combines streams subject to active filters. Individual views narrow the transcript. Several menus can clear just one history. | Right-click a channel to clear its local entries from that view and All. Clearing All empties every view. Drafts, reply targets and saved game events are preserved. |
| Where will my words go? | The input has a send mode. All, Game and Trade normally default to public speech. Tab replies to the last private sender. | Shift+Enter opens a private reply. Keep the recipient visible through filter changes. If the recipient leaves, never fall back to Nearby. |
| Where will speech appear? | Public chat can be hidden from the log while still appearing above characters. | Right-click Nearby and select **Show overhead only**. Future speech skips both the transcript and unread counter. Earlier messages remain readable. Ignore suppresses both surfaces. |
| Who can contact me? | Private visibility and request filters restrict incoming contact. The Trade view handles requests. Group Ironman accounts use that space for Group messages. | Private saves On, Friends or Off. Friends checks the recipient’s saved friend list for incoming messages and group invitations. The existing Group tab holds temporary party chat. Exchange purchases use a separate confirmation screen. |

The [Friends List](https://oldschool.runescape.wiki/w/Friends_List) also acts as a presence display. A player can add a friend from a chat name, see their world and start a conversation. Private set to Off makes the player appear offline. Friends-only restricts who can reach them. In Siamscape, two guests can share a display name. The server stores friends by character identity. Both players must add each other and enable private chat for presence. Only the local list slot and a live session ID are sent in presence updates.

**Market walkthrough for the current client**

1. With two characters together, right-click the second character and choose Message. Type a draft, switch to Game and confirm the recipient stays visible.
2. Send the draft. Check that it appears in Private and All for both players and creates no speech bubble. Reply with Shift+Enter from Game.
3. Turn Private off and attempt another reply. Check that the message never appears in Nearby. Restore Private and start a fresh conversation.
4. Open the exchange counter. Browse a listing and back out before confirming. A listing belongs to the counter and should never appear as a personal invitation.

### Meeting a group in another city

Right-click **Group** and share the bank named in the menu. Each **[Map]** message identifies its sender, landmark and nearest city. Click the line to preview the journey without starting it. If a second player shares another bank, both lines still open their own destinations. Search Group history for the city name to retrieve a particular link. A roster change removes the links and keeps the text.

For a place between landmarks, right-click **Group** and select **Share my spot**. The group sees a **Meeting spot** line with the nearest city. The server records a single position when it receives the request. This uses the same three-second limit as sharing a bank or station. A spot stays out of public map search and character saves.

**Check across cities.** Have Dao share a spot in Bagan and travel to Hatyai. Have Mali share a second spot in Chiang Rai, then open Dao’s older link. The pink ring should still mark Bagan. Right-click the ring to walk or left-click to teleport. With a spot selected, have Dao leave the group. The ring and route preview should disappear. The names and nearest cities remain in chat.

Only a validated group landmark or spot event creates a map link. Typing the same words into chat has no effect. The sender can review the same destination without adding to their own unread count.

### Trading through the HUD

The same word describes two different flows. In a busy market, first check whether the player is responding to a **person** or reviewing a **listing**.

| Stage | Direct trade in OSRS | Chatuchak Exchange in Siamscape |
| --- | --- | --- |
| Start | Right-click a player. The recipient clicks a request in chat. A busy recipient may be unavailable. | Open the counter. Browse shows lots from other players, including offline sellers. |
| Review | The pack changes its menu to offer quantities. Both players see both offers and how much space remains. Removing items draws attention to the change. | Sell sets a quantity and one price for the lot. The guide button recalculates that total from the item's configured price. |
| Consent | Both players accept, then review exact counts on a separate screen before committing. A decline ends the session for both. | Listing puts the goods at the counter. Buy opens a review with the whole price, effective unit cost and balance after purchase. Back leaves the listing alone. |
| Follow up | The Trade channel helps isolate the conversation. Request visibility can be limited to friends. | Game chat reports a sale. My offers holds the proceeds until collected. |

The [trading walkthrough](https://oldschool.runescape.wiki/w/Trading#Player-to-player_trading) explains the two approvals. The [chat filters](https://oldschool.runescape.wiki/w/Chat_interface) control who can send requests. In contrast, the [Grand Exchange](https://oldschool.runescape.wiki/w/Grand_exchange) matches compatible offers and can fill part of an order. Chatuchak sells whole lots. Its guide prices come from content definitions and stay fixed as players trade.

**Try the arithmetic.** Set three items to five baht total. Both sides see about 1.67 baht each. A buyer with eight baht sees three left. Only five baht changes hands. Changing the quantity to two keeps the price at five and updates the comparison to 2.50 each. **Use guide total** reprices the current quantity without posting the listing.

**Direct trade in Siamscape.** Right-click the sender and choose **Accept trade** to open the offer editor. Each player can offer five stacks, including baht. Changing either offer clears both approvals and posts a notice if someone had already accepted. When both accept, the pack controls disappear and the locked review shows exact quantities. Both must confirm. The server checks the version, distance, privacy, inventory and account eligibility before saving both packs in one transaction. Requests expire after 30 seconds and open trades after two minutes of inactivity. **Decline** or Esc ends the negotiation. The live request stays below the latest All and Game messages. Left-click it to review or right-click it to decline. While reading older messages, searching or using another channel, look for **Trade!** in place of Game. Right-click that tab for the same actions. Requests disappear when closed. Successful transfers add itemised lines to each character's rolling journal.

**Check the request.** Have a nearby player send an invitation while you read Private. Check that the tab changes without switching the channel. Switch to All and receive another message. The trade should still be on the bottom row. Right-click and decline, then have the player invite you again. Click the new row to review. Verify that clicking the row alone moves no items. After completion, use Search history to find the item name and confirm the receipt has no action attached.

### Checking friends-only delivery

Right-click **Private** and select **Receive from friends only**. The tab shows **PM friends**. This affects incoming direct messages and invitations. The server checks the sender’s character identity every time, even if both players already exchanged messages or belong to the same group. A pending invitation expires if the leader no longer qualifies. Messages in an existing group continue. Off closes contacts and leaves the group.

For a multiplayer check, have two characters with identical names approach a third. Add one to the recipient’s list. Only that character can send private messages to the recipient in Friends mode. Online presence still requires both players to add each other. Removing a friend ends their access immediately. Selecting On restores the usual distance and contact rules.

### Feedback outside the active panel

- The [wiki lookup control](https://oldschool.runescape.wiki/w/Interface#Wiki_lookup) offers target selection and text search. In Siamscape, right-click a station and choose **Training guide**. The first view groups direct XP rewards by skill at that station. **All methods** expands the selected skill to its worldwide guide. Opening and closing the guide leaves the current route intact.
- [Hitsplats](https://oldschool.runescape.wiki/w/Hitsplat) can tint other players’ damage and trim maximum hits. This helps spectators distinguish ownership from magnitude. A crowded gym is a useful test case for whether observers can tell two bouts apart.
- [Emotes](https://oldschool.runescape.wiki/w/Emotes) retain hover names even when locked. The [Music Player](https://oldschool.runescape.wiki/w/Music_Player) shows undiscovered tracks alongside playable ones and restricts random playback to unlocked tracks. In Siamscape, **Music** under chat shows the full list. Hover a locked song for a hint and click it to open its diary task. Choose an unlocked song to repeat it or use **Shuffle** to play unlocked songs without consecutive repeats when two or more are available. Click the current track to pause or resume without leaving shuffle. Volume changes and track choices keep the panel open. Diary stamps carry between sessions. Playback and volume choices are local to this session.

## Prayer and charge costs

Press **6** or right-click the lotus orb. Outside combat a click saves the quick prayer. During a bout a click activates it immediately and replaces any active prayer. A second click on the same tile turns it off. The gold rim marks the current selection and a green rim indicates active use.

| Level | Prayer | Trigger | Charges |
| --- | --- | --- | --- |
| 1 | Lotus Ward | Block up to 3 damage per incoming hit | 1 |
| 4 | Tiger Spirit | Add 2 damage to a strike | 1 |
| 7 | River Blessing | Recover up to 2 HP on a strike | 1 |
| 12 | Naga Shield | Block up to 6 damage per incoming hit | 2 |
| 20 | Sun Crest | Add 4 damage to a strike | 2 |
| 30 | First Light | Recover up to 5 HP on a strike | 2 |

The server checks the skill level, remaining charges and active bout. Healing costs nothing at full health. Manual turns without a strike spend no Focus or Mend charges. A prayer turns off when the next trigger would cost more than the remaining charges. A fresh bout starts with full charges and the saved selection inactive.

The prayers list in gameplay.ron controls IDs, names, icons, unlock levels, costs and effect amounts. The first entry is the fallback for old saves and removed prayers. Keep it at level 1 with a cost of one charge.

## Spellbook

The top row combines one category (**All**, **Combat**, **Utility**) with an independent **Ready** toggle. A spell qualifies when the character meets the Magic level and has ingredients for at least one cast. While a character is busy the list stays visible and the action prompt explains the delay. Filtering leaves active autocast and queued casts alone.

Each page holds up to nine spells. With six or fewer matches on a page the icons grow. When the last ingredient is spent, the Ready view removes that recipe and closes any empty trailing page. Turn off Ready to inspect the requirements. Changing a filter returns to the first page. Signing in restores the two filters, and resetting keyboard shortcuts leaves them intact.

### Combat magic

Press **7** and select a gold-labelled spell before challenging a trainer. Press **4** to check the active spell or queue a manual Cast. The character keeps its selection after reconnecting. Click the selected spell again to restore the previous melee style or click a different melee style directly. In a bout the server locks the choice between Magic and melee. Prayers and manual turns work with either choice.

| Level | Spell | Base power | Extra Guard |
| --- | --- | --- | --- |
| 1 | Temple Spark | 3 | 0 |
| 10 | Naga Tide | 3 | 2 |
| 25 | Lotus Flare | 6 | 0 |

Combat spells use the combat_spells list in gameplay.ron. The server adds one power every three Magic levels starting at level 4. Guard includes Defence and equipment. Trainer bouts cost no ingredients. Each damaging cast earns its share of the style reward in Magic and its share of the separate Hitpoints reward. The heavy bag still trains the saved melee style.

### Utility magic

These utility spells work anywhere while standing still outside a bout. The cost line shows the quantity in your pack followed by the amount needed for one cast. Right-click to choose a quantity. The maximum batch is the smaller of the available materials and the authored limit.

| Level | Spell | Ingredients | Result | Magic XP |
| --- | --- | --- | --- | --- |
| 1 | Lotus Dew | 2 Holy Basil | Basil Balm | 9 |
| 5 | Hearth Glow | Sticky Rice and Bamboo Bundle | Khao Lam | 13 |
| 10 | Sun Smelt | 2 Copper Ore | Copper Ingot | 18 |
| 16 | Golden Leaf | Copper Ingot and Mulberry Paper | 12 Baht | 25 |
| 20 | Wind Fold | Wind Seal and Mulberry Paper | Star Kite | 29 |
| 24 | River Dye | Raw Silk and Holy Basil | Blue Silk | 31 |
| 26 | Tide Pot | Tide Seal and 2 River Prawns | 2 Prawn Curries | 35 |
| 32 | Moon Chime | Copper Bell and Mulberry Paper | Lotus Bell | 40 |
| 40 | Rain Charm | Rain Seal and 3 Sticky Rice | 3 Sweet Rice | 50 |
| 52 | Dawn Gilt | Dawn Seal and 2 Gold | 2 Gold Leaf | 66 |
| 65 | Crag Fire | Mountain Seal and 2 Blue Ore | 2 Blue Ingots | 85 |
| 78 | Moon Weave | Lunar Seal and 3 Silver Wire | 3 Silver Thread | 106 |
| 96 | Star Echo | Eclipse Seal and 2 Temple Crystals | 2 Shrine Chimes | 145 |

Right-click a spell and choose **Make … / Map** to pin a workshop recipe for an ingredient. The option remains available on dim spells. The pin follows the next missing component or tool as the pack changes. For example, Wind Fold offers recipes for both its Wind Seal and its Mulberry Paper. Turn off **Ready** to see a spell when you lack materials.

Add a timed interaction in gameplay.ron with a spell_icon, a sak_yant requirement, rounds between 2 and 10, ingredient costs, one output and a Magic XP award. Keep it separate from station actions. The spellbook paginates after nine entries. Click the heading to turn pages. Each completed cast uses the same inventory transaction as crafting. Nearby players see the caster's animation. Movement or Escape stops unfinished work.

### Checking a queued special

1. Equip Muay Thai Wraps. Use the green bar in Combat and look for **Queued** and the lit fist orb. Cancel with the orb, then use it again to queue.
2. Reconnect before starting a bout. Both controls should still show the queued opener. Attempting a busy station must preserve it.
3. Start a practice bout. The server transfers the saved choice to that bout. Nearby players see the gold petals. The effect ends if you cancel before the opening hit.
4. In a longer bout, remove the wraps and equip them again after the special fires. The orb and bar should stay at zero until the bout ends. Guard continues to use the equipment worn at the start.

## Adding combat equipment

Add a category in the combat list in gameplay.ron. Give it a stable ID, a display name, styles with unique IDs and valid skill IDs, and an optional special damage value. Attach the category ID to a Hands equipment definition through its combat field. Categories share a saved selection across items. The unarmed category is the fallback. Use GrantStyleExperience for the variable part of a reward and GrantExperience for fixed rewards such as Hitpoints. Both are applied through the same transaction.

Set the optional `motion` on a style to `straight`, `kick`, `hook`, `guard` or `mixed`. The default is `straight`. The server includes the selected motion in shared bout updates. Clients use the turn timer to animate the pose. Spellcasting takes precedence during magic bouts. Style motions leave the damage calculation unchanged.

Right-click a style tile to open a guide for one of its training skills. Hovering previews the meters while preserving the saved style. Each meter measures XP earned within its own level. They do not represent the percentage of damage awarded to each skill.

For shared training, set the style’s primary `skill` and list the additional skill IDs in `share_with`. The content validator checks that every ID exists and occurs once per style. Rewards split evenly. Any leftover points go one at a time to the primary skill, then to the others in list order. The skill guide uses the same calculation. With four styles the panel moves Spellbook, Strike or Cast beside Auto retaliate.

## Other interface behaviour

The [interface overview](https://oldschool.runescape.wiki/w/Interface) and [settings reference](https://oldschool.runescape.wiki/w/Settings) describe several other panels and layout choices.

- **Layout and controls.** Fixed and resizable layouts arrange the side controls differently. The modern resizable arrangement attaches controls to the lower edge. Background transparency, key bindings, audio and chat settings belong to player preferences. Siamscape scales the HUD with the window. Right-click a tab to move the strip above or below the panel and reassign its number key.
- **Character and quests.** Account statistics, quest status and area achievements are separate views. Quest colours progress from red to yellow to green. In Siamscape, press **3** and click **Character** to check levels, total XP, session gains and lifetime quest completion. The three counts open filtered pages of the journal. A replay can be in progress and previously completed. The progress bar counts each quest once. Tracking and walking still use the selected quest’s content ID. **Quests** clears the filter without clearing the pin. **Diary** opens the city task list.
- **Equipment.** The reference separates eleven worn slots from carried inventory. This game supports Hands, Back and Waist. A worn item stays in the pack and has a coloured marker. Removing gear keeps it in inventory. Press **5** for the live character preview. Click the model to rotate it and right-click a slot to change gear. The preview and the world share a character rig. Power and Guard use the same calculation as a fresh bout. During a bout the footer shows the values fixed at its start.
- **Magic.** A spellbook communicates availability before the player acts. A spell with a level requirement above the player's level appears disabled. Open the spellbook with **7**. Dim tiles indicate a level or ingredient requirement. Hover for the exact quantities and click an available spell to cast.
- **Social controls.** Friends, ignored players, clan membership, guest channels and activity groups have distinct controls. Private message permissions are separate from the current chat filter. Grouping can lead to an activity entrance and its chat channel. Siamscape offers nearby speech, temporary group conversations, direct messages with a saved privacy toggle, per-character ignores, skill comparison, follow, gestures and temporary meeting markers.
- **Emotes and music.** Emotes select character animations. Music tracks are associated with locations. Siamscape offers three quick gestures and three quest rewards through the gallery below chat. There is no music browser.
- **Temporary interfaces.** A dialogue or guide uses input while open. In Siamscape, Escape backs out of the active panel. Typing in chat suppresses gameplay shortcuts. The wheel over the chat log reviews history while the wheel over the world changes camera distance.

## Desktop HUD interaction guide

The [OSRS Wiki interface overview](https://oldschool.runescape.wiki/w/Interface) describes the standard game client. The following notes cover desktop controls. They exclude client plugins and mobile layouts.

### Reading the corner of the screen

The [minimap](https://oldschool.runescape.wiki/w/Minimap) communicates **position**, **destination** and **direction** separately. The player stays at the centre. A click sets a destination flag. An obstruction can prevent movement or shorten the route. A target outside the map can still have an arrow at the edge. The compass resets north on a click and offers all four cardinal directions on right-click. White dots identify players, yellow marks NPCs and red marks ground items. Friends and groups can override the ordinary player colour.

In Siamscape, click the rotating compass to reset north or right-click to select a cardinal direction. A red destination flag and a turquoise objective diamond can point in different directions. The flag follows the current walk. The diamond follows the tracked task. Both stay in view on long journeys. The globe opens the region chart.

Ordinary players have cyan markers. Mutual online friends have a violet square and a violet nameplate. Friendship never extends the 50-unit minimap radius. Group membership takes priority over friendship. Group members use green dots and the group leader uses a gold diamond. Only group markers stay on the rim out to the existing 90-unit character rendering limit. Right-click overlapping social markers to page through players, starting with the marker nearest the cursor. Hover for distance and right-click for travel or messaging. **Walk to** uses the teammate’s position when the menu opened. **Follow** tracks movement and is available within 24 units. The game never requests extra location updates for group members.

The [world map](https://oldschool.runescape.wiki/w/World_map) supports wheel zoom, a key and place suggestions while typing. In Siamscape press **M**, then **/** to search places, interaction prompts and quest starts. Selecting a suggestion centres the terrain view without changing the active destination. The pink search ring is separate from the turquoise tracking pin. Instant city travel is a prototype convenience.

| Control | Reference interaction | In Siamscape |
| --- | --- | --- |
| Hitpoints | The fill and digits reflect health. A status effect can change the background and enable a cure action. | Hover for remaining and maximum bout health. Outside combat this previews the next bout. |
| Prayer | Left-click toggles the chosen set. Right-click opens setup. | Right-click for the Prayer tab. Left-click during sparring to toggle the selected prayer. The number counts charges. |
| Run | Toggle movement mode and monitor remaining energy. | Click or press R. A lit rim indicates running. Hover when depleted for recovery guidance. |
| Special | Show available energy and toggle the special when available. | Wraps supply one use per bout. 100 means ready and 0 means spent or unavailable. Use the fist orb or the special bar to queue or cancel the opening turn before a bout or the next strike during one. |
| XP | Click for a tracker. Setup controls placement, size, skills and goals. | Click to toggle the tracker. Right-click for lifetime, session or individual skill XP, a session reset, three positions, three sizes and a separate XP drop toggle. Settings are saved per character. |

#### When an orb changes meaning

The [minimap guide](https://oldschool.runescape.wiki/w/Minimap#Hitpoints_orb) describes three independent signals. The amount of fill shows how much remains. The digits change colour as the resource falls. The background can indicate a condition even when the resource is full. For example, a green Hitpoints background indicates poison. A click can consume a carried cure, with the strongest applicable potion taking priority over the prayer book. The [Prayer orb](https://oldschool.runescape.wiki/w/Minimap#Prayer_orb) also has a condition colour. Activating a quick set replaces manually selected prayers, and clicking again disables the set.

For Siamscape, keep the current hover text explicit about health and charges. If conditions are added, show the condition name and the exact cost of the click in the hover text. A player should be able to tell whether clicking spends an item without relying on colour. The prototype has no poison or cure action on the heart.

The [XP tracker update](https://oldschool.runescape.wiki/w/Update%3AXP_Drops%2C_Jad_Pet_%26_Slayer) distinguishes totals, goals and individual gains. A gain is temporary. A goal has an endpoint. A total remains useful when no action is in progress.

### Finding a quest while walking

The [OSRS minimap](https://oldschool.runescape.wiki/w/Minimap) marks quest starts alongside local landmarks. Its red flag shows the current walking destination, which can move to a reachable point when a path is blocked.

Siamscape adds a clickable book above a nearby quest contact or objective. A matching ring appears on the minimap. Gold means a new quest, turquoise means active or tracked, and lavender means a completed quest you can repeat. Tracking alone leaves the quest unstarted.

At Chatuchak Market, click the book over Mae Som to open **Basil for Mae Som**. Right-click the book above the exchange and choose **Track quest**. The pin moves to **The Magpie Run** while the journal stays on Mae Som. This lets you read one quest while travelling toward another. Use **Unpin quest** to clear the pin.

When two quests lead to Fresh Limes, the books sit side by side. Hover either book to read its quest name. If the camera lines up books from different sites, a **+1** indicates another quest under the pointer. Click to open the nearest book or right-click and use **Next** and **Prev** to choose among them.

### Workshop supplies

The **Supplies** button in a skill guide sets a pin for the full recipe. The current destination depends on the ingredients in your pack. For example, a pin for engraving two bells can lead to the copper outcrop, the kiln for smelting, the same kiln for casting and finally the writing desk. The map shows the action for the current stop. **Map** and **Walk** still target the selected workshop directly.

The guide shows carried and required amounts for one action. The map warns when the current stop needs a higher skill level. A recipe needs a matching workshop, output and ingredient list in either `workshop_routes` or the quest supply definitions. Use a separate route for an alternate recipe with different materials, as with basil prawns at the Street Wok. Each material must come from an earlier entry. The server stores the final object and action with the supplies option so the client can resolve the next stop after login. Ordinary training pins omit the option.

### City diary

Press **3** and choose **Diary**. The heading counts distinct stamps and shows the current page. City names turn green and gain a **Done** label when the character completes the task. Select a city for a hint. **Track** pins the station for a standalone action. For an action that advances a quest, it pins the quest and follows its current step. For example, **Lotus Bells** leads to the festival ring rack, then Rose, Amber and Jade. Opening a task from Music preserves the current pin until you choose to replace it. The Chiang Mai parasol and Luang Prabang lantern tasks automatically follow workshop supplies. **Walk there** also pins the activity. Switching views preserves the selected quest and diary row separately.

Add tasks to the `diary` list in [gameplay.ron](../assets/definitions/gameplay.ron). Each entry names a city, an interaction ID, a suggested world object and a short hint. The interaction ID is the saved stamp key. Keep it stable when editing text or relocating the station. The content validator checks that the destination offers the interaction and every other source of that interaction is in the same city. Both tea bushes in Sipsongbana count, for example.

The server records a stamp when rewards succeed. A rejected recipe, busy resource, incomplete bout or skipped checkpoint earns nothing. Repetition still gives ordinary rewards. It cannot add another copy of a stamp. Existing saves start with no stamps because item counts and skill levels do not establish which activities the character completed.

### Reading a bout

The [OSRS Wiki on hitsplats](https://oldschool.runescape.wiki/w/Hitsplat) describes numbered icons on the affected character. In Siamscape the green portion of the overhead bar shows remaining bout health. A red badge reports health actually lost, capped at the target’s remaining health. A fully blocked trainer hit shows a blue zero. Skipping a turn produces no badge.

Nearby players see the same server-confirmed hits. Bars disappear when the bout ends, but the finishing badge stays for the rest of its 0.85-second lifetime. The markers leave the world underneath clickable.

### From a combat style to a skill guide

Right-click a skill tile for shortcuts. **View XP table** jumps to the current level. **View unlocks** appears for skills with unlocks and starts on the page containing the next reward. **Track XP** switches the counter to that skill while keeping its size, position and XP drop preferences.

**Set goal** targets the next level. **Replace goal** changes the single active goal. To aim further ahead, select a future level in the XP table. The goal bar measures progress since you set the goal, while the counter shows progress from the start of the current level. Clear the goal or hide the counter independently from the skill menu.

The [Combat Options panel](https://oldschool.runescape.wiki/w/Attack_style) can have three or four styles. The category determines which choices exist. A fourth option can share training across skills or provide another style for the same skill. The panel remembers a selection per category. The [Skills panel](https://oldschool.runescape.wiki/w/Stats) connects those choices to progression through XP tooltips, unlock lists and requirement checks. Hovering total level gives an aggregate XP figure.

Equipment changes which skills a practice bout trains. Fixed rewards such as Hitpoints remain independent of the style.

| Skill trained | Unarmed | Hand wraps | Festival bands |
| --- | --- | --- | --- |
| Attack | Punch | Jab | — |
| Strength | Kick | Hook | — |
| Defence | Block | Guard | — |
| Attack, Strength and Defence | — | Balanced | — |
| Ranged | — | — | Glide |
| Ranged and Defence | — | — | Shelter |

The optional `power_skill` on a combat category uses that skill for power. Without it, Attack and Strength determine power together. Changing the power skill during a bout updates power for the next hit and keeps the starting Guard. The `ring` animation follows the shared turn clock. Run `python3 tools/festival_bands.py` to rebuild the wrist model and three icons.

To check the whole interaction, choose Hook, remove the wraps, select Block and put the wraps back on. Hook should be selected again. After winning a bout, check the Strength gain against the skill tooltip and the total XP change against all the gains combined.

### Comparing session gains

On the Skills tab, click the totals strip marked **Session >**. The icons keep their usual places. Green cells show XP earned in this session. A dash means no XP gained. The lower line shows your level, changing to a level gain such as **+2 Lv** when you advance. Large XP gains are rounded down to thousands or millions. Hover for the exact session gain or click for the normal skill guide.

The footer shows elapsed minutes and seconds alongside total session XP. **< Levels** restores the current and base values, including remaining Hitpoints and Prayer in a bout. Switching views preserves the session. Right-click the XP orb and choose **Reset session XP** to start counting again. Signing in also starts a new session. Muting XP drops leaves this grid active.

### Following a skill unlock

In Siamscape, the skill tooltip previews the next unlock and counts any others at the same level. The **Unlocks** tab prioritises unread entries, then opens at the next milestone. The guide and level-up messages read the same level requirements from activities, prayers and combat spells. A gain that crosses several thresholds announces each new entry once.

Try Magic on the test character. With 9,200 XP, Moon Chime at level 32 is 7,256 XP away. Pick **Set goal** beside it to see training estimates. Use **Clear goal** to end tracking. On a new character, train Prayer to level 4, check for Tiger Spirit in the journal and choose it as a quick prayer. Reconnect to check the selection.

### What counts as a slot

The [interface guide](https://oldschool.runescape.wiki/w/Interface#Inventory) distinguishes 28 carried slots from 11 worn slots. A stack occupies one carried slot. Two identical non-stackable items occupy two. Equipping an item can free space for another pickup.

Siamscape keeps a single stack per item type, including duplicates of gear. A turquoise W means the item is also equipped. Wearing it leaves the stack in place. The four-by-seven grid is a page size, so filling it never blocks a quest reward. Lotus Chest uses its own five-by-four pages.

Press **2** to open the pack. Hover for the quantity and description, right-click for item actions or drag to rearrange. A gold selection means the next click will target another item or a world object. Green highlights mark recipe partners. Escape cancels the selection. During a bout, clicking food eats it directly.

**Drop…** opens a second menu with the public pickup and expiry times. A gold ring marks a private drop and a jade ring marks a public one. The number on a single pile is its quantity. A plus sign counts additional piles behind the icon. Left-click takes the most recent pile, while right-click lists six per page. Moving elsewhere cancels an approach. The server checks visibility, distance and an unobstructed path again before awarding the stack.

### How controls share the screen

- [Mouse and keyboard](https://oldschool.runescape.wiki/w/Game_controls) · Left-click performs the default action. Right-click exposes alternatives. Shift-click can drop an item when enabled. [Settings](https://oldschool.runescape.wiki/w/Settings) can bind function keys to panels and let a second press close an open panel in the modern layout.
- [Chat](https://oldschool.runescape.wiki/w/Chat_interface) · The transcript sits above the input line. A filter determines which history is visible. Player names offer actions directly from that history, including reporting. In Siamscape, a right-click on a chat line lets you message or ignore that player. Right-click Private to manage the saved ignore list. The input bar keeps the recipient visible when changing filters.
- [Quest list](https://oldschool.runescape.wiki/w/Quest_List) · Red, yellow and green indicate unstarted, active and completed quests. Opening a row reveals its journal. A completed journal can still provide useful details. Show status in text as well as colour in Siamscape.
- [Worn equipment](https://oldschool.runescape.wiki/w/Worn_equipment) · The slot view leads to equipment statistics, price checks, death information and follower controls. Swapping gear can change the available combat styles while the player stays in the equipment panel.
- [Spellbook](https://oldschool.runescape.wiki/w/Spellbook) · The tab's context menu enables filters. Filtering determines which spells appear. Availability determines which visible spells can be used.
- [Bank](https://oldschool.runescape.wiki/w/Bank) · The quantity selector changes the default deposit or withdrawal amount. A custom quantity can be reused. Placeholders reserve positions for empty stacks. Lotus Chest supports reusable quantities while open. Search includes reserved chest slots and counts each one as a match. Clearing the filter restores the original pages.
- [Logout and world switching](https://oldschool.runescape.wiki/w/World_switching) · The logout panel also lets a player change worlds and mark favourites. Siamscape currently uses one game server.
- [Music](https://oldschool.runescape.wiki/w/Music_Player) · Location unlocks tracks, which can later be selected manually. The list distinguishes unlocked tracks from those still to discover.

### Reading a crowd

The wiki describes three separate cues for choosing a player.

* **Hover and click.** The first entry in [Choose Option](https://oldschool.runescape.wiki/w/Choose_Option) normally predicts the default click. Right-click or long-press reveals additional actions in priority order.
* **Menu preferences.** [Control options](https://oldschool.runescape.wiki/w/Settings#Control_Options) let players set separate attack priorities for players and NPCs. Trade and report visibility have their own switches. Two screenshots of the same scene can therefore show different actions.
* **Location and identity.** The [minimap](https://oldschool.runescape.wiki/w/Minimap) uses colour to communicate relationships, including green for friends and blue for matching team capes. A marker alone cannot distinguish several people at the same point.

In Siamscape, try standing with friends at the lotus mosaic. Hover a model over walkable ground to see **Walk here**, then hover its name to target the player's actual location. Right-click the name to check the recipient before choosing a social action. The client spreads stationary models around a shared position, so a single map point may correspond to several visible people. The spacing and overhead labels are Siamscape design choices.

The client measures each overhead message and name in HUD units, then moves the pair up together to clear other labels. The local player's speech gets first choice. Among other players, speakers take priority, followed by the player you follow, group leaders, group members, friends and visitors. Ties use a stable player ID for the duration of the session.

The stack stops after 116 units of vertical displacement to keep names near their owners. If a name disappears, right-click the crowd and use **Prev** or **Next** to reach that player. With normal logging enabled, **Nearby** retains the messages even after the bubbles disappear.

Each visible name and speech bubble within 24 units has its own click target. A warm highlight identifies the selected name. Left-click to walk to the player’s position, or right-click and choose **Follow** to keep moving with them. The menu uses the player’s session ID even if speech expires or the labels swap positions while it is open.

On an isolated local preview, run `SIAMSCAPE_ACCOUNTS_DB="$PWD/target/accounts-test.sqlite" SIAMSCAPE_WEB_PORT=4174 node web/preview-crowd.mjs` and [enter Guardian Court](http://localhost:4174/?start=guardians). Four test characters gather on the mosaic for just over two minutes. Right-click a raised name and compare skills after the bubbles fade. Check that the comparison still shows the selected name.

To check the stacking limit in a test world, put six visitors at the same city entrance. Have two speak at once, one with a message long enough to wrap. Rotate the camera, then follow the last visitor from the target menu. After the speech clears, the followed name should appear in green nearest the character.

### Keeping a place in storage

The [bank controls](https://oldschool.runescape.wiki/w/Bank_tab) separate quantity, search, empty slots and item order.

| Player intent | OSRS control | Lotus Chest |
| --- | --- | --- |
| Move the same amount repeatedly | The quantity selector changes what a left click does. Right-click X to replace the remembered amount. | Use **Set X** and Enter. The number remains a button when another preset is active. |
| Find an item across pages | The search reports its match count in the chat area. | Press **/** to search both grids. Counts refer to stacks, so 17 baht is one match. Enter keeps results visible while transferring. |
| Keep a slot in a familiar position | A placeholder holds an empty slot. Withdraw-All but one leaves one real item behind. | Enable **Keep slots** to save a faded icon when you withdraw the last copy. Right-click a stocked slot to take all but one. **Store spare items** only retains worn copies in the pack. |
| Reorder a row | Drag C over A in a row of A, B, C. Swap gives C, B, A. Inserting C before A gives C, A, B. | The pack supports both modes. Chest search results follow the saved order. |
| Organise supplies | Drag an item onto **+** to create a tab. The combined view keeps groups together. Collapsing a tab returns its contents to the main group. | The chest has one collection. Search narrows the view without moving items. |

With **Keep slots** off, search for baht with at least 18 in the pack and none stored. Set X to 17, deposit once, switch to 1 and reselect 17. Withdraw once. The chest should show no matches and the pack should regain its original balance. Clear the search to inspect the original arrangement.

Enable **Keep slots**, deposit 17 again and right-click the chest stack. One baht remains. Left-click it and the search still shows a faded match with a zero. Deposit again from another city to refill the same spot. Turn the setting off to stop reserving new slots. Click an empty reservation to remove it. The server rejects a release request if the slot has already been refilled.

### Previewing inventory moves

Right-click the Inventory tab and pick **Swap** or **Insert**. The choice stays with the character. Hold Shift during a drag to reverse it temporarily. The footer names the active mode. The top-left hint identifies the destination slot. Empty destinations always move a single stack.

Start with four stacks A, B, C, D. Drag A onto C in Insert mode. B and C slide left to preview B, C, A, D, with A still attached to the pointer. Escape restores the original row. Release over C to commit. The same move in Swap mode gives C, B, A, D. Counts and worn markers follow the stacks. The server checks both endpoints before changing the saved order.

### Tab shortcuts

The seven tabs default to Skills (1), Inventory (2), Quest journal (3), Combat options (4), Worn equipment (5), Prayer (6) and Spellbook (7). All ten number-row keys are available. Choosing a key already in use swaps the two tabs. The selected key is highlighted in green. The character keeps these choices and the position of the strip across sign-ins.

Changing a key also updates tab hints, Prayer prompts, the combat spell shortcut, the Magic guide and the food reminder while sparring. Chat consumes typed digits and dialogue keeps its numbered responses. Press Escape to dismiss the settings menu.

### Which control receives the input?

The wiki’s [game controls](https://oldschool.runescape.wiki/w/Game_controls) describe shortcuts in context. These checks use the default Siamscape bindings.

| Intent | OSRS desktop | Check in Siamscape |
| --- | --- | --- |
| Look around while walking | Arrow keys or a middle drag adjust the view. Alt with a primary drag is another option. | Use left and right to rotate, up and down to tilt, or drag with the middle button. The compass turns with the view. Open the atlas and check that zooming the map leaves the camera distance alone. |
| Reply quickly | Tab targets the latest private contact. | Press Shift+Enter and check the recipient before typing. Switch the visible chat filter and confirm the draft still names the same person. |
| Select a response | Digits choose dialogue entries from the top down and enter amounts in quantity prompts. Function keys can select panels. | Press 2 in a dialogue with two choices. The second response should run. Type 2 in **Set X** and check the amount. With both prompts closed, 2 opens Inventory. |

The [desktop shortcut table](https://oldschool.runescape.wiki/w/Shortcut_keys) gives the same key different jobs depending on focus. These are useful regression checks when changing the browser HUD.

| Key | OSRS default | Siamscape check |
| --- | --- | --- |
| Space | Continue dialogue or accept the defaults in a Make-X prompt. | Choose a question with a text reply. Space returns from the [answer to the choices](../src/ui/dialogue.rs). Press it again and verify no response is chosen. Batches start from an action menu. |
| Escape | Select Inventory, with an optional setting to close interfaces such as the bank. | With the action menu closed, press Escape during a [gathering batch](../src/pointer.rs). Check that completed rounds remain credited and future rounds stop. |
| F1–F6 | Combat, Skills, Quests/Diary, Equipment, Prayer and Spellbook respectively. | With default number bindings and no text field active, the same sequence is **4, 1, 3, 5, 6, 7**. Inventory is **2**. |
| F7–F12 | Clan chat, Friends, Account, Settings, Emotes and Music respectively. | These are outside the seven numbered tabs. Check the [social and session controls](#controls-beyond-the-seven-tabs) separately. |

The [minimap change history](https://oldschool.runescape.wiki/w/Minimap) also records that orbs become unavailable when a scene disables the side panels. In Siamscape, try hovering the fist with a context menu open. Selecting a menu entry over the orb should leave the special unchanged. Close the menu and check that the orb hint returns.

### World actions and recovery

The [Choose Option guide](https://oldschool.runescape.wiki/w/Choose_Option) describes a menu ordered by priority, with the default click at the top. Treat availability as a property of the action. At Chatuchak, two silk actions share stock but the conversation stays available. Siamscape shows the shared countdown on hover and a red cover on the counter, even if the camera has hidden the awning.

Crowded locations use one page per target. The page order follows the distance along the camera ray, with stable IDs breaking ties. The arrows stay in one place even when the next target has more actions. The list captures the original click, so a player walking across it cannot redirect an action to a different character. Reopen the menu to pick up new arrivals.

To check this in a local multiplayer session, have two players stand together at (6, −6) near Indigo Textiles. From the lane, rotate until the players overlap the counter. Right-click their silhouettes. Compare skills on the second player page, then reopen and use **Prev** from the first page to talk to Kiet. A normal left-click over the foreground player should show the white walk marker.

Right-click a station and leave its menu open. The right column updates as other players use it. Gold shows **In use** or the remaining seconds. When the resource returns, a green skill level means you meet the level requirement. **Need** in red identifies a higher requirement. Recipes may still require materials. The row keeps its position while its status changes.

**Check the same timer from two places.** At [Carp Landing](http://localhost:4174/?start=carp_landing), have one character right-click Lantern Lookout and open **Feed river carp...**. Have the other feed the west pier. Its row should go from **In use** to **Active** with seconds remaining. Select the east pier with rice in the pack. When the second shoal surfaces, the lookout’s timer should follow whichever shoal will leave first.

Right-click the east pier and open **Nearby stations...**. Both rows now report the wait until they can be fed again. The first row stays marked **>** as the timers change. A station with no remaining wait can still require supplies. Confirm that a player without rice sees **Need Sticky Rice**. The [shortcut menu](../src/pointer/stations.rs) captures exact targets and actions. The [live status check](../src/guidance.rs) reads the current snapshot and inventory.

At Wat Saphan, the Lotus Shrine menu shows **0/2 lamps** or **1/2 lamps** beside **Twin blessing**. Once both guardians are lit, **Open** counts down to the first lamp going out. Start the blessing before that timer expires. **Ready in** shows the separate cooldown after a blessing. Ordinary prayer stays available throughout.

Other details from the same wiki guide help distinguish actions in a crowded market.

- **Use** selects an item for a second click on a target. If there is no valid combination, the game gives feedback.
- **Examine** posts a description in chat and leaves the current action running. This is a useful test while walking or gathering.
- **Menu colours** distinguish the target from the verb. The reference uses a white verb, then white for players, yellow for NPCs, cyan for scenery, orange for items and green for spells. A displayed combat level has its own colour relative to the player’s level.

### Walking and the destination flag

The [OSRS world map](https://oldschool.runescape.wiki/w/Map) supports keyword search, drag panning, zoom and a clickable key that highlights matching locations. Siamscape uses the key to browse matching services in order of straight-line distance. The nearest fishing spot may be across a river. Compare the pink walking routes before choosing a bank.

Drag the zoomed map with the left mouse button to pan. Moving five map pixels cancels teleport for that press, even when the map hits its edge. Leaving the map cancels the gesture. Right-click still starts a walk immediately.

Select a result with Enter or click a category. The pink dots trace a proposed walk, while the red trail still shows the current walk. The estimate includes detours and uses the same run energy calculation as the destination flag. An incomplete path gives a warning and no estimate. A moving resident can change the final approach as their district loads. **Home** dismisses the preview without cancelling movement.

Clear ground supports a straight walk to the exact click. Around obstacles, the client and server use the same grid search and remove intermediate steps where the whole shortcut is clear. Minimap dots sit three world units apart along the route. The chart samples back from the destination with wider spacing on long trips.

The [minimap flag](https://oldschool.runescape.wiki/w/Minimap) marks the destination the character can reach. A blocked click can produce a nearer flag or no movement. To check this in Siamscape, click across a wall, then click a clear point nearby while the first walk is underway. The flag should switch to the new endpoint and the old walk should never resume. Repeat with a stop or city teleport. Both should clear the walk.

The red minimap flag follows the route endpoint. Its tooltip sums the remaining path segments, then estimates how long the walk will take at current run energy. The estimate changes when you toggle running, exhaust energy or take another route. It excludes time spent interacting on arrival.

Right-click the flag to stop, or press Escape with no menu, chat draft or item selection active. This clears the queued action and tells the server to stop the route. A tracked quest or training pin stays visible so you can resume later.

## How HUD controls work together

The [OSRS interface overview](https://oldschool.runescape.wiki/w/Interface) is a useful inventory of panels. The following walkthroughs cover behaviour that a screenshot misses. The Siamscape examples describe the current desktop client. Suggested changes are marked separately.

### Combat options → skill gains → XP counter

[Combat Options](https://oldschool.runescape.wiki/w/Attack_style) remembers a style per equipment category. In ordinary OSRS melee training, each point of damage gives 4 XP in the chosen skill and about 1.33 Hitpoints XP. Controlled training gives about 1.33 XP in each of Attack, Strength, Defence and Hitpoints. Changing the selection during a fight affects subsequent hits.

In Siamscape, the server checks the active style on each damaging hit. Changing style affects future hits. Walking away, losing or disconnecting preserves earned XP. The following full-bout totals assume a single style against Somchai in [gameplay.ron](../assets/definitions/gameplay.ron).

| Selection throughout | Attack | Strength | Defence | Magic | Hitpoints | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Hook | 0 | 34 | 0 | 0 | 12 | 46 |
| Balanced | 12 | 11 | 11 | 0 | 12 | 46 |
| Autocast | 0 | 0 | 0 | 34 | 12 | 46 |

The [XP drop controls](https://oldschool.runescape.wiki/w/Update%3AXP_Drops%2C_Jad_Pet_%26_Slayer) can combine simultaneous gains into one number with several icons. The [gain display](../src/ui/gains.rs) groups by default. Right-click the XP orb and choose **Detailed drops** for separate skill progress bars. Choose **Group drops** to switch back. **Hide XP drops** silences both views. The saved choice survives signing out.

With Balanced selected, win against Somchai. Expect +46 XP across the bout. A one-hit win shows all four icons together. Each level-up and unlock keeps its own text. Check the individual skill totals against the table above. The server sends one private state update per damaging hit or completed noncombat action. The client processes those updates in order, so two actions delivered in one frame keep distinct totals. The welcome message sets the starting values without replaying rewards.

For a multi-hit check, start at level 1 against Somchai. A three-point opener earns 8 Attack and 3 Hitpoints XP. Change to Kick. The next three points earn 9 Strength and 3 Hitpoints XP. The extra point comes from rounding down cumulative XP after each hit. Skipping a turn earns nothing.

For content authors, top-level GrantStyleExperience and GrantExperience in a bout specify the full amounts for depleting the trainer's health. Each award is the difference between the cumulative amounts before and after the hit. Balanced divides cumulative style XP before taking the difference so the first skill does not get every rounding remainder. Other actions, including quest advancement and its nested rewards, run once on victory.

### Finding an available action

| Intent | OSRS behaviour | Siamscape comparison |
| --- | --- | --- |
| Show only useful spells | The [spellbook](https://oldschool.runescape.wiki/w/Spellbook) has separate filters for spell type, level, supplies and other requirements. The tab menu enables filtering and a button inside the book edits it. | Choose **Ready** to check both Magic level and ingredients. Toggle it off to inspect missing requirements. The category buttons and Ready stay visible when no spells match. |
| Prepare an action while safe | Right-click the [Prayer orb](https://oldschool.runescape.wiki/w/Prayer) to configure a set and left-click to activate it. | Siamscape saves one quick prayer. Opening setup and spending charges are separate actions. |
| Resume unfinished quests | [Settings](https://oldschool.runescape.wiki/w/Settings) can hide completed quests or change their colour. | The Character view opens filtered quest lists. An active replay can also count toward lifetime completion. |
| Find a past reward | [Character Summary](https://oldschool.runescape.wiki/w/Character_Summary) links counts to detailed records. [Collection log](https://oldschool.runescape.wiki/w/Collection_log) search results link back to categories. | Open **Quests → Character → Collection log**. The count covers distinct items ever owned. Select an item to inspect current quantities and track its source. |

### Collection log

A new item adds a **New find** line to All and Game chat. Click it to open that item, even from a history search. The link is local to the discovery event. Signing in again does not replay it. Right-click a pack item or worn piece of equipment and choose **Collection log** to revisit it.

Bright icons with green names mark items the character has owned. Dim icons are still missing. Select any row to see pack and chest quantities, including zero for items since consumed or sold. Use the arrows to browse three items per page. **Track** pins a source and **Walk there** starts travelling. For workshop recipes the destination follows missing ingredients in the pack. Withdraw any stored supplies before following the route.

The server counts items acquired through play, purchases and trades once they enter the pack. An empty reserved slot or an unclaimed market offer gives no credit. Older saves start with their current pack and chest contents. Items disposed of before the log was introduced must be acquired again.

### Chat, privacy and account boundaries

The [Chat Interface](https://oldschool.runescape.wiki/w/Chat_Interface) supports filtering public messages by words and clearing private history through the Private button. [Settings](https://oldschool.runescape.wiki/w/Settings) separately controls whether split private messages remain visible when chat is hidden. These operations have different consequences.

| Action | Expected scope for Siamscape |
| --- | --- |
| Change channel view | Change visible lines and preserve the draft recipient. Already supported. |
| Filter by words | Right-click a channel and choose **Search history**. Search by name or phrase and switch tabs to narrow the results. Enter restores the surrounding lines with the bottom match in view. Escape returns to the latest messages. |
| Clear private history | Right-click Private and choose **Clear private history**. This also removes those lines from All on your client. The other player keeps their copy. |
| Disable private contact | Existing server preference. Check delivery and friend presence from a second character. |

The [logout interface](https://oldschool.runescape.wiki/w/Logout_button) also offers a world list with two favourites. A world switch changes the server session while retaining the account. Siamscape currently has a browser sign-out control and one world per server. Travelling between cities stays within that world.
