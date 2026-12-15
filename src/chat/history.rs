use std::collections::VecDeque;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Channel {
    #[default]
    All,
    Game,
    Nearby,
}

#[derive(Default)]
pub(super) struct History {
    messages: VecDeque<(Channel, String)>,
    journal: Vec<String>,
    pub filter: Channel,
    pub offset: usize,
    pub unread: u32,
}

impl History {
    pub fn show(&mut self, channel: Channel) {
        self.filter = channel;
        self.offset = 0;
        if channel != Channel::Game {
            self.unread = 0;
        }
    }

    pub fn push(&mut self, channel: Channel, line: String) {
        if channel == self.filter || self.filter == Channel::All {
            if self.offset > 0 {
                self.offset += 1;
            }
        } else if channel == Channel::Nearby {
            self.unread = self.unread.saturating_add(1);
        }
        self.messages.push_back((channel, line));
        if self.messages.iter().filter(|(c, _)| *c == channel).count() > 32
            && let Some(first) = self.messages.iter().position(|(c, _)| *c == channel)
        {
            self.messages.remove(first);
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

    pub fn visible(&self) -> impl DoubleEndedIterator<Item = &(Channel, String)> {
        self.messages
            .iter()
            .filter(|(c, _)| self.filter == Channel::All || self.filter == *c)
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
}
