use super::*;
use crate::{
    content::{GameAction, InteractionDefinition},
    protocol::PlayerGameState,
};

#[derive(Resource, Default)]
pub(crate) struct Selection(pub Option<String>);

#[derive(Resource, Default)]
pub(crate) struct View {
    page: usize,
    drag: Option<Drag>,
    ingredient: Option<String>,
    partners: std::collections::HashSet<String>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Quick {
    Wear(bool),
    Restore,
}

fn quick_action(
    state: &PlayerGameState,
    item: &crate::content::ItemDefinition,
    selecting: bool,
) -> Option<Quick> {
    if selecting || !state.quick_items.contains(&item.id) || !item.supports_quick_use() {
        return None;
    }
    Some(if item.equipment.is_some() {
        Quick::Wear(!state.worn.contains(&item.id))
    } else {
        Quick::Restore
    })
}

struct Drag {
    quick: Option<Quick>,
    from: usize,
    item: String,
    origin: Vec2,
    moving: bool,
    turn_after: f32,
    original: Vec<Option<String>>,
    insert: bool,
    target: Option<usize>,
    preview: Option<Vec<Option<String>>>,
}

impl Drag {
    fn request(&self, to: usize) -> crate::protocol::SlotMove {
        crate::protocol::SlotMove {
            from: self.from,
            to,
            item_id: self.item.clone(),
            swap: self.original.get(to).cloned().flatten(),
            insert: self.insert,
        }
    }
}

impl View {
    pub(super) fn displayed<'a>(
        &'a self,
        state: &'a PlayerGameState,
        index: usize,
    ) -> Option<&'a str> {
        if let Some(drag) = self.drag.as_ref().filter(|d| d.moving) {
            // The cursor already carries this icon.
            if index == drag.target.unwrap_or(drag.from) {
                return None;
            }
            if let Some(slots) = &drag.preview {
                return slots.get(index)?.as_deref();
            }
        }
        state.pack_id(index)
    }

    pub(super) fn inserting(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.insert)
    }

    pub(super) fn has_pair(&self, state: &PlayerGameState) -> bool {
        self.partners
            .iter()
            .any(|id| state.inventory.get(id).is_some_and(|n| *n > 0))
    }

    pub(crate) fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub(super) fn index(&self, slot: usize) -> usize {
        self.page * crate::inventory::PAGE_SIZE + slot
    }
    pub(super) fn dragging(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.moving)
    }
}

#[derive(Component)]
pub(super) struct Ghost;
#[derive(Component)]
pub(super) struct Pager;
#[derive(Component)]
pub(super) struct PageNumber;
#[derive(Component)]
pub(super) struct Turn(isize);

