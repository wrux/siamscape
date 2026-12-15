use super::*;
use crate::{
    content::{GameAction, InteractionDefinition},
    protocol::PlayerGameState,
};

#[derive(Resource, Default)]
pub(crate) struct Selection(pub Option<String>);

pub(super) fn active_bout(session: &GameSession) -> Option<&crate::protocol::Bout> {
    session
        .work
        .iter()
        .find(|w| w.owner == Some(session.actor))
        .and_then(|w| w.bout.as_ref())
}

pub(super) fn update(
    mut selected: ResMut<Selection>,
    db: Res<ContentDatabase>,
    mut session: ResMut<GameSession>,
    client: Res<NetworkClient>,
    page: Res<Page>,
    mut menu: ResMut<crate::pointer::Menu>,
    mut commands: Commands,
    windows: Query<&Window>,
    scale: Res<UiScale>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mut slots: Query<(
        &Slot,
        &RelativeCursorPosition,
        &mut BorderColor,
        &mut BackgroundColor,
    )>,
) {
    if *page != Page::Pack || menu.consumed {
        selected.0 = None;
    }
    if *page != Page::Pack {
        return;
    }
    let items: Vec<_> = db
        .game
        .items
        .iter()
        .filter(|item| session.state.inventory.contains_key(&item.id))
        .collect();
    let hovered = if !menu.consumed && menu.root.is_none() {
        slots
            .iter()
            .find(|(_, cursor, ..)| cursor.cursor_over())
            .and_then(|(slot, ..)| items.get(slot.0).copied())
    } else {
        None
    };
    if let Some(item) = hovered {
        feedback.interactive = true;
        if mouse.just_pressed(MouseButton::Right)
            && let Some(amount) = item.run_energy
            && let Ok(window) = windows.single()
            && let Some(pointer) = window.cursor_position()
        {
            use crate::pointer::Choice;
            let mut choices = vec![];
            if client.run.energy < 100. {
                choices.push((
                    format!("Apply (+{amount}% run energy)"),
                    Choice::RestoreEnergy(item.id.clone()),
                ));
            } else {
                choices.push(("Energy already full".into(), Choice::Cancel));
            }
            choices.push(("Examine".into(), Choice::Examine(item.description.clone())));
            choices.push(("Cancel".into(), Choice::Cancel));
            menu.origin = pointer;
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                &item.name,
                choices,
            );
        } else if mouse.just_pressed(MouseButton::Left) {
            if item.healing.is_some() && active_bout(&session).is_some() {
                selected.0 = None;
                let GameSession {
                    state, work, actor, ..
                } = &mut *session;
                if client.connected {
                    client.eat(item.id.clone());
                } else {
                    crate::actions::eat(work, *actor, state, &db.game, &item.id);
                }
            } else {
                selected.0 = if selected.0.as_ref() == Some(&item.id) {
                    None
                } else {
                    Some(item.id.clone())
                };
            }
        }
    }
    for (slot, _, mut border, mut bg) in &mut slots {
        let item = items.get(slot.0);
        let active = item.is_some_and(|i| selected.0.as_ref() == Some(&i.id));
        let hot = item.is_some_and(|i| hovered.is_some_and(|h| h.id == i.id));
        border.set_if_neq(BorderColor::all(if active {
            GOLD
        } else if hot {
            CREAM
        } else {
            Color::srgb(0.42, 0.30, 0.19)
        }));
        bg.set_if_neq(BackgroundColor(if active {
            Color::srgb(0.47, 0.24, 0.08)
        } else if hot {
            Color::srgb(0.32, 0.17, 0.08)
        } else {
            Color::srgba(0.11, 0.06, 0.04, 0.6)
        }));
    }
}

// A quest delivery is an item use only while that step is active. Checking the
// action list unconditionally could turn a delivery into an unintended greeting.
fn costs<'a>(
    db: &ContentDatabase,
    state: &PlayerGameState,
    actions: &'a [GameAction],
    out: &mut Vec<(&'a str, u32)>,
) {
    for action in actions {
        match action {
            GameAction::ConsumeItem { item_id, amount } => {
                if let Some((_, n)) = out.iter_mut().find(|(id, _)| *id == item_id.as_str()) {
                    *n = n.saturating_add(*amount);
                } else {
                    out.push((item_id.as_str(), *amount));
                }
            }
            GameAction::AdvanceQuest {
                quest_id,
                step_id,
                on_advance,
            } if state.quests.get(quest_id).is_some_and(|s| s == "started")
                && db
                    .game
                    .quests
                    .iter()
                    .find(|q| q.id == *quest_id)
                    .and_then(|q| {
                        q.steps
                            .get(state.quest_steps.get(quest_id).copied().unwrap_or_default())
                    })
                    .is_some_and(|s| s.id == *step_id) =>
            {
                costs(db, state, on_advance, out)
            }
            _ => {}
        }
    }
}

