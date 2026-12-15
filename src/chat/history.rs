use std::collections::VecDeque;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Channel {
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
    messages: VecDeque<(Channel, String, Option<Peer>)>,
    journal: Vec<String>,
    pub filter: Channel,
    pub offset: usize,
    pub unread: u32,
    pub group_unread: u32,
    pub private_unread: u32,
}

impl History {
    pub fn show(&mut self, channel: Channel) {
        self.filter = channel;
        self.offset = 0;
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

    pub fn push(&mut self, channel: Channel, line: String) {
        self.append(channel, line, None, false);
    }

    pub fn append(&mut self, channel: Channel, line: String, peer: Option<Peer>, outgoing: bool) {
        if channel == self.filter || self.filter == Channel::All {
            if self.offset > 0 {
                self.offset += 1;
            }
        } else if !outgoing && channel == Channel::Group {
            self.group_unread = self.group_unread.saturating_add(1);
        } else if !outgoing && channel == Channel::Private {
            self.private_unread = self.private_unread.saturating_add(1);
        } else if !outgoing && channel == Channel::Nearby {
            self.unread = self.unread.saturating_add(1);
        }
        self.messages.push_back((channel, line, peer));
        if self.messages.iter().filter(|(c, ..)| *c == channel).count() > 32
            && let Some(first) = self.messages.iter().position(|(c, ..)| *c == channel)
        {
            self.messages.remove(first);
        }
    }

    // Preserve the conversation log, but remove reply targets for an ignored player.
    pub fn unlink(&mut self, id: u64) {
        for (_, _, peer) in &mut self.messages {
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
        for line in &journal[common.max(overlap)..] {
            self.push(Channel::Game, line.clone());
        }
        self.journal.clear();
        self.journal.extend_from_slice(journal);
    }

    pub fn visible(&self) -> impl DoubleEndedIterator<Item = &(Channel, String, Option<Peer>)> {
        self.messages
            .iter()
            .filter(|(c, ..)| self.filter == Channel::All || self.filter == *c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(h.messages[0].2.as_ref(), Some(&peer));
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
        assert!(history.messages[0].2.is_none());
        assert_eq!(history.messages[1].2.as_ref().unwrap().id, 5);
    }
}