pub(super) fn controls(commands: &mut Commands, pane: Entity) {
    commands.spawn((
        Ghost,
        Node {
            position_type: PositionType::Absolute,
            width: px(34),
            height: px(34),
            display: Display::None,
            ..default()
        },
        ImageNode::default(),
        GlobalZIndex(180),
        bevy::ui::FocusPolicy::Pass,
        Pickable::IGNORE,
    ));
    commands.entity(pane).with_children(|p| {
        p.spawn((
            Pager,
            Node {
                display: Display::None,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|row| {
            for step in [-1, 1] {
                if step == 1 {
                    row.spawn((PageNumber, label("", 13., GOLD)));
                }
                row.spawn((
                    Turn(step),
                    RelativeCursorPosition::default(),
                    Node {
                        padding: UiRect::axes(px(12), px(2)),
                        ..default()
                    },
                    BackgroundColor(INK),
                    children![label(if step < 0 { "<" } else { ">" }, 14., CREAM)],
                ));
            }
        });
    });
}

pub(super) fn render_drag(
    view: Res<View>,
    db: Res<ContentDatabase>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    assets: Res<AssetServer>,
    ghost: Single<(&mut Node, &mut ImageNode), With<Ghost>>,
) {
    let (mut node, mut image) = ghost.into_inner();
    if let Some(drag) = view.drag.as_ref().filter(|d| d.moving)
        && let Some(point) = window.cursor_position()
        && let Some(item) = db.game.items.iter().find(|i| i.id == drag.item)
    {
        let point = point / scale.0;
        node.left = px(point.x - 17.);
        node.top = px(point.y - 17.);
        if node.display == Display::None {
            image.image = assets.load(item.icon.clone().unwrap_or_else(|| "ui/pack.png".into()));
            node.display = Display::Flex;
        }
    } else if node.display != Display::None {
        node.display = Display::None;
    }
}

pub(super) fn active_bout(session: &GameSession) -> Option<&crate::protocol::Bout> {
    session
        .work
        .iter()
        .find(|w| w.owner == Some(session.actor))
        .and_then(|w| w.bout.as_ref())
}

// Reuse the same queue as a world click. Selecting a menu entry never
// changes inventory locally or bypasses station range and ingredient checks.
fn recipe_choices(
    db: &ContentDatabase,
    session: &GameSession,
    here: Vec2,
    a: &str,
    b: &str,
) -> Vec<(String, crate::pointer::Choice)> {
    use crate::{navigation::Stop, pointer::Choice, world::WorldInteractable};
    let mut options = Vec::new();
    for action in db.game.recipes_for(a, b) {
        let def = &db.game.interactions[action];
        let distance = |o: &crate::content::WorldObjectDefinition| {
            Vec3::from_array(o.position).xz().distance_squared(here)
        };
        let Some((primary, _)) = db
            .world
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                o.patrol.is_none() && db.game.permits(o, &def.id, &session.state.quests)
            })
            .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
        else {
            continue;
        };
        let stop = Stop {
            primary,
            chosen: primary,
            action,
        }
        .resolve(&db.world, &db.game, &session.work, session.actor);
        let obj = &db.world.objects[stop.chosen];
        let Some(recipe) = uses(db, &session.state, &obj.id, a)
            .into_iter()
            .find(|u| u.def.id == def.id)
        else {
            continue;
        };
        if let Some(reason) = recipe.missing {
            options.push((reason.clone(), Choice::Examine(reason)));
        } else {
            let pos = Vec3::from_array(obj.position);
            let target = WorldInteractable {
                stock_resource: None,
                batch: default(),
                object_id: obj.id.clone(),
                interaction_id: def.id.clone(),
                name: obj.name.clone(),
                radius: obj.collision_radius,
                pick_size: Vec3::ONE,
                extra_pick_boxes: vec![],
            };
            options.push((
                format!("Walk & {}", def.prompt),
                Choice::Use(pos, target.clone()),
            ));
            crate::pointer::batch_choices(&mut options, pos, target, def, session);
        }
        options.push((format!("Map  /  {}", obj.name), Choice::MapRecipe(stop)));
    }
    options
}