pub(crate) struct Use<'a> {
    pub def: &'a InteractionDefinition,
    pub missing: Option<String>,
    pub quantity: u32,
}
pub(crate) fn uses<'a>(
    db: &'a ContentDatabase,
    state: &PlayerGameState,
    object_id: &str,
    item: &str,
) -> Vec<Use<'a>> {
    let Some(obj) = db.world.objects.iter().find(|o| o.id == object_id) else {
        return vec![];
    };
    let mut found = Vec::new();
    let mut ingredients = Vec::new();
    for def in &db.game.interactions {
        ingredients.clear();
        costs(db, state, &def.actions, &mut ingredients);
        let Some(&(_, quantity)) = ingredients.iter().find(|(id, _)| *id == item) else {
            continue;
        };
        if !db.game.permits(obj, &def.id, &state.quests) {
            continue;
        }
        let level = def.requirement.as_ref().and_then(|(id, min)| {
            let current = level_progress(state.skill_xp.get(id).copied().unwrap_or_default()).0;
            let skill = db.game.skills.iter().find(|s| s.id == *id)?;
            (current < *min).then(|| format!("Requires level {min} {}", skill.name))
        });
        let missing = level.or_else(|| {
            ingredients.iter().find_map(|(id, n)| {
                let have = state.inventory.get(*id).copied().unwrap_or_default();
                let name = &db.game.items.iter().find(|v| v.id == *id)?.name;
                (have < *n).then(|| format!("Need {n} x {name}"))
            })
        });
        found.push(Use {
            def,
            missing,
            quantity,
        });
    }
    found.sort_by_key(|u| (u.missing.is_some(), u.quantity));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    fn content() -> ContentDatabase {
        ContentDatabase {
            game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap(),
            ..default()
        }
    }
    #[test]
    fn uses_respect_alternate_recipes_and_costs() {
        let db = content();
        let mut s = PlayerGameState::default();
        s.inventory.insert("holy_basil".into(), 1);
        let results = uses(&db, &s, "wok_station", "holy_basil");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].def.id, "cook_wok");
        assert!(results[1].missing.as_ref().unwrap().contains("level 2"));
        s.skill_xp.insert("street_wok".into(), 83);
        assert!(
            uses(&db, &s, "wok_station", "holy_basil")[1]
                .missing
                .as_ref()
                .unwrap()
                .contains("River Prawn")
        );
        s.inventory.insert("river_prawn".into(), 1);
        assert!(
            uses(&db, &s, "wok_station", "holy_basil")
                .iter()
                .all(|u| u.missing.is_none())
        );
        assert!(uses(&db, &s, "kiln", "holy_basil").is_empty());
        assert_eq!(
            uses(&db, &s, "quay_npc_1", "river_prawn")[0].def.id,
            "sell_prawn"
        );
    }
    #[test]
    fn currency_purchase_checks_quantity_and_shop() {
        let db = content();
        assert!(
            db.game
                .items
                .iter()
                .find(|i| i.id == "baht")
                .unwrap()
                .confirm_use
        );
        let mut s = PlayerGameState::default();
        s.inventory.insert("baht".into(), 1);
        let offers = uses(&db, &s, "stall_07", "baht");
        assert_eq!(offers[0].quantity, 2);
        assert!(offers[0].missing.is_some());
        s.inventory.insert("baht".into(), 2);
        assert!(uses(&db, &s, "stall_07", "baht")[0].missing.is_none());
        assert!(uses(&db, &s, "stall_08", "baht").is_empty());
    }

    #[test]
    fn deliveries_follow_quest_step_and_conversation_conditions() {
        let db = content();
        let mut s = PlayerGameState::default();
        assert!(uses(&db, &s, "stall_08", "balm").is_empty());
        s.quests.insert("silk_balm".into(), "started".into());
        s.inventory.insert("balm".into(), 1);
        let choices = uses(&db, &s, "stall_08", "balm");
        assert_eq!(choices[0].def.id, "bring_balm");
        assert!(choices[0].missing.is_none());
        s.quests.insert("silk_balm".into(), "completed".into());
        assert!(uses(&db, &s, "stall_08", "balm").is_empty());
        s.quests.insert("basil_for_mae".into(), "started".into());
        assert!(uses(&db, &s, "mae_som", "pad_kra_pao").is_empty());
        s.quest_steps.insert("basil_for_mae".into(), 2);
        assert_eq!(
            uses(&db, &s, "mae_som", "pad_kra_pao")[0].def.id,
            "greet_mae"
        );
    }
}
