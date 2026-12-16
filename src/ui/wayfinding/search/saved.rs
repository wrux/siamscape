//! Personal destinations share the chart search overlay and its route preview.
//! The server owns the list. A typed label does not travel in a public snapshot.
use super::*;
use crate::protocol::{BOOKMARK_LENGTH, Bookmark, BookmarkEdit, PlayerGameState};

#[derive(Default)]
pub(super) struct Saved {
    selected: usize,
    enter: bool,
    edit: Option<Edit>,
}

enum Edit {
    Name(String),
    Remove(Bookmark),
}

fn area(db: &ContentDatabase, p: Vec2) -> &str {
    db.world
        .districts
        .iter()
        .filter(|d| {
            let [l, t, r, b] = d.bounds;
            Rect::new(l, t, r, b).contains(p)
        })
        .min_by_key(|d| d.city)
        .map_or("Country Roads", |d| d.name.as_str())
}

impl Saved {
    // Return true when Esc closes the entire panel.
    pub fn key(&mut self, event: &KeyboardInput, state: &PlayerGameState) -> bool {
        let rows = (state.bookmarks.len() + 1).min(ROWS);
        match event.key_code {
            KeyCode::Escape => return self.edit.take().is_none(),
            KeyCode::Enter | KeyCode::NumpadEnter if !event.repeat => self.enter = true,
            KeyCode::ArrowUp if self.edit.is_none() => {
                self.selected = (self.selected + rows - 1) % rows
            }
            KeyCode::ArrowDown if self.edit.is_none() => self.selected = (self.selected + 1) % rows,
            _ => {
                if let Some(Edit::Name(name)) = &mut self.edit {
                    if event.key_code == KeyCode::Backspace {
                        name.pop();
                    } else if let Some(text) = &event.text {
                        let room = BOOKMARK_LENGTH.saturating_sub(name.chars().count());
                        name.extend(text.chars().filter(|c| !c.is_control()).take(room));
                    }
                }
            }
        }
        false
    }

    pub fn activate(
        &mut self,
        click: Option<usize>,
        right: bool,
        session: &mut GameSession,
        network: &NetworkClient,
        db: &ContentDatabase,
        here: Vec2,
    ) -> Option<(usize, Place)> {
        let enter = std::mem::take(&mut self.enter);
        let state = &mut session.state;
        self.selected = self.selected.min(state.bookmarks.len()).min(ROWS - 1);
        let row = click.or(enter.then_some(self.selected))?;
        if row > state.bookmarks.len() {
            return None;
        }
        if self.selected != row {
            self.edit = None;
            self.selected = row;
        }
        let existing = state.bookmarks.get(row);
        if right {
            self.edit = existing.cloned().map(Edit::Remove);
        } else if let Some(edit) = self.edit.take() {
            let change = match edit {
                Edit::Name(name) if name.trim().is_empty() => {
                    self.edit = Some(Edit::Name(String::new()));
                    return None;
                }
                Edit::Name(name) => BookmarkEdit::Save {
                    slot: (0..ROWS).find(|&slot| state.bookmark(slot).is_none())?,
                    name,
                },
                Edit::Remove(expected) => BookmarkEdit::Remove { expected },
            };
            network.bookmark(state, change, here);
        } else if let Some(b) = existing {
            let point = Vec2::from_array(b.point);
            let mut place = Place::meeting(b.name.clone(), point);
            place.area = area(db, point).into();
            return Some((b.slot, place));
        } else {
            self.edit = Some(Edit::Name(String::new()));
        }
        None
    }

    pub fn row(
        &self,
        part: &Part,
        state: &PlayerGameState,
        db: &ContentDatabase,
        here: Vec2,
    ) -> String {
        match part {
            Part::Input => match &self.edit {
                Some(Edit::Name(name)) => format!("Name this spot   /   {name}|"),
                Some(Edit::Remove(b)) => format!("Forget {}?", b.name),
                None => format!("Saved places   /   {}", area(db, here)),
            },
            Part::Footer => match self.edit {
                Some(Edit::Remove(_)) => "Click the red row or press Enter to forget. Esc cancels.",
                Some(Edit::Name(_)) => {
                    "Type a name and press Enter to save where you stand. Esc cancels."
                }
                None if state.bookmarks.is_empty() => {
                    "Choose Save here to name your current position."
                }
                None => "Click a place to preview the route. Right-click to forget it.",
            }
            .into(),
            Part::Result(i) => {
                let n = i + 1;
                if *i == self.selected {
                    match &self.edit {
                        Some(Edit::Name(_)) => {
                            return format!(
                                "{n}    Save here    /    {}    /    {:.0}, {:.0}",
                                area(db, here),
                                here.x,
                                here.y
                            );
                        }
                        Some(Edit::Remove(b)) => return format!("{n}    Forget {}", b.name),
                        None => {}
                    }
                }
                match state.bookmarks.get(*i) {
                    Some(b) => {
                        let p = Vec2::from_array(b.point);
                        format!(
                            "{n}    {}    /    {}    /    {:.0} units",
                            b.name,
                            area(db, p),
                            here.distance(p)
                        )
                    }
                    None => format!(
                        "+   Save here    /    {} of {ROWS} places used",
                        state.bookmarks.len()
                    ),
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn tint(&self, row: usize, hovered: bool) -> Color {
        if self.selected == row && matches!(self.edit, Some(Edit::Remove(_))) {
            Color::srgb(0.54, 0.11, 0.07)
        } else if hovered {
            Color::srgb(0.46, 0.22, 0.09)
        } else if row == self.selected {
            Color::srgb(0.04, 0.32, 0.28)
        } else {
            INK
        }
    }
}