pub(super) fn update(
    search: Res<wayfinding::search::Search>,
    player: Query<&Transform, With<Player>>,
    mut selected: ResMut<Selection>,
    mut view: ResMut<View>,
    db: Res<ContentDatabase>,
    mut session: ResMut<GameSession>,
    mut client: ResMut<NetworkClient>,
    (page, wheel): (Res<Page>, Res<wheel::Wheel>),
    mut menu: ResMut<crate::pointer::Menu>,
    mut commands: Commands,
    window: Single<&Window>,
    scale: Res<UiScale>,
    (mouse, keys, time, mut events, mut last_cursor, bounds): (
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
        Res<Time>,
        MessageReader<bevy::window::WindowEvent>,
        Local<Option<Vec2>>,
        Query<(&Slot, &ComputedNode, &bevy::ui::UiGlobalTransform)>,
    ),
    mut feedback: ResMut<crate::cursor::Feedback>,
    (mut pager, mut number, mut arrows): (
        Single<&mut Node, With<Pager>>,
        Single<&mut Text, With<PageNumber>>,
        Query<(&Turn, &RelativeCursorPosition, &mut BackgroundColor), Without<Slot>>,
    ),
    mut slots: Query<(
        &Slot,
        &RelativeCursorPosition,
        &mut BorderColor,
        &mut BackgroundColor,
    )>,
) {
    let pages = session.state.pack_pages();
    view.page = view.page.min(pages - 1);
    let pointer = window.cursor_position();
    // A quick drag can cross several slots between rendered frames. Preserve
    // the pointer position at button-down instead of picking the last slot.
    use bevy::window::WindowEvent;
    let mut press = None;
    for event in events.read() {
        match event {
            WindowEvent::CursorMoved(e) => *last_cursor = Some(e.position),
            WindowEvent::CursorLeft(_) => *last_cursor = None,
            WindowEvent::MouseButtonInput(e)
                if e.button == MouseButton::Left && e.state.is_pressed() =>
            {
                press = *last_cursor
            }
            _ => {}
        }
    }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let right = mouse.just_pressed(MouseButton::Right);
    let active = *page == Page::Pack && !menu.consumed && menu.root.is_none();
    if !active
        || keys.just_pressed(KeyCode::Escape)
        || right
        || pointer.is_none()
        || !window.focused
        || view
            .drag
            .as_ref()
            .is_some_and(|d| session.state.pack_slots != d.original)
    {
        view.drag = None;
    }
    if *page != Page::Pack || menu.consumed {
        selected.0 = None;
    }
    if *page != Page::Pack {
        return;
    }
    let display = if pages > 1 {
        Display::Flex
    } else {
        Display::None
    };
    if pager.display != display {
        pager.display = display;
    }
    if pages > 1 {
        if active && view.drag.is_none() && wheel.pack != 0 {
            view.page = view.page.saturating_add_signed(wheel.pack).min(pages - 1);
        }
        for (turn, cursor, mut color) in &mut arrows {
            let over = active && cursor.cursor_over();
            color.set_if_neq(BackgroundColor(if over {
                Color::srgb(0.47, 0.24, 0.08)
            } else {
                INK
            }));
            if over {
                feedback.interactive = true;
                let mut change = mouse.just_pressed(MouseButton::Left);
                if let Some(d) = &mut view.drag
                    && d.moving
                    && mouse.pressed(MouseButton::Left)
                {
                    d.turn_after -= time.delta_secs();
                    if d.turn_after <= 0. {
                        change = true;
                        d.turn_after = 0.65;
                    }
                }
                if change {
                    view.page = view.page.saturating_add_signed(turn.0).min(pages - 1);
                }
            }
        }
        let title = format!("Pack  {} / {pages}", view.page + 1);
        if number.0 != title {
            number.0 = title;
        }
    }
    let over = slots
        .iter()
        .find(|(_, cursor, ..)| active && cursor.cursor_over())
        .map(|(slot, ..)| view.index(slot.0));
    let hovered = over
        .and_then(|slot| session.state.pack_id(slot))
        .and_then(|id| db.game.items.iter().find(|item| item.id == id));
    if let (Some(item), Some(point)) = (hovered, pointer) {
        feedback.interactive = true;
        if let Some(first) = selected.0.as_ref()
            && view.ingredient.as_ref() == Some(first)
            && view.partners.contains(&item.id)
        {
            feedback.hint = Some(format!("Combine with {}\nChoose a recipe", item.name));
        } else if !view.dragging() && selected.0.is_none() && !right {
            let verb = match quick_action(&session.state, item, shift) {
                Some(Quick::Wear(true)) => "Wear",
                Some(Quick::Wear(false)) => "Remove",
                Some(Quick::Restore) if client.run.energy >= 100. => "",
                Some(Quick::Restore) => item.energy_action.label(),
                None if session.state.quick_items.contains(&item.id) => "Select",
                None => "",
            };
            let prefix = if verb.is_empty() {
                String::new()
            } else {
                format!("{verb} ")
            };
            feedback.hint = Some(format!(
                "{prefix}{}  x{}\n{}",
                item.name, session.state.inventory[&item.id], item.description
            ));
        }
        if right {
            use crate::pointer::Choice;
            let mut choices = vec![];
            if let Some(gear) = &item.equipment {
                let worn = session.state.worn.contains(&item.id);
                let action = if worn { "Remove" } else { "Wear" };
                let bonus = if gear.guard > 0 {
                    format!("  (+{} Guard)", gear.guard)
                } else {
                    String::new()
                };
                choices.push((
                    format!("{action}  /  {:?}{bonus}", gear.slot),
                    Choice::SetWorn(item.id.clone(), !worn),
                ));
            }
            if let Some(amount) = item.run_energy {
                if client.run.energy < 100. {
                    choices.push((
                        format!("{} (+{amount}% run energy)", item.energy_action.label()),
                        Choice::RestoreEnergy(item.id.clone()),
                    ));
                } else {
                    choices.push(("Energy already full".into(), Choice::Cancel));
                }
            }
            if item.supports_quick_use() {
                let enabled = session.state.quick_items.contains(&item.id);
                let verb = if enabled {
                    "Select"
                } else if item.equipment.is_some() {
                    "Wear / Remove"
                } else {
                    item.energy_action.label()
                };
                choices.push((
                    format!("Set left-click to {verb}"),
                    Choice::SetQuickItem(item.id.clone(), !enabled),
                ));
            }
            for (buy, label) in [(false, "Sell"), (true, "Buy")] {
                if let Some(best) = search.best(&item.id, buy) {
                    choices.push((
                        format!("{label} prices  /  Best {best} baht"),
                        Choice::Prices(item.id.clone(), buy),
                    ));
                }
            }
            let count = session.state.inventory[&item.id];
            let free = count.saturating_sub(u32::from(session.state.worn.contains(&item.id)));
            if let Some(slot) = over
                && client.connected
                && free > 0
                && !item.loan
                && (item.market_price.is_some() || item.id == "baht")
            {
                use crate::protocol::{DROP_SECONDS, GroundAction, PRIVATE_SECONDS};
                let drop_item = |quantity| {
                    Choice::Drop(GroundAction::Drop {
                        slot,
                        item: item.id.clone(),
                        expected: count,
                        quantity,
                    })
                };
                let mut list = vec![
                    (
                        format!("Public in {PRIVATE_SECONDS}s (demo private)"),
                        Choice::Cancel,
                    ),
                    (
                        format!("Lost in {DROP_SECONDS}s or on restart"),
                        Choice::Cancel,
                    ),
                    ("Drop one".into(), drop_item(1)),
                ];
                if free > 1 {
                    list.push((format!("Drop {free}"), drop_item(free)));
                }
                choices.push((
                    "Drop...".into(),
                    Choice::StationList(format!("Drop {}?", item.name), list),
                ));
            }
            choices.push(("Collection log".into(), Choice::Collection(item.id.clone())));
            choices.push(("Examine".into(), Choice::Examine(item.description.clone())));
            choices.push(("Cancel".into(), Choice::Cancel));
            menu.origin = point;
            menu.open(
                &mut commands,
                window.size() / scale.0,
                point / scale.0,
                &item.name,
                choices,
            );
        }
    }
    if active
        && window.focused
        && !right
        && mouse.just_pressed(MouseButton::Left)
        && let Some(point) = press.or(pointer)
        && let Some((slot, ..)) = bounds.iter().find(|(_, node, transform)| {
            node.contains_point(**transform, point * window.scale_factor())
        })
    {
        let from = view.index(slot.0);
        if let Some(id) = session.state.pack_id(from) {
            // Capture the intended action on press. Releasing Shift or receiving
            // an equipment update mid-click must never turn selection into use.
            let quick =
                db.game.items.iter().find(|i| i.id == id).and_then(|item| {
                    quick_action(&session.state, item, shift || selected.0.is_some())
                });
            view.drag = Some(Drag {
                quick,
                from,
                item: id.to_owned(),
                origin: point,
                moving: false,
                turn_after: 0.42,
                original: session.state.pack_slots.clone(),
                insert: false,
                target: None,
                preview: None,
            });
        }
    }
    if let (Some(drag), Some(point)) = (&mut view.drag, pointer) {
        if point.distance(drag.origin) > 5. * scale.0 || over.is_some_and(|slot| slot != drag.from)
        {
            drag.moving = true;
            selected.0 = None;
            feedback.interactive = true;
        }
        if over.is_some() {
            drag.turn_after = 0.42;
        }
        if drag.moving {
            let insert = session.state.tab_hud.insert_stacks ^ shift;
            let target = over.filter(|&to| to != drag.from);
            if target != drag.target || insert != drag.insert {
                drag.insert = insert;
                drag.target = target;
                drag.preview = target.and_then(|to| drag.request(to).preview(&session.state));
            }
            feedback.hint = Some(match target {
                Some(to) if session.state.pack_id(to).is_none() => {
                    format!("Move to slot {}", to + 1)
                }
                Some(to) if insert => format!("Insert at slot {}", to + 1),
                Some(to) => format!("Swap with slot {}", to + 1),
                None => "Release to cancel".into(),
            });
        }
    }
    if mouse.just_released(MouseButton::Left) {
        if let (Some(drag), Some(to)) = (view.drag.take(), over) {
            if drag.moving && to != drag.from {
                let request = drag.request(to);
                if client.connected {
                    client.move_item(request);
                } else {
                    session.state.move_item(&request);
                }
            } else if !drag.moving
                && let Some(item) = hovered
            {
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
                } else if let Some(quick) = drag.quick
                    && quick_action(&session.state, item, shift || selected.0.is_some())
                        == Some(quick)
                {
                    match quick {
                        Quick::Wear(wear) => {
                            client.set_worn(&mut session.state, &db, item.id.clone(), wear)
                        }
                        Quick::Restore => {
                            client.restore_energy(&mut session.state, &db, item.id.clone())
                        }
                    }
                } else if let Some(first) = selected.0.as_deref()
                    && first != item.id
                    && let Ok(here) = player.single()
                    && let mut choices =
                        recipe_choices(&db, &session, here.translation.xz(), first, &item.id)
                    && !choices.is_empty()
                {
                    choices.push(("Cancel".into(), crate::pointer::Choice::Cancel));
                    menu.origin = drag.origin;
                    menu.open(
                        &mut commands,
                        window.size() / scale.0,
                        drag.origin / scale.0,
                        "Choose a recipe",
                        choices,
                    );
                    selected.0 = None;
                } else {
                    selected.0 = if selected.0.as_ref() == Some(&item.id) {
                        None
                    } else {
                        Some(item.id.clone())
                    };
                }
            }
        }
    } else if !mouse.pressed(MouseButton::Left) {
        view.drag = None;
    }
    if view.ingredient != selected.0 || db.is_changed() {
        view.ingredient.clone_from(&selected.0);
        view.partners.clear();
        if let Some(first) = &selected.0 {
            view.partners.extend(
                db.game
                    .items
                    .iter()
                    .filter(|item| db.game.recipes_for(first, &item.id).next().is_some())
                    .map(|item| item.id.clone()),
            );
        }
    }
    for (slot, _, mut border, mut bg) in &mut slots {
        let index = view.index(slot.0);
        let id = view.displayed(&session.state, index);
        let worn = id.is_some_and(|key| session.state.worn.iter().any(|i| i == key));
        let chosen = id.is_some() && id == selected.0.as_deref();
        let partner = id.is_some_and(|id| view.partners.contains(id));
        let hot = over == Some(index) && (id.is_some() || view.dragging());
        border.set_if_neq(BorderColor::all(if chosen {
            GOLD
        } else if hot && view.inserting() {
            Color::srgb(0.43, 0.94, 0.79)
        } else if hot {
            CREAM
        } else if partner {
            Color::srgb(0.63, 0.87, 0.42)
        } else if worn {
            Color::srgb(0.27, 0.86, 0.84)
        } else {
            Color::NONE
        }));
        bg.set_if_neq(BackgroundColor(if chosen {
            Color::srgb(0.47, 0.24, 0.08)
        } else if hot {
            Color::srgb(0.32, 0.17, 0.08)
        } else if partner {
            Color::srgb(0.17, 0.27, 0.12)
        } else if worn {
            Color::srgb(0.06, 0.24, 0.22)
        } else {
            Color::NONE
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
                ..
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
    fn quick_clicks_follow_worn_state_and_yield_to_recipe_selection() {
        let db = content();
        let mut state = PlayerGameState::default();
        let mut client = NetworkClient::default();
        for id in ["basket", "sweet_rice", "balm", "river_tea"] {
            let item = db.game.items.iter().find(|i| i.id == id).unwrap();
            state.inventory.insert(id.into(), 1);
            assert_eq!(quick_action(&state, item, false), None);
            client.set_quick_item(&mut state, &db, id.into(), true);
            assert_eq!(quick_action(&state, item, true), None);
            if id == "basket" {
                assert_eq!(quick_action(&state, item, false), Some(Quick::Wear(true)));
                client.set_worn(&mut state, &db, id.into(), true);
                assert_eq!(quick_action(&state, item, false), Some(Quick::Wear(false)));
            } else {
                assert_eq!(quick_action(&state, item, false), Some(Quick::Restore));
                client.run.energy = 100.;
                client.restore_energy(&mut state, &db, id.into());
                assert_eq!(state.inventory[id], 1);
                client.run.energy = 10.;
                client.restore_energy(&mut state, &db, id.into());
                assert_eq!(client.run.energy, 10. + item.run_energy.unwrap() as f32);
                assert!(!state.inventory.contains_key(id));
            }
        }
    }

    #[test]
    fn combining_rice_with_bamboo_offers_exact_rounds_at_the_local_hearth() {
        use crate::pointer::Choice;
        let db = content();
        let mut session = GameSession::default();
        session.state.inventory.insert("sticky_rice".into(), 4);
        session.state.inventory.insert("bamboo".into(), 6);
        for (a, b) in [("sticky_rice", "bamboo"), ("bamboo", "sticky_rice")] {
            let options = recipe_choices(&db, &session, Vec2::new(-125.7, -315.), a, b);
            let rows = options
                .iter()
                .find_map(|(_, c)| match c {
                    Choice::StationList(_, links) => Some(links),
                    _ => None,
                })
                .unwrap();
            assert_eq!(rows.len(), 3);
            let Choice::Use(_, target) = &rows[1].1 else {
                panic!()
            };
            assert_eq!(target.object_id, "bend_fire");
            assert_eq!(target.batch, crate::actions::Batch::Exact(3));
            let hint = crate::pointer::batch_hint(&db, target).unwrap();
            for expected in [
                "-3 Sticky Rice",
                "-3 Bamboo Bundle",
                "+3 Khao Lam",
                "+72 Cooking XP",
            ] {
                assert!(hint.contains(expected), "{hint}");
            }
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
