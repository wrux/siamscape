# Siamscape interface notes

The reference screenshots show a compact side panel and a fixed set of controls around the world view. These notes distinguish reference behaviour from features available in the prototype.

| Area | Reference behaviour | Siamscape implementation |
| --- | --- | --- |
| [Interface](https://oldschool.runescape.wiki/w/Interface) | Inventory, skills, quests, equipment and combat share the side area. Other panels include prayer, magic, social controls and settings. | Five icon tabs share one cabinet. Hover for names and shortcuts. The prayer control lives in the bout panel. |
| [Skills](https://oldschool.runescape.wiki/w/Skill) and [total level](https://oldschool.runescape.wiki/w/Stats) | The upper number shows the current value, the lower the underlying level. XP details are available on hover. | Three columns of seven. Hitpoints and Prayer show remaining and maximum resources in a bout. Elsewhere both numbers show skill level. Hover for the exact threshold, click for activities, travel and goals. The footer includes total XP. |
| [Combat options](https://oldschool.runescape.wiki/w/Attack_style) | Gear category determines available styles and which skill gains XP. The last choice is remembered per category. | Unarmed and hand wraps each have three styles. The server validates the active category and uses the selected style when awarding the melee portion of training XP. Existing skill IDs remain stable. |
| [Combat level](https://oldschool.runescape.wiki/w/Combat_level) | Combine the defensive base with the strongest contribution from melee, Ranged or Magic. Round down at the end. | Calculated from saved skill XP. New characters start at level 1 in Hitpoints. The gym grants additional health for a bout. |
| [Auto retaliate](https://oldschool.runescape.wiki/w/Auto_Retaliate) | Controls automatic responses to an attack. | Bouts begin by mutual interaction. With automatic responses off, the opening turn still happens. Click Strike to queue each following turn. The wraps grant one special per bout. |
| [Chat](https://oldschool.runescape.wiki/w/Chat_Interface) | Filters separate game messages, nearby speech, private conversations, channels and trade. The send channel may differ from the displayed filter. | All merges game events and nearby speech. Game and Nearby isolate each stream. Enter always addresses nearby players. The other channels do not exist yet. |
| [Inventory](https://oldschool.runescape.wiki/w/Inventory_slot) | A 28-slot inventory limits what can be carried. | Four columns with 20 stacks per page. Preserves existing item storage, drag, swap, combinations and equipment. |
| [Minimap](https://oldschool.runescape.wiki/w/Minimap) and [XP drops](https://oldschool.runescape.wiki/w/Update%3AXP_Drops%2C_Jad_Pet_%26_Slayer) | Compass, world map, XP control and status orbs share a corner. The orbs show health, Prayer, run energy and special energy. | Rotating local map, north reset, map travel, run gauge and automatic XP drops. Health and Prayer remain at the top of a bout, special energy in Combat. |
| [Quick prayers](https://oldschool.runescape.wiki/w/Quick_prayers) | Choose a prayer set through a context menu and toggle it with a click. | One ward with a single button or P shortcut. No preset editor. |

## Adding combat equipment

Add a category in the combat list in gameplay.ron. Give it a stable ID, a display name, styles with unique IDs and valid skill IDs, and an optional special damage value. Attach the category ID to a Hands equipment definition through its combat field. Categories share a saved selection across items. The unarmed category is the fallback. Use GrantStyleExperience for the variable part of a reward and GrantExperience for fixed rewards such as Hitpoints. Both are applied through the same transaction.

## Other interface behaviour

The [interface overview](https://oldschool.runescape.wiki/w/Interface) and [settings reference](https://oldschool.runescape.wiki/w/Settings) describe several other panels and layout choices.

- **Layout and controls.** Fixed and resizable layouts arrange the side controls differently. The modern resizable arrangement attaches controls to the lower edge. Background transparency, key bindings, audio and chat settings belong to player preferences. Siamscape currently scales the HUD with the window and uses fixed numeric shortcuts.
- **Character and quests.** Account statistics, quest status and area achievements are separate views. Quest colours progress from red to yellow to green. The prototype has a paged journal with quest details, destination tracking and walking. Area achievements and an account statistics page are still absent.
- **Equipment.** The reference separates eleven worn slots from carried inventory. This game supports Hands, Back and Waist. A worn item stays in the pack and has a coloured marker. Removing gear keeps it in inventory.
- **Magic.** A spellbook communicates availability before the player acts. A spell with a level requirement above the player's level appears disabled. Siamscape currently has Magic training and a skill guide but no spellbook.
- **Social controls.** Friends, ignored players, clan membership, guest channels and activity groups have distinct controls. Private message permissions are separate from the current chat filter. Grouping can lead to an activity entrance and its chat channel. Siamscape offers local chat, skill comparison, follow, gestures and temporary meeting markers.
- **Emotes and music.** Emotes select character animations. Music tracks are associated with locations. Siamscape places three gestures directly under the chat box and has no music browser.
- **Temporary interfaces.** A dialogue or guide uses input while open. In Siamscape, Escape backs out of the active panel. Typing in chat suppresses gameplay shortcuts. The wheel over the chat log reviews history while the wheel over the world changes camera distance.
