use super::*;
use crate::{
    content::{Dialogue, Reply},
    game::PendingInteraction,
    world::WorldInteractable,
};
use std::collections::HashMap;

#[derive(Default, Resource)]
pub(crate) struct Conversation {
    active: Option<Speaker>,
    root: Option<Entity>,
    dirty: bool,
}
struct Speaker {
    target: WorldInteractable,
    dialogue: Dialogue,
    answer: Option<String>,
}
impl Conversation {
    pub fn speaker(&self) -> Option<&str> {
        self.active.as_ref().map(|s| s.target.object_id.as_str())
    }
    pub fn open(&self) -> bool {
        self.active.is_some()
    }
    pub fn start(
        &mut self,
        target: WorldInteractable,
        mut dialogue: Dialogue,
        quests: &HashMap<String, String>,
    ) {
        dialogue.choices.retain(|c| c.visible(quests));
        self.active = Some(Speaker {
            target,
            dialogue,
            answer: None,
        });
        self.dirty = true;
    }
    pub fn close(&mut self) {
        self.active = None;
        self.dirty = true;
    }
}
#[derive(Component, Copy, Clone)]
pub(crate) enum OptionButton {
    Select(usize),
    Back,
    Close,
}
const REST: Color = Color::srgb(0.94, 0.82, 0.62);
const HOVER: Color = Color::srgb(1., 0.93, 0.73);
const RUSSET: Color = Color::srgb(0.48, 0.16, 0.08);
fn button(p: &mut ChildSpawnerCommands, action: OptionButton, text: &str) {
    p.spawn((
        action,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(10), px(5)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.68, 0.48, 0.25)),
        BackgroundColor(REST),
        children![label(text, 16., INK)],
    ));
}
fn draw(p: &mut ChildSpawnerCommands, s: &Speaker) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        ..default()
    })
    .with_children(|p| {
        p.spawn(label(&s.dialogue.speaker, 22., RUSSET));
        button(p, OptionButton::Close, "Goodbye");
    });
    p.spawn(label(
        s.answer.as_deref().unwrap_or(&s.dialogue.text),
        17.,
        INK,
    ));
    if s.answer.is_some() {
        button(p, OptionButton::Back, "Back");
    } else {
        for (i, c) in s.dialogue.choices.iter().enumerate() {
            button(
                p,
                OptionButton::Select(i),
                &format!("{}   {}", i + 1, c.label),
            );
        }
    }
}

pub(crate) fn update(
    mut commands: Commands,
    mut state: ResMut<Conversation>,
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    mut pending: ResMut<PendingInteraction>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut buttons: Query<(&OptionButton, &RelativeCursorPosition, &mut BackgroundColor)>,
) {
    let state = &mut *state;
    let follow_up = |id: &str| {
        db.game
            .interactions
            .iter()
            .find(|d| d.id == id && !d.follow_up.is_empty())
    };
    // Only advance the text when the server has accepted the transaction.
    if let Some(s) = &mut state.active {
        for choice in &s.dialogue.choices {
            if let Reply::Act(id) = &choice.reply
                && let Some(def) = follow_up(id)
                && let Some(&count) = session.state.dialogue_steps.get(id)
                && let Some(line) = def.response(count)
                && s.dialogue.text != line
            {
                s.dialogue.text = line.into();
                state.dirty = true;
            }
        }
    }
    if state.open()
        && keys.any_just_pressed([
            KeyCode::Escape,
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
        ])
    {
        state.close();
    }
    if !state.dirty
        && let Some(s) = &mut state.active
    {
        let mut selected = None;
        for (&action, cursor, mut color) in &mut buttons {
            color.set_if_neq(BackgroundColor(if cursor.cursor_over() {
                HOVER
            } else {
                REST
            }));
            if cursor.cursor_over() {
                feedback.interactive = true;
                if mouse.just_pressed(MouseButton::Left) {
                    selected = Some(action);
                }
            }
        }
        let digits = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
        ];
        if s.answer.is_some() {
            if keys.just_pressed(KeyCode::Space) {
                selected = Some(OptionButton::Back);
            }
        } else if let Some(i) = digits
            .iter()
            .take(s.dialogue.choices.len())
            .position(|&key| keys.just_pressed(key))
        {
            selected = Some(OptionButton::Select(i));
        }
        if let Some(action) = selected {
            state.dirty = true;
            match action {
                OptionButton::Close => state.active = None,
                OptionButton::Back => s.answer = None,
                OptionButton::Select(i) => match &s.dialogue.choices[i].reply {
                    Reply::Ask(text) => s.answer = Some(text.clone()),
                    Reply::Act(id) => {
                        let continuing = follow_up(id);
                        if let Some(def) = continuing {
                            for action in &def.actions {
                                if let crate::content::GameAction::ConsumeItem { item_id, .. } =
                                    action
                                    && u64::from(
                                        *session.state.inventory.get(item_id).unwrap_or(&0),
                                    ) < def.item_cost(item_id)
                                {
                                    s.answer =
                                        Some("Your pack comes up empty. Maybe next time.".into());
                                    return;
                                }
                            }
                        }
                        let mut target = s.target.clone();
                        target.interaction_id = id.clone();
                        pending.0 = Some(target);
                        if continuing.is_none() {
                            state.active = None;
                        }
                    }
                },
            }
        }
    }
    if !state.dirty {
        return;
    }
    state.dirty = false;
    if let Some(root) = state.root.take() {
        commands.entity(root).despawn();
    }
    let Some(s) = &state.active else { return };
    state.root = Some(
        commands
            .spawn((
                GlobalZIndex(135),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(12),
                    bottom: px(12),
                    width: px(570),
                    max_width: percent(69),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                    padding: UiRect::all(px(17)),
                    border: UiRect::all(px(4)),
                    border_radius: BorderRadius::all(px(7)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.87, 0.73, 0.52)),
                BorderColor::all(INK),
            ))
            .with_children(|p| draw(p, s))
            .id(),
    );
}
