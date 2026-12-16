use crate::content::{GameAction, GameDefinitions};
use std::collections::{BTreeSet, VecDeque};

type Message = (Channel, String, Option<Peer>);

// Only structured events carry links. Never interpret speech as an action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Destination {
    Object(usize),
    Live(u64),
    Spot { sender: u64, point: [f32; 2] },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Link {
    Collection(usize),
    Place {
        revision: u64,
        destination: Destination,
    },
}

struct Entry {
    link: Option<Link>,
    lines: Vec<Message>,
    summary: Option<Message>,
}

impl Entry {
    fn channel(&self) -> Channel {
        self.lines[0].0
    }

    fn display(&self, compact: bool) -> &[Message] {
        if compact && let Some(line) = &self.summary {
            return std::slice::from_ref(line);
        }
        &self.lines
    }
}

// Match complete, successful work only. A failed requirement, extra reward,
// or interleaved level message must never disappear behind a summary.
struct Receipt {
    lines: Vec<String>,
    summary: String,
}

impl Receipt {
    fn catalog(game: &GameDefinitions) -> Vec<Self> {
        game.interactions
            .iter()
            .filter(|d| d.repeatable())
            .filter_map(|d| {
                let mut lines = vec![d.prompt.clone()];
                let mut rewards = Vec::new();
                for action in &d.actions {
                    match action {
                        GameAction::ConsumeItem { .. } => (),
                        GameAction::ShowMessage { text } => lines.push(text.clone()),
                        GameAction::GiveItem { item_id, amount } => {
                            let item = game.items.iter().find(|i| i.id == *item_id)?;
                            lines.push(format!("You receive {} x{}.", item.name, amount));
                            rewards.push(format!("{} x{}", item.name, amount));
                        }
                        GameAction::GrantExperience { skill_id, amount } => {
                            let skill = game.skills.iter().find(|s| s.id == *skill_id)?;
                            let xp = format!("+{} {} XP", amount, skill.name);
                            lines.push(xp.clone());
                            rewards.push(xp);
                        }
                        GameAction::AdvanceQuest { .. } => break,
                        _ => return None,
                    }
                }
                let summary = rewards.join("   /   ");
                (!summary.is_empty() && summary.chars().count() <= 56)
                    .then_some(Self { lines, summary })
            })
            .collect()
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Channel {
    #[default]
    All,
    Game,
    Nearby,
    Private,
    Group,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Peer {
    pub id: u64,
    pub name: String,
}

#[derive(Default)]
pub(super) struct Draft {
    pub to: Option<Peer>,
    pub group: Option<u64>,
    pub text: String,
}

#[derive(Default)]
pub(super) struct History {
    messages: VecDeque<Entry>,
    receipts: Vec<Receipt>,
    pub compact: bool,
    journal: Vec<String>,
    known: BTreeSet<String>,
    pub filter: Channel,
    search: Option<String>,
    needle: String,
    pub overhead_only: bool,
    pub offset: usize,
    pub unread: u32,
    pub group_unread: u32,
    pub private_unread: u32,
}

impl History {
    pub fn welcome(&mut self, state: &crate::protocol::PlayerGameState) {
        self.known.clone_from(&state.collected);
        self.sync(&state.journal);
    }

    pub fn discoveries(&mut self, collected: &BTreeSet<String>, game: &GameDefinitions) {
        if self.known == *collected {
            return;
        }
        for (index, item) in game.items.iter().enumerate() {
            if collected.contains(&item.id) && !self.known.contains(&item.id) {
                self.add(
                    Entry {
                        link: Some(Link::Collection(index)),
                        lines: vec![(
                            Channel::Game,
                            format!("New find: {}   [ View collection ]", item.name),
                            None,
                        )],
                        summary: None,
                    },
                    false,
                );
            }
        }
        self.known.clone_from(collected);
    }

    pub fn configure(&mut self, game: &GameDefinitions) {
        self.receipts = Receipt::catalog(game);
    }

    pub fn set_compact(&mut self, enabled: bool) {
        if self.compact != enabled {
            self.compact = enabled;
            if matches!(self.filter, Channel::Game | Channel::All) {
                self.offset = 0;
            }
        }
    }

    fn transcript(&self) -> impl DoubleEndedIterator<Item = &Message> {
        self.messages
            .iter()
            .flat_map(|entry| entry.display(self.compact))
    }

    pub fn show(&mut self, channel: Channel) {
        self.filter = channel;
        self.offset = 0;
        if self.search.is_none() {
            self.mark_read(channel);
        }
    }

    pub fn search(&self) -> Option<&str> {
        self.search.as_deref()
    }

    pub fn start_search(&mut self, channel: Channel) {
        self.search.get_or_insert_with(String::new);
        self.show(channel);
    }

    pub fn edit_search(&mut self, input: Option<&str>) {
        let Some(query) = &mut self.search else {
            return;
        };
        if let Some(text) = input {
            let room = 32usize.saturating_sub(query.chars().count());
            query.extend(text.chars().filter(|c| !c.is_control()).take(room));
        } else {
            query.pop();
        }
        self.needle = query.trim().to_lowercase();
        self.offset = 0;
    }

    fn matches(&self, line: &str) -> bool {
        self.needle.is_empty() || line.to_lowercase().contains(&self.needle)
    }

    // Return to the full transcript with the selected match on its bottom row.
    pub fn end_search(&mut self, jump: bool) {
        if self.search.is_none() {
            return;
        }
        let offset = if jump && !self.needle.is_empty() {
            let Some((index, _)) = self
                .transcript()
                .rev()
                .filter(|(c, ..)| self.filter == Channel::All || *c == self.filter)
                .enumerate()
                .filter(|(_, (_, line, _))| self.matches(line))
                .nth(self.offset)
            else {
                return;
            };
            index
        } else {
            0
        };
        self.search = None;
        self.needle.clear();
        self.offset = offset;
        if offset == 0 {
            self.mark_read(self.filter);
        }
    }

    fn mark_read(&mut self, channel: Channel) {
        if matches!(channel, Channel::All | Channel::Group) {
            self.group_unread = 0;
        }
        if matches!(channel, Channel::All | Channel::Private) {
            self.private_unread = 0;
        }
        if matches!(channel, Channel::All | Channel::Nearby) {
            self.unread = 0;
        }
    }

    // Drop only local transcript entries. Keep the rolling save cursor so the
    // next player snapshot does not replay old journal lines.
    pub fn clear(&mut self, channel: Channel) {
        self.mark_read(channel);
        if channel == Channel::All {
            self.messages.clear();
            self.offset = 0;
            return;
        }
        if self.filter == channel {
            self.offset = 0;
        } else if self.filter == Channel::All && self.offset > 0 {
            // Keep the same scroll anchor if messages below it disappear.
            self.offset -= self
                .transcript()
                .rev()
                .filter(|(_, line, _)| self.matches(line))
                .take(self.offset)
                .filter(|(c, ..)| *c == channel)
                .count();
        }
        self.messages.retain(|entry| entry.channel() != channel);
        self.offset = self.offset.min(self.visible().count().saturating_sub(1));
    }

    pub fn share_place(
        &mut self,
        revision: u64,
        destination: Destination,
        label: String,
        outgoing: bool,
    ) {
        self.add(
            Entry {
                link: Some(Link::Place {
                    revision,
                    destination,
                }),
                lines: vec![(Channel::Group, format!("[Map]  {label}"), None)],
                summary: None,
            },
            outgoing,
        );
    }

    pub fn expire_places(&mut self) {
        self.retire_links(None);
    }

    pub fn retire_links(&mut self, only: Option<Destination>) {
        for entry in &mut self.messages {
            if matches!(entry.link, Some(Link::Place { destination, .. }) if only.is_none_or(|d| destination == d))
            {
                entry.link = None;
                entry.lines[0].1 = entry.lines[0].1.replacen("[Map]  ", "", 1);
            }
        }
    }

    pub fn push(&mut self, channel: Channel, line: String) {
        self.append(channel, line, None, false);
    }

    pub fn speech(&mut self, owner: u64, name: &str, text: &str, outgoing: bool) {
        if !self.overhead_only {
            self.append(
                Channel::Nearby,
                format!("{name}  >  {text}"),
                (!outgoing).then(|| Peer {
                    id: owner,
                    name: name.into(),
                }),
                outgoing,
            );
        }
    }

    pub fn append(&mut self, channel: Channel, line: String, peer: Option<Peer>, outgoing: bool) {
        self.add(
            Entry {
                link: None,
                lines: vec![(channel, line, peer)],
                summary: None,
            },
            outgoing,
        );
    }

    fn add(&mut self, entry: Entry, outgoing: bool) {
        let channel = entry.channel();
        let count = entry
            .display(self.compact)
            .iter()
            .filter(|(_, line, _)| self.matches(line))
            .count();
        if (channel == self.filter || self.filter == Channel::All) && count > 0 {
            if self.offset > 0 {
                self.offset += count;
            }
        } else if !outgoing && channel == Channel::Group {
            self.group_unread = self.group_unread.saturating_add(1);
        } else if !outgoing && channel == Channel::Private {
            self.private_unread = self.private_unread.saturating_add(1);
        } else if !outgoing && channel == Channel::Nearby {
            self.unread = self.unread.saturating_add(1);
        }
        self.messages.push_back(entry);
        if self
            .messages
            .iter()
            .filter(|e| e.channel() == channel)
            .count()
            > 32
            && let Some(first) = self.messages.iter().position(|e| e.channel() == channel)
        {
            self.messages.remove(first);
        }
    }

    // Preserve the conversation log, but remove reply targets for an ignored player.
    pub fn unlink(&mut self, id: u64) {
        for (_, _, peer) in self.messages.iter_mut().flat_map(|e| &mut e.lines) {
            if peer.as_ref().is_some_and(|p| p.id == id) {
                *peer = None;
            }
        }
    }

    // Server saves have a rolling journal. Client-only notices may also have
    // been appended since the last snapshot. Never put chat in the save.
    pub fn sync(&mut self, journal: &[String]) {
        if self.journal == journal {
            return;
        }
        let common = self
            .journal
            .iter()
            .zip(journal)
            .take_while(|(a, b)| a == b)
            .count();
        let overlap = (1..=journal.len().min(self.journal.len()))
            .rev()
            .find(|n| self.journal.ends_with(&journal[..*n]))
            .unwrap_or_default();
        let mut pending = &journal[common.max(overlap)..];
        while let Some((first, tail)) = pending.split_first() {
            if let Some(receipt) = self.receipts.iter().find(|r| pending.starts_with(&r.lines)) {
                let (lines, rest) = pending.split_at(receipt.lines.len());
                self.add(
                    Entry {
                        link: None,
                        lines: lines
                            .iter()
                            .map(|line| (Channel::Game, line.clone(), None))
                            .collect(),
                        summary: Some((Channel::Game, receipt.summary.clone(), None)),
                    },
                    false,
                );
                pending = rest;
            } else {
                self.push(Channel::Game, first.clone());
                pending = tail;
            }
        }
        self.journal.clear();
        self.journal.extend_from_slice(journal);
    }

    pub fn visible(&self) -> impl DoubleEndedIterator<Item = &Message> {
        self.rows().map(|(message, _)| message)
    }

    pub fn rows(&self) -> impl DoubleEndedIterator<Item = (&Message, Option<Link>)> {
        self.messages
            .iter()
            .filter(|entry| self.filter == Channel::All || self.filter == entry.channel())
            .flat_map(|entry| {
                entry
                    .display(self.compact)
                    .iter()
                    .map(move |line| (line, entry.link))
            })
            .filter(|((_, line, _), _)| self.matches(line))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stopping_one_live_link_preserves_other_members_and_snapshot_links() {
        let mut h = History::default();
        let links = [
            Destination::Live(12),
            Destination::Live(4),
            Destination::Spot {
                sender: 12,
                point: [3., 4.],
            },
        ];
        for link in links {
            h.share_place(5, link, "Group map".into(), false);
        }
        h.retire_links(Some(links[0]));
        let active = h.rows().filter_map(|(_, link)| link).collect::<Vec<_>>();
        assert_eq!(
            active,
            links[1..]
                .iter()
                .map(|&destination| Link::Place {
                    revision: 5,
                    destination
                })
                .collect::<Vec<_>>()
        );
        h.expire_places();
        assert!(h.rows().all(|(_, link)| link.is_none()));
    }

    #[test]
    fn shared_spots_are_distinct_snapshots_and_expire_together() {
        let mut h = History::default();
        let spots =
            [[-141.5, -658.], [0., 12.]].map(|point| Destination::Spot { sender: 7, point });
        for spot in spots {
            h.share_place(31, spot, "Pim / Meeting spot".into(), false);
        }
        assert_eq!(
            h.rows().map(|(_, link)| link).collect::<Vec<_>>(),
            spots.map(|destination| Some(Link::Place {
                revision: 31,
                destination
            }))
        );
        h.expire_places();
        assert!(h.rows().all(|(_, link)| link.is_none()));
    }

    #[test]
    fn shared_places_keep_identity_in_search_and_expire_on_roster_change() {
        let mut h = History::default();
        h.show(Channel::Game);
        h.share_place(
            42,
            Destination::Object(9),
            "Mali  /  Lotus Chest  /  Bangkok".into(),
            true,
        );
        h.share_place(
            42,
            Destination::Object(18),
            "Dao  /  Lotus Chest  /  Bagan".into(),
            false,
        );
        assert_eq!(h.group_unread, 1);
        h.push(
            Channel::Group,
            "[Map]  Dao  /  Lotus Chest  /  Bagan".into(),
        );
        h.start_search(Channel::All);
        h.edit_search(Some("Chest"));
        assert_eq!(
            h.rows().map(|(_, link)| link).collect::<Vec<_>>(),
            [
                Some(Link::Place {
                    revision: 42,
                    destination: Destination::Object(9)
                }),
                Some(Link::Place {
                    revision: 42,
                    destination: Destination::Object(18)
                }),
                None
            ]
        );
        h.expire_places();
        assert_eq!(h.visible().count(), 3);
        assert!(h.rows().all(|(_, link)| link.is_none()));
        assert_eq!(h.visible().filter(|m| m.1.starts_with("[Map]")).count(), 1);
    }

    #[test]
    fn discoveries_link_once_and_survive_search_without_linking_speech() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let mut h = History::default();
        let mut state = crate::protocol::PlayerGameState::default();
        state.collected.insert(game.items[0].id.clone());
        h.welcome(&state);
        h.discoveries(&state.collected, &game);
        assert_eq!(h.rows().count(), 0);
        for i in [2, 1] {
            state.collected.insert(game.items[i].id.clone());
        }
        h.discoveries(&state.collected, &game);
        h.discoveries(&state.collected, &game);
        assert_eq!(
            h.rows().map(|(_, i)| i).collect::<Vec<_>>(),
            [Some(Link::Collection(1)), Some(Link::Collection(2))]
        );
        let copy = h.visible().next().unwrap().1.clone();
        h.speech(5, "Other", &copy, false);
        h.set_compact(true);
        h.start_search(Channel::All);
        h.edit_search(Some(&game.items[1].name));
        assert_eq!(
            h.rows().map(|(_, i)| i).collect::<Vec<_>>(),
            [Some(Link::Collection(1)), None]
        );
        h.clear(Channel::Game);
        h.welcome(&state);
        h.discoveries(&state.collected, &game);
        assert_eq!(h.rows().count(), 1);
        assert!(h.rows().next().unwrap().1.is_none());
    }
    #[test]
    fn compact_work_preserves_progress_failures_and_the_original_transcript() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let mut h = History::default();
        h.configure(&game);
        let mut state = crate::protocol::PlayerGameState::default();
        state.skill_xp.insert("fishing".into(), 80);
        let work = |id: &str| game.interactions.iter().find(|d| d.id == id).unwrap();
        assert!(crate::actions::apply_interaction(
            &mut state,
            &game,
            work("fish_prawns")
        ));
        assert!(!crate::actions::apply_interaction(
            &mut state,
            &game,
            work("weave_basket")
        ));
        h.sync(&state.journal);
        h.set_compact(true);
        let displayed = |h: &History| h.visible().map(|line| line.1.clone()).collect::<Vec<_>>();
        let lines = displayed(&h);
        assert_eq!(lines[0], "River Prawn x1   /   +15 Fishing XP");
        assert!(lines.contains(&"Your Fishing level is now 2!".into()));
        assert!(lines.contains(&"Unlocked Haul with basket".into()));
        assert!(lines.last().unwrap().starts_with("You need"));
        h.speech(1, "Dao", "Check prawn trap", false);
        assert_eq!(h.visible().count(), lines.len() + 1);
        h.show(Channel::Game);
        assert_eq!(displayed(&h), lines);
        h.start_search(Channel::Game);
        h.edit_search(Some("prawn"));
        assert_eq!(h.visible().count(), 1);
        h.end_search(true);
        assert_eq!(h.visible().rev().nth(h.offset).unwrap().1, lines[0]);
        h.set_compact(false);
        assert_eq!(displayed(&h), state.journal);
        h.clear(Channel::Game);
        h.set_compact(true);
        h.sync(&state.journal);
        assert_eq!(h.visible().count(), 0);
        h.show(Channel::All);
        assert_eq!(h.visible().count(), 1);
    }

    #[test]
    fn compact_recipe_keeps_quest_messages_and_scroll_anchor() {
        let game: GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let mut h = History::default();
        h.configure(&game);
        h.set_compact(true);
        h.push(Channel::Nearby, "anchor".into());
        h.push(Channel::Private, "later".into());
        h.offset = 1;
        let mut state = crate::protocol::PlayerGameState::default();
        let order = game
            .interactions
            .iter()
            .find(|d| d.id == "accept_salt")
            .unwrap();
        let harvest = game
            .interactions
            .iter()
            .find(|d| d.id == "collect_salt")
            .unwrap();
        assert!(crate::actions::apply_interaction(&mut state, &game, order));
        h.sync(&state.journal);
        let before = h.visible().count();
        assert!(crate::actions::apply_interaction(
            &mut state, &game, harvest
        ));
        h.sync(&state.journal);
        assert_eq!(h.visible().count(), before + 2);
        assert!(h.visible().next_back().unwrap().1.starts_with("Next:"));
        assert_eq!(h.visible().rev().nth(h.offset).unwrap().1, "anchor");
        h.set_compact(false);
        assert_eq!(h.visible().count(), state.journal.len() + 2);
    }

    #[test]
    fn search_anchors_across_channels_and_preserves_reply_identity() {
        let mut h = History::default();
        h.push(Channel::Game, "Collected a lotus".into());
        h.push(Channel::Nearby, "Next stop".into());
        let peer = Peer {
            id: 42,
            name: "Mali".into(),
        };
        h.append(
            Channel::Private,
            "From Mali  >  LOTUS".into(),
            Some(peer.clone()),
            false,
        );
        h.push(Channel::Game, "Finished".into());
        h.start_search(Channel::All);
        h.edit_search(Some("Lotus"));
        assert_eq!(h.visible().count(), 2);
        assert_eq!(h.visible().next_back().unwrap().2.as_ref(), Some(&peer));
        h.show(Channel::Nearby);
        assert_eq!(h.visible().count(), 0);
        h.end_search(true);
        assert_eq!(h.search(), Some("Lotus"));
        h.show(Channel::All);
        h.end_search(true);
        assert_eq!(h.offset, 1);
        assert_eq!(
            h.visible().rev().nth(h.offset).unwrap().2.as_ref(),
            Some(&peer)
        );
        assert_eq!(h.visible().count(), 4);
    }

    #[test]
    fn search_scroll_counts_matching_lines_only_and_clears_locally() {
        let mut h = History::default();
        h.push(Channel::Game, "First XP".into());
        h.push(Channel::Private, "Second XP".into());
        h.start_search(Channel::All);
        h.edit_search(Some("xp"));
        h.offset = 1;
        h.push(Channel::Nearby, "Mali".into());
        assert_eq!((h.unread, h.offset), (1, 1));
        h.push(Channel::Group, "XP!".into());
        assert_eq!(h.offset, 2);
        h.clear(Channel::Private);
        assert_eq!(h.offset, 1);
        h.end_search(true);
        assert_eq!(h.offset, 2);
        assert_eq!(h.visible().rev().nth(h.offset).unwrap().1, "First XP");
        h.start_search(Channel::All);
        h.edit_search(Some("กข"));
        h.edit_search(None);
        assert_eq!(h.search(), Some("ก"));
        h.end_search(false);
        assert_eq!((h.offset, h.visible().count(), h.unread), (0, 3, 0));
    }

    #[test]
    fn clearing_a_channel_keeps_other_badges_and_the_rolling_save_cursor() {
        let mut h = History::default();
        h.sync(&["one".into(), "two".into()]);
        h.show(Channel::Game);
        h.push(Channel::Nearby, "speech".into());
        h.push(Channel::Private, "reply".into());
        h.push(Channel::Group, "party".into());
        h.clear(Channel::Private);
        assert_eq!((h.unread, h.private_unread, h.group_unread), (1, 0, 1));
        assert_eq!(h.visible().count(), 2);
        h.clear(Channel::Game);
        h.sync(&["two".into(), "three".into()]);
        assert_eq!(h.visible().next().unwrap().1, "three");
        h.show(Channel::All);
        assert_eq!(h.visible().count(), 3);
        h.clear(Channel::All);
        h.sync(&["two".into(), "three".into()]);
        assert_eq!(h.visible().count(), 0);
    }

    #[test]
    fn overhead_only_skips_new_speech_without_losing_scroll_position() {
        let mut h = History::default();
        h.push(Channel::Game, "anchor".into());
        h.push(Channel::Nearby, "old".into());
        h.push(Channel::Private, "friend".into());
        h.offset = 2;
        h.overhead_only = true;
        h.speech(1, "Mali", "hidden", false);
        assert_eq!((h.visible().count(), h.offset), (3, 2));
        h.clear(Channel::Nearby);
        assert_eq!(h.offset, 1);
        assert_eq!(h.visible().rev().nth(h.offset).unwrap().1, "anchor");
        h.show(Channel::Group);
        h.speech(1, "Mali", "still hidden", false);
        assert_eq!(h.unread, 0);
        h.show(Channel::Nearby);
        h.push(Channel::Nearby, "Ignore list updated".into());
        assert_eq!(h.visible().count(), 1);
        h.clear(Channel::Nearby);
        h.show(Channel::Group);
        h.overhead_only = false;
        h.speech(1, "Mali", "back", false);
        assert_eq!(h.unread, 1);
        h.show(Channel::Nearby);
        assert_eq!(h.visible().count(), 1);
    }

    #[test]
    fn merged_timeline_and_filters_survive_rolling_saves() {
        let mut h = History::default();
        h.sync(&["a".into(), "b".into()]);
        h.push(Channel::Nearby, "hi".into());
        h.sync(&["b".into(), "c".into()]);
        h.sync(&["b".into(), "c".into()]);
        assert_eq!(
            h.visible().map(|m| m.1.as_str()).collect::<Vec<_>>(),
            ["a", "b", "hi", "c"]
        );
        h.show(Channel::Game);
        h.offset = 1;
        h.push(Channel::Nearby, "again".into());
        assert_eq!((h.visible().count(), h.offset, h.unread), (3, 1, 1));
        h.show(Channel::Nearby);
        assert_eq!((h.visible().count(), h.offset, h.unread), (2, 0, 0));
    }

    #[test]
    fn group_draft_and_unread_are_independent_of_view() {
        let mut h = History::default();
        h.show(Channel::Group);
        let draft = Draft {
            group: Some(72),
            text: "Hello".into(),
            ..Default::default()
        };
        h.show(Channel::Private);
        h.append(Channel::Group, draft.text, None, true);
        h.push(Channel::Group, "Reply".into());
        h.show(Channel::Nearby);
        assert_eq!(draft.group, Some(72));
        assert_eq!((h.group_unread, h.visible().count()), (1, 0));
        h.show(Channel::All);
        assert_eq!((h.group_unread, h.visible().count()), (0, 2));
    }

    #[test]
    fn chat_and_game_have_independent_limits() {
        let mut h = History::default();
        h.push(Channel::Game, "hello".into());
        for i in 0..45 {
            h.push(Channel::Nearby, i.to_string());
        }
        assert_eq!(h.visible().count(), 33);
        h.show(Channel::Nearby);
        assert_eq!(h.visible().next().unwrap().1, "13");
    }

    #[test]
    fn private_lines_and_badges_stay_separate() {
        let mut h = History::default();
        let peer = Peer {
            id: 7,
            name: "Dao".into(),
        };
        h.show(Channel::Game);
        h.append(
            Channel::Private,
            "From Dao".into(),
            Some(peer.clone()),
            false,
        );
        h.push(Channel::Nearby, "Dao".into());
        h.show(Channel::Nearby);
        assert_eq!((h.unread, h.private_unread), (0, 1));
        assert!(h.visible().next().unwrap().2.is_none());
        h.show(Channel::Private);
        assert_eq!(h.private_unread, 0);
        assert_eq!(h.visible().next().unwrap().2.as_ref(), Some(&peer));
        h.push(Channel::Nearby, "new".into());
        assert_eq!(h.unread, 1);
        h.show(Channel::All);
        assert_eq!((h.visible().count(), h.unread), (3, 0));
    }

    #[test]
    fn changing_filters_keeps_the_draft_recipient_and_only_incoming_messages_count() {
        let mut h = History::default();
        let peer = Peer {
            id: 4,
            name: "Mali".into(),
        };
        let draft = Draft {
            to: Some(peer.clone()),
            group: None,
            text: "Meet here".into(),
        };
        h.show(Channel::Nearby);
        h.append(Channel::Private, draft.text, draft.to, true);
        assert_eq!(h.private_unread, 0);
        assert_eq!(h.messages[0].lines[0].2.as_ref(), Some(&peer));
        h.append(Channel::Private, "Reply".into(), Some(peer), false);
        assert_eq!(h.private_unread, 1);
    }

    #[test]
    fn unlink_preserves_messages_and_other_same_name_replies() {
        let mut history = History::default();
        for id in [4, 5] {
            history.append(
                Channel::Private,
                "From Mali".into(),
                Some(Peer {
                    id,
                    name: "Mali".into(),
                }),
                false,
            );
        }
        history.unlink(4);
        assert_eq!(history.visible().count(), 2);
        assert!(history.messages[0].lines[0].2.is_none());
        assert_eq!(history.messages[1].lines[0].2.as_ref().unwrap().id, 5);
    }
}
