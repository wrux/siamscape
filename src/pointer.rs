mod stations;
use bevy::{prelude::*, ui::RelativeCursorPosition};

use crate::ui::quest_marks::{BookMark, OpenJournal};
use crate::ui::wayfinding::{self, Atlas, MapControl};
use crate::{
    chat::{Channel, Link, Part as ChatPart},
    content::ContentDatabase,
    cursor::{Feedback, Intent},
    game::{FollowCamera, GameSession, MoveTarget, PendingInteraction},
    protocol::{GroupAction, PrivateMode, SwapAction, SwapView},
    ui::{WardMap, label, pack},
    world::WorldInteractable,
};

#[derive(Resource, Default)]
pub struct Menu {
    pub(crate) root: Option<Entity>,
    pub(crate) origin: Vec2,
    pub consumed: bool,
    pages: Vec<TargetPage>,
    page: usize,
    anchor: Vec2,
    width: f32,
}

struct TargetPage {
    title: String,
    choices: Vec<(String, Choice)>,
}

#[derive(Component, Clone)]
pub enum Choice {
    Drop(crate::protocol::GroundAction),
    Take(u64),
    TargetPage(usize),
    Use(Vec3, WorldInteractable),
    StationList(String, Vec<(String, Choice)>),
    AnyFree(crate::navigation::Stop, WorldInteractable),
    Station(Vec3, WorldInteractable, Option<usize>),
    EditLeftClick(usize),
    SetQuickItem(String, bool),
    SetLeftClick(String, Option<crate::protocol::LeftClick>),
    MapRecipe(crate::navigation::Stop),
    MapSupply(usize, usize),
    StationGuide(usize, usize),
    SkillGuide(usize, crate::ui::guide::GuideTab),
    SkillGoal(usize, Option<u8>),
    QuestEntry(usize),
    TrackQuest(usize),
    SetWorn(String, bool),
    RestoreEnergy(String),
    Cast(String, bool),
    Examine(String),
    Collection(String),
    Walk(Vec3),
    WalkToPlayer(u64, Vec3),
    Rally(Vec2),
    Follow(Option<u64>),
    Compare(u64),
    Swap(crate::protocol::SwapAction),
    Message(u64, String),
    PrivateChat(PrivateMode),
    SearchLog(Channel),
    ClearLog(Channel),
    OverheadOnly(bool),
    CompactGame(bool),
    Group(GroupAction),
    ManageGroup(u64),
    ConfirmGroup(String, GroupAction),
    ShowPlace(u64, crate::chat::Destination),
    Prices(String, bool),
    Friends { manage: bool },
    Friend(u8),
    AddFriend(u64),
    RemoveFriend(u8),
    Ignore(u64),
    Unignore(u8),
    Greet(u64),
    Gesture(crate::protocol::Emote),
    Music(crate::music::Control),
    Graphics(crate::lighting::Graphics),
    Tabs(crate::protocol::TabHud),
    Xp(crate::protocol::XpHud),
    ResetSessionXp,
    Face(f32),
    Cancel,
}

const MIN_WIDTH: f32 = 292.;
const ROW: f32 = 27.;
const GOLD: Color = Color::srgb(1., 0.81, 0.43);
const HOVER: Color = Color::srgb(0.47, 0.19, 0.09);

impl Menu {
    pub(crate) fn player(&self) -> Option<u64> {
        match self.pages.get(self.page)?.choices.first()?.1 {
            Choice::WalkToPlayer(id, _) => Some(id),
            _ => None,
        }
    }

    pub(crate) fn pile(&self) -> Option<u64> {
        match self.pages.get(self.page)?.choices.first()?.1 {
            Choice::Take(id) => Some(id),
            _ => None,
        }
    }

    pub(crate) fn site(&self) -> Option<&str> {
        let (_, choice) = self.pages.get(self.page)?.choices.first()?;
        match choice {
            Choice::Use(_, action) | Choice::Station(_, action, _) => Some(&action.object_id),
            _ => None,
        }
    }

    pub(crate) fn chat_controls_open(&self) -> bool {
        self.pages.iter().any(|page| {
            page.choices.iter().any(|(_, choice)| {
                matches!(
                    choice,
                    Choice::ClearLog(_) | Choice::Swap(SwapAction::Decline { .. })
                )
            })
        })
    }

    pub(crate) fn close(&mut self, commands: &mut Commands) {
        self.pages.clear();
        if let Some(root) = self.root.take() {
            commands.entity(root).despawn();
        }
    }

    pub(crate) fn open(
        &mut self,
        commands: &mut Commands,
        bounds: Vec2,
        cursor: Vec2,
        title: &str,
        choices: Vec<(String, Choice)>,
    ) {
        self.open_targets(
            commands,
            bounds,
            cursor,
            vec![TargetPage {
                title: title.into(),
                choices,
            }],
        );
    }

    // Reserve room for the live status before it arrives, including the
    // longest tool label. The default UI font is monospace at 14 and 13 px.
    fn width(pages: &[TargetPage], viewport: f32) -> f32 {
        let mut width = MIN_WIDTH;
        for page in pages {
            width = width.max(28. + page.title.chars().count() as f32 * 8.5);
            for (text, choice) in &page.choices {
                let badge = match choice {
                    Choice::Use(..) | Choice::Station(..) => 172.,
                    Choice::Take(_) | Choice::Friend(_) => 76.,
                    _ => 0.,
                };
                width = width.max(28. + text.chars().count() as f32 * 8.5 + badge);
            }
        }
        width.min(viewport)
    }

    fn height(pages: &[TargetPage]) -> f32 {
        // Reserve room for the longest list so the arrows never jump between clicks.
        let longest = pages
            .iter()
            .map(|p| p.choices.len())
            .max()
            .unwrap_or_default();
        ROW * (longest + 1 + usize::from(pages.len() > 1)) as f32 + 10.
    }

    fn open_targets(
        &mut self,
        commands: &mut Commands,
        bounds: Vec2,
        cursor: Vec2,
        pages: Vec<TargetPage>,
    ) {
        let height = Self::height(&pages);
        self.width = Self::width(&pages, bounds.x);
        let left = (cursor.x - self.width * 0.5).clamp(0., (bounds.x - self.width).max(0.));
        let top = (cursor.y - 10.).clamp(0., (bounds.y - height).max(0.));
        self.anchor = Vec2::new(left, top);
        self.pages = pages;
        self.show_page(commands, 0);
    }

    fn turn(&self, step: isize) -> Option<usize> {
        let count = self.pages.len();
        (step != 0 && count > 1)
            .then(|| (self.page as isize + step.signum()).rem_euclid(count as isize) as usize)
    }

    fn show_page(&mut self, commands: &mut Commands, index: usize) {
        let Some(page) = self.pages.get(index) else {
            return;
        };
        if let Some(root) = self.root.take() {
            commands.entity(root).despawn();
        }
        self.page = index;
        let count = self.pages.len();
        let height = ROW * (page.choices.len() + 1 + usize::from(count > 1)) as f32 + 10.;
        let root = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(self.anchor.x),
                    top: px(self.anchor.y),
                    width: px(self.width),
                    height: px(height),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(2)),
                    padding: UiRect::all(px(3)),
                    ..default()
                },
                GlobalZIndex(100),
                BackgroundColor(Color::srgb(0.16, 0.106, 0.075)),
                BorderColor::all(Color::srgb(0.71, 0.49, 0.25)),
            ))
            .id();
        let row = Node {
            height: px(ROW),
            align_items: AlignItems::Center,
            padding: UiRect::horizontal(px(8)),
            ..default()
        };
        commands.entity(root).with_children(|parent| {
            parent.spawn((
                row.clone(),
                BackgroundColor(Color::srgb(0.09, 0.05, 0.04)),
                children![label(&page.title, 14., GOLD)],
            ));
            if count > 1 {
                parent
                    .spawn((
                        Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..row.clone()
                        },
                        BackgroundColor(Color::srgb(0.24, 0.15, 0.09)),
                    ))
                    .with_children(|strip| {
                        let button = |title: &'static str, dest| {
                            (
                                Choice::TargetPage(dest),
                                RelativeCursorPosition::default(),
                                Node {
                                    width: px(72),
                                    justify_content: JustifyContent::Center,
                                    ..row.clone()
                                },
                                BackgroundColor(Color::NONE),
                                children![label(title, 14., GOLD)],
                            )
                        };
                        strip.spawn(button("< Prev", (index + count - 1) % count));
                        strip.spawn(label(
                            &format!("Target {} / {count}", index + 1),
                            13.,
                            Color::WHITE,
                        ));
                        strip.spawn(button("Next >", (index + 1) % count));
                    });
            }
            for (text, choice) in &page.choices {
                let action = matches!(
                    &choice,
                    Choice::Use(..) | Choice::Station(..) | Choice::Friend(_) | Choice::Take(_)
                );
                parent
                    .spawn((
                        choice.clone(),
                        row.clone(),
                        RelativeCursorPosition::default(),
                        BackgroundColor(Color::NONE),
                    ))
                    .with_children(|row| {
                        let size = if matches!(choice, Choice::Station(..) | Choice::Take(_)) {
                            13.
                        } else {
                            14.
                        };
                        row.spawn(label(text, size, Color::srgb(1., 0.95, 0.81)));
                        if action {
                            row.spawn((
                                ActionBadge::default(),
                                label("", 13., GOLD),
                                Node {
                                    margin: UiRect::left(Val::Auto),
                                    flex_shrink: 0.,
                                    ..default()
                                },
                            ));
                        }
                    });
            }
        });
        self.root = Some(root);
    }
}

// Keep the clicked row stationary while its shared resource changes hands.
// Only update the text layout on a whole-second or availability change.
#[derive(Component, Default)]
pub(crate) struct ActionBadge(Option<ActionStatus>);

use crate::guidance::ActionStatus;

pub(crate) fn refresh_actions(
    network: Res<crate::network::NetworkClient>,
    chat: Res<crate::chat::Chat>,
    session: Res<GameSession>,
    content: Res<ContentDatabase>,
    rows: Query<&Choice>,
    mut labels: Query<(&ChildOf, &mut ActionBadge, &mut Text, &mut TextColor)>,
) {
    for (parent, mut badge, mut text, mut color) in &mut labels {
        let Ok(choice) = rows.get(parent.parent()) else {
            continue;
        };
        if let Choice::Take(id) = choice {
            let (status, tint) = match network.pile(*id) {
                Some(item) if item.public => ("Public", Color::srgb(0.43, 0.94, 0.73)),
                Some(_) => ("Private", GOLD),
                None => ("Gone", Color::srgb(1., 0.56, 0.45)),
            };
            if text.0 != status {
                text.0 = status.into();
                color.0 = tint;
            }
            continue;
        }
        if let Choice::Friend(slot) = choice {
            let (status, tint) = if chat.online_friends.contains_key(slot) {
                ("Online", Color::srgb(0.60, 0.91, 0.69))
            } else {
                ("Offline", Color::srgb(0.81, 0.68, 0.56))
            };
            if text.0 != status {
                text.0 = status.into();
                color.0 = tint;
            }
            continue;
        }
        let (target, gate) = match choice {
            Choice::Use(_, target) => (target, None),
            Choice::Station(_, target, parent) => (
                target,
                parent.and_then(|i| content.game.interactions[i].requires_active.as_ref()),
            ),
            _ => continue,
        };
        let Some(def) = content
            .game
            .interactions
            .iter()
            .find(|d| d.id == target.interaction_id)
        else {
            continue;
        };
        let status = content.game.station_status(
            &session.state,
            &session.work,
            session.actor,
            &target.object_id,
            def,
            gate,
        );
        if badge.0 == Some(status) {
            continue;
        }
        badge.0 = Some(status);
        let (value, tint) = match status {
            ActionStatus::Free if matches!(choice, Choice::Station(..)) => {
                ("Free".into(), Color::srgb(0.60, 0.91, 0.69))
            }
            ActionStatus::Missing(i)
                if def.tool.is_some() || matches!(choice, Choice::Station(..)) =>
            {
                (
                    format!("Need {}", content.game.items[i].name),
                    Color::srgb(1., 0.56, 0.45),
                )
            }
            ActionStatus::Active => ("Active".into(), GOLD),
            ActionStatus::Busy => ("In use".to_string(), GOLD),
            ActionStatus::Recovery => ("Unavailable".into(), GOLD),
            ActionStatus::Partial(count) => {
                let Some(gate) = &def.requires_active else {
                    continue;
                };
                (
                    format!("{count}/{} {}", gate.objects.len(), gate.label),
                    Color::srgb(1., 0.56, 0.45),
                )
            }
            ActionStatus::Open => ("Open".into(), Color::srgb(0.60, 0.91, 0.69)),
            ActionStatus::Requirement(met) => {
                let Some((id, level)) = &def.requirement else {
                    continue;
                };
                let skill = content
                    .game
                    .skills
                    .iter()
                    .find(|s| s.id == *id)
                    .map(|s| s.short.as_ref().unwrap_or(&s.name))
                    .unwrap_or(id);
                let tint = if met {
                    Color::srgb(0.60, 0.91, 0.69)
                } else {
                    Color::srgb(1., 0.56, 0.45)
                };
                let prefix = if met { "" } else { "Need " };
                (format!("{prefix}{skill} {level}"), tint)
            }
            ActionStatus::Free | ActionStatus::Missing(_) => (String::new(), GOLD),
        };
        text.0 = value;
        color.0 = tint;
    }
}

pub(crate) fn hit_distance(ray: &Ray3d, transform: &GlobalTransform, size: Vec3) -> Option<f32> {
    // Intersect a local box anchored at the feet, including rays parallel to a face.
    let inverse = transform.affine().inverse();
    let origin = inverse.transform_point3(ray.origin) - Vec3::Y * size.y * 0.5;
    let dir = inverse.transform_vector3(*ray.direction);
    let mut near = 0_f32;
    let mut far = f32::INFINITY;
    for i in 0..3 {
        let half = size[i] * 0.5;
        if dir[i].abs() < 1e-6 {
            if origin[i].abs() > half {
                return None;
            }
            continue;
        }
        let a = (-half - origin[i]) / dir[i];
        let b = (half - origin[i]) / dir[i];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

pub(crate) fn box_hit(
    ray: &Ray3d,
    transform: &GlobalTransform,
    [x, y, z, w, h, d]: [f32; 6],
) -> Option<f32> {
    let part = transform.mul_transform(Transform::from_xyz(x, y, z));
    hit_distance(ray, &part, Vec3::new(w, h, d))
}

// Each station occupies only one entry in the menu even if the ray passes
// through several pieces. Keep the frontmost depth for overlapping targets.
fn station_hit(
    ray: &Ray3d,
    transform: &GlobalTransform,
    size: Vec3,
    extra: &[[f32; 6]],
) -> Option<f32> {
    let primary = hit_distance(ray, transform, size);
    if extra.is_empty() {
        return primary;
    }
    primary
        .into_iter()
        .chain(extra.iter().filter_map(|&b| box_hit(ray, transform, b)))
        .min_by(f32::total_cmp)
}

/// Both station menus and inventory recipes use the same quantity choices.
pub(crate) fn batch_choices(
    choices: &mut Vec<(String, Choice)>,
    pos: Vec3,
    mut target: WorldInteractable,
    def: &crate::content::InteractionDefinition,
    session: &GameSession,
) {
    let count = def.repeat_count(&session.state.inventory);
    if count < 2 {
        return;
    }
    target.batch = crate::actions::Batch::Maximum;
    choices.push((
        format!("{} x{count}", def.prompt),
        Choice::Use(pos, target.clone()),
    ));
    if count > 2 {
        let links = (2..=count)
            .map(|n| {
                let mut action = target.clone();
                action.batch = crate::actions::Batch::Exact(n);
                (format!("{} x{n}", def.prompt), Choice::Use(pos, action))
            })
            .collect();
        choices.push((
            format!("{}  /  Amount...", def.prompt),
            Choice::StationList("How many rounds?".into(), links),
        ));
    }
}

pub(crate) fn batch_hint(db: &ContentDatabase, target: &WorldInteractable) -> Option<String> {
    use crate::content::GameAction;
    let crate::actions::Batch::Exact(n) = target.batch else {
        return None;
    };
    let def = db
        .game
        .interactions
        .iter()
        .find(|d| d.id == target.interaction_id)?;
    let mut lines = vec![format!("{} x{n}  /  {}", def.prompt, target.name)];
    for action in &def.actions {
        match action {
            GameAction::ConsumeItem { item_id, amount }
            | GameAction::GiveItem { item_id, amount } => {
                let item = db.game.items.iter().find(|i| i.id == *item_id)?;
                let sign = if matches!(action, GameAction::ConsumeItem { .. }) {
                    "-"
                } else {
                    "+"
                };
                lines.push(format!(
                    "{sign}{} {}",
                    u64::from(*amount) * u64::from(n),
                    item.name
                ));
            }
            GameAction::GrantExperience { skill_id, amount } => {
                let skill = db.game.skills.iter().find(|s| s.id == *skill_id)?;
                lines.push(format!(
                    "+{} {} XP",
                    amount.saturating_mul(n.into()),
                    skill.name
                ));
            }
            _ => {}
        }
    }
    Some(lines.join("\n"))
}

fn left_click_options(
    content: &ContentDatabase,
    session: &GameSession,
    index: usize,
) -> Vec<(String, Choice)> {
    let object = &content.world.objects[index];
    let mut options = Vec::new();
    if let Some(primary) = object.interaction.as_deref() {
        for def in content.game.menu_actions(object, primary) {
            for repeat in [false, true] {
                if repeat && !def.repeatable() {
                    continue;
                }
                let reset = !repeat && def.id == primary;
                let suffix = if reset {
                    " (default)"
                } else if repeat {
                    " (batch)"
                } else {
                    ""
                };
                let pref = (!reset).then(|| crate::protocol::LeftClick {
                    action: def.id.clone(),
                    repeat,
                });
                let mark = if session.state.left_clicks.get(&object.id) == pref.as_ref() {
                    "> "
                } else {
                    ""
                };
                options.push((
                    format!("{mark}{}{suffix}", def.prompt),
                    Choice::SetLeftClick(object.id.clone(), pref),
                ));
            }
        }
    }
    options.push(("Cancel".into(), Choice::Cancel));
    options
}

fn left_click(
    db: &ContentDatabase,
    session: &GameSession,
    target: &WorldInteractable,
) -> Option<(WorldInteractable, String)> {
    if !session.state.left_clicks.contains_key(&target.object_id) {
        return None;
    }
    let object = db.world.objects.iter().find(|o| o.id == target.object_id)?;
    let (def, count) = session
        .state
        .preferred_action(&db.game, object, &target.interaction_id)?;
    let repeat = count > 1;
    let prompt = if repeat {
        format!("{} x{count}", def.prompt)
    } else {
        def.prompt.clone()
    };
    Some((
        WorldInteractable {
            interaction_id: def.id.clone(),
            batch: repeat.into(),
            ..target.clone()
        },
        prompt,
    ))
}

fn trade_choices(options: &mut Vec<(String, Choice)>, v: &SwapView) {
    options.push((
        format!("Accept trade - {}", v.name),
        Choice::Swap(SwapAction::Accept {
            revision: v.revision,
        }),
    ));
    options.push((
        "Decline trade".into(),
        Choice::Swap(SwapAction::Decline { token: v.token }),
    ));
}

// Use the same session-bound choices for a character and its overhead labels.
// A name can be shared by multiple players and is never an address.
fn player_actions(
    choices: &mut Vec<(String, Choice)>,
    id: u64,
    name: &str,
    distance: f32,
    chat: &crate::chat::Chat,
    network: &crate::network::NetworkClient,
    session: &GameSession,
) {
    if !session.state.private_chat_off {
        if let Some(v) = &network.swap {
            if v.incoming && v.peer == id {
                trade_choices(choices, v);
            }
        } else if distance <= crate::protocol::TRADE_RANGE
            && network.traders.contains(&session.actor)
            && network.traders.contains(&id)
        {
            choices.push((
                format!("Trade with {name}"),
                Choice::Swap(SwapAction::Invite { player_id: id }),
            ));
        }
        choices.push((format!("Message {name}"), Choice::Message(id, name.into())));
        if chat.can_invite(session.actor, id) {
            choices.push((
                "Invite to group".into(),
                Choice::Group(GroupAction::Invite { player_id: id }),
            ));
        }
    }
    choices.push((format!("Wai to {name}"), Choice::Greet(id)));
    let short_name: String = name.chars().take(11).collect();
    let suffix = if short_name.len() < name.len() {
        "..."
    } else {
        ""
    };
    choices.push((
        format!("Compare skills - {short_name}{suffix}"),
        Choice::Compare(id),
    ));
    if network
        .following
        .as_ref()
        .is_some_and(|(leader, _)| *leader == id)
    {
        choices.push(("Stop following".into(), Choice::Follow(None)));
    } else {
        choices.push((format!("Follow {name}"), Choice::Follow(Some(id))));
    }
    if !chat.online_friends.values().any(|peer| *peer == id) {
        choices.push((format!("Add friend  {name}"), Choice::AddFriend(id)));
    }
    choices.push((format!("Ignore {name}"), Choice::Ignore(id)));
}

fn map_player_page(
    id: u64,
    name: &str,
    role: crate::chart::local::PlayerRole,
    position: Vec3,
    distance: f32,
    chat: &crate::chat::Chat,
    network: &crate::network::NetworkClient,
    session: &GameSession,
) -> TargetPage {
    let mut choices = vec![(
        format!("Walk to {name}"),
        Choice::WalkToPlayer(id, position),
    )];
    if distance <= crate::protocol::FOLLOW_RANGE {
        player_actions(&mut choices, id, name, distance, chat, network, session);
    } else {
        if network
            .following
            .as_ref()
            .is_some_and(|(leader, _)| *leader == id)
        {
            choices.push(("Stop following".into(), Choice::Follow(None)));
        }
        if !session.state.private_chat_off && role != crate::chart::local::PlayerRole::Visitor {
            choices.push((format!("Message {name}"), Choice::Message(id, name.into())));
        }
    }
    choices.push(("Cancel".into(), Choice::Cancel));
    TargetPage {
        title: format!("{}  /  {name}", role.label()),
        choices,
    }
}

pub fn point(
    (
        mut guide,
        market,
        talk,
        mut selection,
        mut tracking,
        chart,
        mut search,
        mut gains,
        mut chat,
        chat_tabs,
        chat_lines,
        speakers,
        signs,
        stop_batch,
        mut graphics,
        assets,
    ): (
        ResMut<crate::ui::guide::Guide>,
        Res<crate::ui::market::Market>,
        Res<crate::ui::dialogue::Conversation>,
        ResMut<pack::Selection>,
        ResMut<crate::ui::Tracking>,
        Res<wayfinding::ChartState>,
        ResMut<wayfinding::search::Search>,
        ResMut<crate::ui::gains::Tracking>,
        ResMut<crate::chat::Chat>,
        Query<(&ChatPart, &RelativeCursorPosition)>,
        Query<(&crate::chat::Line, &RelativeCursorPosition)>,
        Query<(
            &crate::chat::SpeakerTarget,
            &RelativeCursorPosition,
            &Visibility,
        )>,
        Query<(
            &crate::chat::SignTarget,
            &RelativeCursorPosition,
            &Visibility,
        )>,
        Query<&RelativeCursorPosition, With<crate::ui::batch::Stop>>,
        ResMut<crate::lighting::Graphics>,
        Res<AssetServer>,
    ),
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    (scale, wheel, dots): (
        Res<UiScale>,
        Res<crate::ui::wheel::Wheel>,
        Query<&crate::ui::local_sites::Dot>,
    ),
    (
        panels,
        mut orbit,
        mut here,
        mut atlas,
        controls,
        mut network,
        others,
        route,
        books,
        mut request,
        mut page,
        mut music,
        time,
        visible_picks,
        meshes,
    ): (
        Query<
            (&RelativeCursorPosition, Has<WardMap>),
            (
                Without<Choice>,
                Without<crate::chat::SpeakerTarget>,
                Without<crate::chat::SignTarget>,
                Without<BookMark>,
            ),
        >,
        ResMut<crate::game::OrbitCamera>,
        Single<&mut Transform, With<crate::game::Player>>,
        Single<&mut Node, With<Atlas>>,
        Query<(&MapControl, &RelativeCursorPosition)>,
        ResMut<crate::network::NetworkClient>,
        Query<(
            &crate::network::RemotePlayer,
            &crate::world::VisiblePick,
            &Name,
        )>,
        Res<crate::navigation::Route>,
        Query<(&BookMark, &RelativeCursorPosition, &Visibility)>,
        ResMut<OpenJournal>,
        ResMut<crate::ui::Page>,
        ResMut<crate::music::Music>,
        Res<Time>,
        Query<&crate::world::VisiblePick>,
        Res<Assets<Mesh>>,
    ),
    cameras: Query<(&Camera, &GlobalTransform), With<FollowCamera>>,
    targets: Query<(
        Entity,
        &GlobalTransform,
        &WorldInteractable,
        Option<&crate::world::SightObstacle>,
        Option<&Visibility>,
    )>,
    mut rows: Query<(&Choice, &RelativeCursorPosition, &mut BackgroundColor)>,
    mut menu: ResMut<Menu>,
    content: Res<ContentDatabase>,
    mut target: ResMut<MoveTarget>,
    mut pending: ResMut<PendingInteraction>,
    mut session: ResMut<GameSession>,
    mut feedback: ResMut<Feedback>,
) {
    let left = buttons.just_pressed(MouseButton::Left);
    let right = buttons.just_pressed(MouseButton::Right);
    let had_selection = selection.0.is_some();
    feedback.interactive = false;
    feedback.hovered = None;
    feedback.map_site = None;
    feedback.map_pile = None;
    feedback.player = None;
    feedback.hint = None;
    if keys.any_just_pressed([
        KeyCode::Escape,
        KeyCode::KeyE,
        KeyCode::KeyW,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
    ]) || selection
        .0
        .as_ref()
        .is_some_and(|id| !session.state.inventory.contains_key(id))
    {
        selection.0 = None;
    }
    menu.consumed =
        network.trading() || network.paused() || guide.open() || market.open() || talk.open();
    if network.comparison.is_some() {
        if menu.consumed
            || left
            || right
            || keys.just_pressed(KeyCode::Escape)
            || atlas.display != Display::None
        {
            network.comparison = None;
        }
        menu.consumed = true;
        return;
    }
    if menu.consumed {
        return;
    }
    let open = atlas.display != Display::None;
    if open && (search.consumed || search.open) {
        menu.consumed = true;
        return;
    }
    let hover =
        controls
            .iter()
            .filter(|(_, c)| c.cursor_over())
            .min_by_key(|(kind, _)| match kind {
                MapControl::Destination | MapControl::Objective | MapControl::ClearPin => 0,
                MapControl::Chart | MapControl::SocialPlayer(_) => 2,
                _ => 1,
            });
    if hover.is_some() {
        feedback.interactive = true;
    }
    let toggle = keys.just_pressed(KeyCode::KeyM)
        || (left && menu.root.is_none() && matches!(hover, Some((MapControl::Toggle, _))));
    if open || toggle {
        // Header controls act on press. The terrain, including its markers,
        // only commits a click after we know this was not a pan.
        let left = if open && chart.over_surface() {
            chart.click
        } else {
            left
        };
        menu.close(&mut commands);
        menu.consumed = true;
        if toggle || keys.just_pressed(KeyCode::Escape) {
            atlas.display = if open { Display::None } else { Display::Flex };
        } else if left || right {
            let bounds = wayfinding::map_rect(&content.world);
            let world = &content.world;
            let mut visit = None;
            let (city, arrival) = match hover {
                Some((MapControl::ClearPin, _)) => {
                    *tracking = default();
                    return;
                }
                Some((MapControl::Objective, _)) => {
                    let Some(goal) = tracking.point else { return };
                    visit = tracking
                        .resident(&content, &session.state)
                        .map(|id| (id, goal));
                    (
                        None,
                        world.beside(here.translation.xz(), goal, tracking.radius),
                    )
                }
                Some((MapControl::City(id), _)) => (Some(id.as_str()), world.city_arrival(id)),
                Some((MapControl::Chart, cursor)) => {
                    let Some(uv) = cursor.normalized else { return };
                    if let Some((i, goal)) = chart.site {
                        let obj = &world.objects[i];
                        visit = obj.patrol.as_ref().map(|_| (obj.id.as_str(), goal));
                        (
                            None,
                            world.beside(here.translation.xz(), goal, obj.collision_radius),
                        )
                    } else {
                        let p = world.clamp_point(
                            chart
                                .entrance
                                .unwrap_or_else(|| chart.view.point(bounds, uv)),
                        );
                        (None, world.chart_landing(p))
                    }
                }
                _ if right => return,
                _ => {
                    atlas.display = Display::None;
                    return;
                }
            };
            let Some(arrival) = arrival else { return };
            selection.0 = None;
            pending.0 = None;
            if left {
                target.set(None);
                session.nearby = None;
                if network.connected {
                    if let Some((id, _)) = visit {
                        network.teleport_to_resident(id);
                    } else {
                        network.teleport(city, arrival.xz());
                    }
                } else {
                    crate::actions::cancel(&mut session.work, 0);
                    network.gestures.clear();
                    session.state.cancel_trial("Teleporting stops the clock.");
                    here.translation = arrival;
                }
            } else if let Some((id, goal)) = visit {
                target.visit(world, here.translation.xz(), goal, Some(id));
            } else {
                target.set(Some(arrival));
                if matches!(hover, Some((MapControl::Objective, _))) {
                    target.station = tracking.station;
                }
            }
            atlas.display = Display::None;
        }
        return;
    }
    if keys.just_pressed(KeyCode::KeyN) && menu.root.is_none() {
        let mut hud = session.state.tab_hud;
        hud.labels = hud.labels.next();
        network.set_tab_hud(&mut session.state, hud);
    }
    let over_stop = menu.root.is_none()
        && stop_batch.iter().any(|c| c.cursor_over())
        && session.work.iter().any(|w| w.gathering_for(session.actor));
    if over_stop {
        feedback.interactive = true;
        feedback.hint = Some("Stop now and keep completed rounds  [Esc]".into());
    }
    if (keys.just_pressed(KeyCode::Escape) || (left && over_stop))
        && menu.root.is_none()
        && session
            .work
            .iter()
            .any(|w| w.gathering_for(session.actor) || w.casting_for(session.actor))
    {
        if network.connected {
            network.stop_gathering();
        } else {
            crate::actions::cancel(&mut session.work, 0);
        }
    }
    if over_stop {
        menu.consumed = left || right;
        return;
    }
    if network.following.is_some()
        && menu.root.is_none()
        && keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyE])
    {
        network.follow(None);
    }
    if menu.root.is_some() {
        if keys.just_pressed(KeyCode::Escape) || buttons.pressed(MouseButton::Middle) {
            menu.close(&mut commands);
            return;
        }
        if !left
            && !right
            && let Some(next) = menu.turn(wheel.targets)
        {
            menu.show_page(&mut commands, next);
            menu.consumed = true;
            return;
        }
        for (choice, cursor, mut color) in &mut rows {
            if let Choice::Take(id) = choice
                && cursor.cursor_over()
            {
                if let Some(item) = network.pile(*id) {
                    let access = if item.public {
                        "Anyone can pick this up"
                    } else {
                        "Only you can pick this up"
                    };
                    feedback.hint =
                        Some(format!("{}\n{access}", pickup_label(&content, item, false)));
                } else {
                    // Never shift another action under the cursor when a pile disappears.
                    color.set_if_neq(BackgroundColor(Color::NONE));
                    feedback.interactive = false;
                    feedback.hint = Some("That item is no longer here.".into());
                    if left {
                        menu.consumed = true;
                        return;
                    }
                    continue;
                }
            }
            color.set_if_neq(BackgroundColor(if cursor.cursor_over() {
                HOVER
            } else {
                Color::NONE
            }));
            if cursor.cursor_over() {
                feedback.interactive = true;
                if let Choice::Use(_, target) = choice
                    && let Some(hint) = batch_hint(&content, target)
                {
                    feedback.hint = Some(hint);
                }
                if let Choice::TargetPage(index) = choice
                    && let Some(page) = menu.pages.get(*index)
                {
                    feedback.hint =
                        Some(format!("{}\nClick or scroll to switch targets", page.title));
                }
                if matches!(choice, Choice::AnyFree(..)) {
                    feedback.hint = Some("Use this spot if free. Switch to a nearby one if taken.\nStop if all spots are busy.".into());
                }
                if let Choice::Station(_, station, _) = choice
                    && let Some(def) = content
                        .game
                        .interactions
                        .iter()
                        .find(|d| d.id == station.interaction_id)
                {
                    feedback.hint = Some(format!("{}  /  {}", def.prompt, station.name));
                }
                if let Choice::Group(GroupAction::LiveMap { enabled, .. }) = choice {
                    feedback.hint = Some(if *enabled {
                        "Share your moving map marker with this group for 5 minutes.\nStops when membership or leadership changes."
                    } else {
                        "Remove your live marker for everyone now."
                    }.into());
                }
                if matches!(choice, Choice::Group(GroupAction::ShareSpot { .. })) {
                    feedback.hint = Some("Send this group a map link to your current spot.\nThe marker stays here when you move.".into());
                }
                if let Choice::Gesture(kind) = choice {
                    feedback.hint = Some(
                        if let Some(index) = session.state.locked_emote(&content.game, *kind) {
                            format!(
                                "Unlock {}\nComplete {}",
                                kind.name(),
                                content.game.quests[index].name
                            )
                        } else {
                            format!("Perform {} while standing still", kind.name())
                        },
                    );
                }
                if let Choice::Friend(slot) = choice {
                    feedback.hint = Some(
                        if chat.online_friends.contains_key(slot) {
                            "Click to send a private message"
                        } else {
                            "Both players must add each other and enable private chat"
                        }
                        .into(),
                    );
                }
                if let Choice::Music(control) = choice {
                    feedback.hint = Some(music.hint(*control, &content.game, &session.state));
                }
                if let Choice::Graphics(mode) = choice {
                    use crate::lighting::Graphics;
                    feedback.hint = Some(
                        match mode {
                            Graphics::Full => "Smooth edges, shadows and full lighting",
                            Graphics::Balanced => "Shadows and closer lighting",
                            Graphics::Fast => "Nearby lights only, shadows off",
                        }
                        .into(),
                    );
                }
            }
            if !left || !cursor.cursor_over() {
                continue;
            }
            match choice {
                Choice::TargetPage(index) => {
                    menu.show_page(&mut commands, *index);
                    menu.consumed = true;
                    return;
                }
                Choice::Message(id, name) => chat.message(*id, name.clone()),
                Choice::AddFriend(id) => network.add_friend(*id),
                Choice::RemoveFriend(slot) => network.remove_friend(*slot),
                Choice::Friends { manage } => {
                    let Ok(window) = windows.single() else { return };
                    let Some(pointer) = feedback.position(window) else {
                        return;
                    };
                    let friends = &session.state.friends;
                    let mut options = Vec::new();
                    for f in friends {
                        options.push(if *manage {
                            (
                                format!("Remove #{}  {}", f.slot, f.name),
                                Choice::RemoveFriend(f.slot),
                            )
                        } else {
                            (format!("#{}    {}", f.slot, f.name), Choice::Friend(f.slot))
                        });
                    }
                    if friends.is_empty() {
                        options.push((
                            "Right-click a player to add a friend".into(),
                            Choice::Cancel,
                        ));
                    } else {
                        options.push((
                            (if *manage {
                                "Back to friends"
                            } else {
                                "Manage friends"
                            })
                            .into(),
                            Choice::Friends { manage: !*manage },
                        ));
                    }
                    options.push(("Close".into(), Choice::Cancel));
                    let title = if *manage {
                        "Remove a friend".into()
                    } else {
                        format!(
                            "Friends   /   {} of {}",
                            friends.len(),
                            crate::protocol::FRIEND_LIMIT
                        )
                    };
                    menu.open(
                        &mut commands,
                        window.size() / scale.0,
                        pointer / scale.0,
                        &title,
                        options,
                    );
                    menu.consumed = true;
                    return;
                }
                Choice::Friend(slot) => {
                    if let Some(&id) = chat.online_friends.get(slot)
                        && let Some(f) = session.state.friends.iter().find(|f| f.slot == *slot)
                        && !session.state.private_chat_off
                    {
                        chat.message(id, f.name.clone());
                    } else {
                        menu.consumed = true;
                        return;
                    }
                }
                Choice::Ignore(id) => network.ignore(*id),
                Choice::Unignore(slot) => network.unignore(*slot),
                Choice::ManageGroup(revision) => {
                    if *revision == chat.revision
                        && chat.members.first().is_some_and(|m| m.0 == session.actor)
                    {
                        let Ok(window) = windows.single() else { return };
                        let Some(pointer) = feedback.position(window) else {
                            return;
                        };
                        let pages = chat
                            .members
                            .iter()
                            .skip(1)
                            .map(|(id, name)| TargetPage {
                                title: name.clone(),
                                choices: vec![
                                    (
                                        "Make group leader".into(),
                                        Choice::ConfirmGroup(
                                            name.clone(),
                                            GroupAction::Transfer {
                                                revision: *revision,
                                                player_id: *id,
                                            },
                                        ),
                                    ),
                                    (
                                        "Remove from group".into(),
                                        Choice::ConfirmGroup(
                                            name.clone(),
                                            GroupAction::Remove {
                                                revision: *revision,
                                                player_id: *id,
                                            },
                                        ),
                                    ),
                                    ("Cancel".into(), Choice::Cancel),
                                ],
                            })
                            .collect();
                        menu.open_targets(
                            &mut commands,
                            window.size() / scale.0,
                            pointer / scale.0,
                            pages,
                        );
                        menu.consumed = true;
                        return;
                    }
                }
                Choice::ConfirmGroup(name, action) => {
                    let Ok(window) = windows.single() else { return };
                    let Some(pointer) = feedback.position(window) else {
                        return;
                    };
                    let label = match action {
                        GroupAction::Transfer { .. } => "Confirm leadership transfer",
                        _ if chat.members.len() == 2 => "Remove and close group",
                        _ => "Confirm removal",
                    };
                    menu.open(
                        &mut commands,
                        window.size() / scale.0,
                        pointer / scale.0,
                        name,
                        vec![
                            ("Cancel".into(), Choice::Cancel),
                            (label.into(), Choice::Group(action.clone())),
                        ],
                    );
                    menu.consumed = true;
                    return;
                }
                Choice::Swap(action) => network.swap_action(action.clone()),
                Choice::Group(action) => network.group(action.clone()),
                Choice::Collection(id) => {
                    if let Some(index) = content.game.items.iter().position(|item| item.id == *id) {
                        selection.0 = None;
                        *request = OpenJournal::Collection(index);
                        *page = crate::ui::Page::Quests;
                    }
                }
                Choice::Prices(id, buy) => {
                    search.compare(id, *buy, here.translation.xz());
                    if search.open {
                        atlas.display = Display::Flex;
                    }
                }
                Choice::ShowPlace(revision, index) => {
                    if *revision == chat.revision
                        && (chat.shared_place == Some(*index)
                            || matches!(index, crate::chat::Destination::Live(_)))
                        && let Some(name) = chat.destination_name(*index, &content)
                        && search.focus_destination(*index, *revision, name, &chat)
                    {
                        atlas.display = Display::Flex;
                    }
                }
                Choice::SearchLog(channel) => chat.search_log(*channel),
                Choice::ClearLog(channel) => chat.clear_log(*channel),
                Choice::CompactGame(enabled) => network.compact_game(&mut session.state, *enabled),
                Choice::OverheadOnly(enabled) => chat.set_overhead_only(*enabled),
                Choice::PrivateChat(mode) => network.private_chat(*mode),
                Choice::Compare(id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    network.compare(*id);
                }
                Choice::Music(control) => {
                    if let Some(stamp) = control.locked_task(&content.game, &session.state) {
                        *request = OpenJournal::Diary(stamp);
                        *page = crate::ui::Page::Quests;
                        menu.close(&mut commands);
                        menu.consumed = true;
                        return;
                    }
                    music.select(
                        *control,
                        &content.game,
                        &session.state,
                        time.elapsed().as_nanos() as usize,
                    );
                    menu.consumed = true;
                    return;
                }
                Choice::Gesture(kind) => {
                    if let Some(index) = session.state.locked_emote(&content.game, *kind) {
                        *request = OpenJournal::Quest(index);
                        *page = crate::ui::Page::Quests;
                    } else if target.point().is_none()
                        && network.following.is_none()
                        && !session.work.iter().any(|job| {
                            job.owner == Some(session.actor) || job.gathering_for(session.actor)
                        })
                    {
                        network.emote(*kind, None, orbit.yaw);
                    }
                }
                Choice::Greet(id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    network.emote(crate::protocol::Emote::Wai, Some(*id), orbit.yaw);
                }
                Choice::Follow(id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    target.set(None);
                    pending.0 = None;
                    selection.0 = None;
                    network.follow(*id);
                }
                Choice::Rally(point) => {
                    network.mark_ground(*point);
                    feedback.mark(menu.origin, Intent::Use);
                }
                Choice::Drop(action) => {
                    selection.0 = None;
                    network.ground_action(action.clone());
                }
                Choice::Take(id) => {
                    if let Some(item) = network.pile(*id) {
                        feedback.mark(menu.origin, Intent::Use);
                        target.take(item.id, item.position);
                        pending.0 = None;
                        selection.0 = None;
                    }
                }
                Choice::Walk(pos) | Choice::WalkToPlayer(_, pos) => {
                    feedback.mark(menu.origin, Intent::Walk);
                    target.set(Some(*pos));
                    pending.0 = None;
                }
                Choice::QuestEntry(index) => {
                    *request = OpenJournal::Quest(*index);
                    *page = crate::ui::Page::Quests;
                }
                Choice::TrackQuest(index) => tracking.toggle_quest(*index),
                Choice::SkillGuide(skill, tab) => {
                    guide.inspect_skill(*skill, *tab, here.translation.xz())
                }
                Choice::SkillGoal(skill, level) => {
                    guide.set_goal(*skill, *level, &content, &session, &network)
                }
                Choice::StationGuide(station, skill) => {
                    guide.inspect_station(*station, *skill, here.translation.xz());
                }
                Choice::MapSupply(station, action) => {
                    tracking.pin_supplies(*station, *action);
                    atlas.display = Display::Flex;
                }
                Choice::MapRecipe(stop) => {
                    tracking.pin_training(*stop);
                    atlas.display = Display::Flex;
                }
                Choice::StationList(title, links) => {
                    let Ok(window) = windows.single() else { return };
                    let mut options = links.clone();
                    options.push(("Cancel".into(), Choice::Cancel));
                    let bounds = window.size() / scale.0;
                    let mut anchor = menu.origin / scale.0;
                    if links
                        .iter()
                        .any(|(_, c)| matches!(c, Choice::Station(..) | Choice::Use(..)))
                    {
                        anchor = menu.anchor + Vec2::new(menu.width * 0.5, 10.);
                    }
                    if links.iter().any(|(_, c)| matches!(c, Choice::Drop(_))) {
                        // A double click should land on the heading or Cancel.
                        anchor = feedback.position(window).unwrap_or(menu.origin) / scale.0;
                        let height = ROW * (options.len() + 1) as f32 + 10.;
                        if anchor.y + height > bounds.y {
                            anchor.y -= height - ROW;
                        }
                    }
                    menu.open(&mut commands, bounds, anchor, title, options);
                    menu.consumed = true;
                    return;
                }
                Choice::EditLeftClick(index) => {
                    let options = left_click_options(&content, &session, *index);
                    let origin = menu.origin;
                    let Ok(window) = windows.single() else { return };
                    menu.open(
                        &mut commands,
                        window.size() / scale.0,
                        origin / scale.0,
                        "Choose left-click action",
                        options,
                    );
                    menu.consumed = true;
                    return;
                }
                Choice::SetQuickItem(id, enabled) => {
                    network.set_quick_item(&mut session.state, &content, id.clone(), *enabled);
                }
                Choice::SetLeftClick(object, choice) => {
                    network.set_left_click(&mut session.state, object.clone(), choice.clone());
                }
                Choice::AnyFree(stop, action) => {
                    feedback.mark(menu.origin, Intent::Use);
                    target.set(Some(Vec3::from_array(
                        content.world.objects[stop.primary].position,
                    )));
                    target.station = Some(*stop);
                    pending.0 = Some(action.clone());
                }
                Choice::Use(pos, action) | Choice::Station(pos, action, _) => {
                    feedback.mark(menu.origin, Intent::Use);
                    target.set(Some(*pos));
                    pending.0 = Some(action.clone());
                }
                Choice::SetWorn(id, worn) => {
                    feedback.mark(menu.origin, Intent::Use);
                    selection.0 = None;
                    network.set_worn(&mut session.state, &content, id.clone(), *worn);
                }
                Choice::Cast(id, repeat) => {
                    crate::ui::spellbook::cast(
                        &mut session,
                        &content,
                        &network,
                        &mut target,
                        &mut pending,
                        id,
                        *repeat,
                    );
                }
                Choice::RestoreEnergy(item_id) => {
                    feedback.mark(menu.origin, Intent::Use);
                    network.restore_energy(&mut session.state, &content, item_id.clone());
                }
                Choice::Examine(text) => {
                    feedback.mark(menu.origin, Intent::Use);
                    session.state.journal.push(text.clone());
                }
                Choice::Graphics(mode) => graphics.select(*mode),
                Choice::Tabs(settings) => network.set_tab_hud(&mut session.state, *settings),
                Choice::Xp(settings) => network.set_xp_hud(&mut session.state, settings.clone()),
                Choice::ResetSessionXp => gains.0.reset_session(),
                Choice::Face(yaw) => orbit.yaw = *yaw,
                Choice::Cancel => {}
            }
            break;
        }
        if left || right {
            menu.close(&mut commands);
        }
        if left {
            menu.consumed = true;
            return;
        }
    }
    if menu.root.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        network.toggle_run();
        return;
    }
    let on_flag = matches!(hover, Some((MapControl::Destination, _)));
    if target.point().is_some() || pending.0.is_some() {
        if (on_flag && right) || (keys.just_pressed(KeyCode::Escape) && !had_selection) {
            target.set(None);
            pending.0 = None;
            if network.connected {
                network.stop_walking();
            }
            menu.consumed = true;
            return;
        }
        if on_flag && !left && !route.finished() {
            let remaining = route.remaining_distance(here.translation.xz());
            let seconds = network.run.travel_seconds(remaining).ceil() as u32;
            let eta = if seconds >= 60 {
                format!("{}m {:02}s", seconds / 60, seconds % 60)
            } else {
                format!("{seconds}s")
            };
            feedback.hint = Some(format!(
                "{:.0} units  /  About {eta}\nRight-click to stop [Esc]",
                remaining.ceil()
            ));
            return;
        }
    }
    let Ok(window) = windows.single() else { return };
    let Some(pointer) = feedback.position(window) else {
        return;
    };
    if let Some((MapControl::Rally(point), _)) = hover {
        // Only accept clicks on the point drawn last frame, even if a new mark just arrived.
        if network.rally.as_ref().is_none_or(|r| r.point != *point) {
            return;
        }
        feedback.hint = Some("Walk to marker  /  Right-click to hide".into());
        if right {
            network.rally = None;
            menu.consumed = true;
        } else if left {
            selection.0 = None;
            pending.0 = None;
            target.set(Some(Vec3::new(point.x, 0., point.y)));
            feedback.mark(pointer, Intent::Walk);
            menu.consumed = true;
        }
        return;
    }
    if matches!(hover, Some((MapControl::Checkpoint, _))) {
        if left
            && let Some((_, _, id)) = session.checkpoint(&content)
            && let Some((_, pose, action, _, _)) =
                targets.iter().find(|(_, _, a, _, _)| a.object_id == id)
        {
            feedback.mark(pointer, Intent::Use);
            selection.0 = None;
            target.set(Some(pose.translation()));
            pending.0 = Some(action.clone());
            menu.consumed = true;
        }
        return;
    }
    if let Some(link) = chat_lines
        .iter()
        .find_map(|(line, pos)| pos.cursor_over().then_some(line.link).flatten())
    {
        menu.consumed = left || right;
        match link {
            Link::Collection(index) => {
                let Some(item) = content.game.items.get(index) else {
                    return;
                };
                feedback.interactive = true;
                feedback.hint = Some(format!("View collection  /  {}", item.name));
                if left {
                    selection.0 = None;
                    *request = OpenJournal::Collection(index);
                    *page = crate::ui::Page::Quests;
                }
            }
            Link::Place {
                revision,
                destination,
            } => {
                // The roster can change between layout and input.
                if !network.connected || chat.members.is_empty() || revision != chat.revision {
                    return;
                }
                let Some(name) = chat.destination_name(destination, &content) else {
                    return;
                };
                feedback.interactive = true;
                feedback.hint = Some(format!("Show on map  /  {name}"));
                if left && search.focus_destination(destination, revision, name, &chat) {
                    atlas.display = Display::Flex;
                }
            }
        }
        return;
    }
    if let Some(token) = chat_lines
        .iter()
        .find_map(|(line, pos)| pos.cursor_over().then_some(line.trade_token).flatten())
    {
        // A packet can replace the invitation between layout and this click.
        menu.consumed = left || right;
        if let Some(v) = network
            .swap
            .as_ref()
            .filter(|v| v.incoming && v.token == token)
        {
            feedback.interactive = true;
            feedback.hint = Some(format!(
                "Review trade with {}  /  Right-click to decline",
                v.name
            ));
            if left {
                network.swap_action(SwapAction::Accept {
                    revision: v.revision,
                });
            } else if right {
                let mut options = vec![];
                trade_choices(&mut options, v);
                options.push(("Cancel".into(), Choice::Cancel));
                menu.open(
                    &mut commands,
                    window.size() / scale.0,
                    pointer / scale.0,
                    "Trade request",
                    options,
                );
            }
        }
        return;
    }
    if network.connected
        && let Some((id, name)) = chat_lines
            .iter()
            .find_map(|(line, pos)| if pos.cursor_over() { line.peer() } else { None })
    {
        feedback.interactive = true;
        feedback.hint = Some(format!("{name}  /  Right-click for options"));
        if right {
            let mut options = vec![];
            if !session.state.private_chat_off {
                options.push((format!("Message {name}"), Choice::Message(id, name.into())));
            }
            options.push((format!("Add friend  {name}"), Choice::AddFriend(id)));
            options.push((format!("Ignore {name}"), Choice::Ignore(id)));
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                name,
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if chat_tabs
        .iter()
        .any(|(part, pos)| matches!(part, ChatPart::Music) && pos.cursor_over())
    {
        feedback.interactive = true;
        feedback.hint = Some(music.status(&content.game));
        if left || right {
            menu.root = Some(music.panel(
                &mut commands,
                &assets,
                &session,
                &content.game,
                window.size() / scale.0,
                pointer / scale.0,
            ));
            menu.consumed = true;
        }
        return;
    }
    if let Some((part, _)) = chat_tabs.iter().find(|(part, pos)| {
        matches!(part, ChatPart::Gallery | ChatPart::Gesture(_)) && pos.cursor_over()
    }) {
        feedback.interactive = true;
        let more = matches!(part, ChatPart::Gallery);
        feedback.hint = Some(
            if more {
                "Browse gestures and quest rewards"
            } else {
                "Right-click for all gestures"
            }
            .into(),
        );
        if right || (more && left) {
            menu.close(&mut commands);
            menu.root = Some(crate::chat::gallery(
                &mut commands,
                &assets,
                &content,
                &session,
                window.size() / scale.0,
                pointer / scale.0,
            ));
            menu.consumed = true;
        }
        return;
    }
    let tab = chat_tabs.iter().find_map(|(part, pos)| match part {
        ChatPart::Filter(channel) if pos.cursor_over() => Some(*channel),
        _ => None,
    });
    if let Some(channel @ (Channel::All | Channel::Game | Channel::Nearby)) = tab {
        feedback.interactive = true;
        feedback.hint = Some(
            if channel == Channel::Nearby {
                "Right-click for nearby speech and history"
            } else if channel == Channel::Game {
                if network.swap.as_ref().is_some_and(|v| v.incoming) {
                    "Show trade request  /  Right-click to respond"
                } else if session.state.compact_game {
                    "Work summaries on. Right-click for full messages"
                } else {
                    "Right-click to summarise work or search history"
                }
            } else {
                "Right-click to search or clear history"
            }
            .into(),
        );
        if right {
            let mut options = Vec::new();
            let (title, clear) = match channel {
                Channel::Nearby => {
                    let overhead = chat.overhead_only();
                    options.push((
                        (if overhead {
                            "Show speech in chat"
                        } else {
                            "Show overhead only"
                        })
                        .into(),
                        Choice::OverheadOnly(!overhead),
                    ));
                    ("Nearby speech", "Clear nearby history")
                }
                Channel::Game => {
                    if let Some(v) = network.swap.as_ref().filter(|v| v.incoming) {
                        trade_choices(&mut options, v);
                    }
                    let compact = session.state.compact_game;
                    options.push((
                        (if compact {
                            "Show full messages"
                        } else {
                            "Summarise work"
                        })
                        .into(),
                        Choice::CompactGame(!compact),
                    ));
                    ("Game messages", "Clear game history")
                }
                _ => ("All channels", "Clear all chat history"),
            };
            if network.connected {
                options.push(("Search history".into(), Choice::SearchLog(channel)));
            }
            options.push((clear.into(), Choice::ClearLog(channel)));
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                title,
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if tab == Some(Channel::Group) && network.connected {
        feedback.interactive = true;
        feedback.hint = Some("Right-click for invitations and group members".into());
        if right {
            let mut options = vec![];
            let title = if let Some((token, name)) = &chat.invitation {
                for (label, accept) in [("Accept invitation", true), ("Decline", false)] {
                    options.push((
                        label.into(),
                        Choice::Group(GroupAction::Respond {
                            token: *token,
                            accept,
                        }),
                    ));
                }
                format!("Invitation from {name}")
            } else if !chat.members.is_empty() {
                if let Some(destination) = chat.shared_place
                    && let Some(name) = chat.destination_name(destination, &content)
                {
                    options.push((
                        format!("Map: {name}"),
                        Choice::ShowPlace(chat.revision, destination),
                    ));
                }
                let sharing = chat.live.contains_key(&session.actor);
                options.push((
                    if sharing {
                        "Stop live sharing"
                    } else {
                        "Share live for 5 min"
                    }
                    .into(),
                    Choice::Group(GroupAction::LiveMap {
                        revision: chat.revision,
                        enabled: !sharing,
                    }),
                ));
                for (id, name) in &chat.members {
                    if *id != session.actor && chat.live.contains_key(id) {
                        options.push((
                            format!("Live map: {name}"),
                            Choice::ShowPlace(chat.revision, crate::chat::Destination::Live(*id)),
                        ));
                    }
                }
                options.push((
                    "Share my spot".into(),
                    Choice::Group(GroupAction::ShareSpot {
                        revision: chat.revision,
                    }),
                ));
                if let Some(stop) = tracking.station {
                    options.push((
                        "Share my map pin".into(),
                        Choice::Group(GroupAction::SharePlace {
                            revision: chat.revision,
                            object_id: content.world.objects[stop.chosen].id.clone(),
                        }),
                    ));
                }
                if let Some((index, area)) = search.nearest_bank(here.translation.xz()) {
                    options.push((
                        format!("Share {area} bank"),
                        Choice::Group(GroupAction::SharePlace {
                            revision: chat.revision,
                            object_id: content.world.objects[index].id.clone(),
                        }),
                    ));
                }
                for (idx, (id, name)) in chat.members.iter().enumerate() {
                    let role = if idx == 0 { "Leader" } else { "Member" };
                    if *id == session.actor {
                        options.push((format!("{role}  {name} (you)"), Choice::Cancel));
                    } else {
                        options.push((
                            format!("{role}  {name}"),
                            Choice::Message(*id, name.clone()),
                        ));
                    }
                }
                if chat.members[0].0 == session.actor {
                    options.push(("Manage members".into(), Choice::ManageGroup(chat.revision)));
                }
                options.push((
                    "Leave group".into(),
                    Choice::Group(GroupAction::Leave {
                        revision: chat.revision,
                    }),
                ));
                format!(
                    "Group   {}/{}",
                    chat.members.len(),
                    crate::protocol::GROUP_LIMIT
                )
            } else {
                "Invite a nearby player".into()
            };
            options.push(("Search history".into(), Choice::SearchLog(Channel::Group)));
            options.push((
                "Clear group history".into(),
                Choice::ClearLog(Channel::Group),
            ));
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                &title,
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if tab == Some(Channel::Private) && network.connected {
        feedback.interactive = true;
        feedback.hint = Some("Right-click for friends, privacy and ignores".into());
        if right {
            let mode = session.state.private_mode();
            let ignored = &session.state.ignored;
            let mut options = Vec::new();
            for (choice, label) in [
                (PrivateMode::On, "Turn private chat on"),
                (PrivateMode::Friends, "Receive from friends only"),
                (PrivateMode::Off, "Turn private chat off"),
            ] {
                if mode != choice {
                    options.push((label.into(), Choice::PrivateChat(choice)));
                }
            }
            options.push((
                format!(
                    "Friends   ({}/{} online)",
                    chat.online_friends.len(),
                    session.state.friends.len()
                ),
                Choice::Friends { manage: false },
            ));
            for entry in ignored {
                options.push((
                    format!("Unignore #{}  {}", entry.slot, entry.name),
                    Choice::Unignore(entry.slot),
                ));
            }
            options.push(("Search history".into(), Choice::SearchLog(Channel::Private)));
            options.push((
                "Clear private history".into(),
                Choice::ClearLog(Channel::Private),
            ));
            options.push(("Cancel".into(), Choice::Cancel));
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                &format!(
                    "{mode:?}  /  Ignored {}/{}",
                    ignored.len(),
                    crate::protocol::IGNORE_LIMIT
                ),
                options,
            );
            menu.consumed = true;
        }
        return;
    }
    if let Some((MapControl::Compass, _)) = hover {
        let hud = session.state.tab_hud;
        feedback.hint = Some(format!(
            "Face north  /  Right-click for options\nWorld labels [N]  /  {:?}",
            hud.labels
        ));
        if left {
            orbit.yaw = 0.;
        } else if right {
            use std::f32::consts::{FRAC_PI_2, PI};
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                "Compass and labels",
                vec![
                    ("North".into(), Choice::Face(0.)),
                    ("East".into(), Choice::Face(-FRAC_PI_2)),
                    ("South".into(), Choice::Face(PI)),
                    ("West".into(), Choice::Face(FRAC_PI_2)),
                    (
                        format!("World labels [N]  /  {:?}", hud.labels.next()),
                        Choice::Tabs(crate::protocol::TabHud {
                            labels: hud.labels.next(),
                            ..hud
                        }),
                    ),
                    ("Cancel".into(), Choice::Cancel),
                ],
            );
        }
        menu.consumed = left || right;
        return;
    }
    if matches!(hover, Some((MapControl::Toggle, _))) {
        feedback.hint = Some("Open region map [M]".into());
        return;
    }
    let loaded = || {
        targets
            .iter()
            .map(|(_, pose, action, _, _)| (pose.translation(), action))
    };
    let mut over_panel = false;
    for (cursor, map) in &panels {
        if !cursor.cursor_over() {
            continue;
        }
        over_panel = true;
        if !map {
            continue;
        }
        let Some(uv) = cursor.normalized else {
            continue;
        };
        let Some(point) = crate::chart::local::unproject(uv, here.translation.xz(), orbit.yaw)
        else {
            continue;
        };
        let p = content.world.clamp_point(point);
        let walk = Vec3::new(p.x, 0., p.y);
        if left {
            selection.0 = None;
            feedback.mark(pointer, Intent::Walk);
            pending.0 = None;
            target.set(Some(walk));
            return;
        }
        // A person standing on a resource must not hide its actions.
        if hover.is_some() && !matches!(hover, Some((MapControl::SocialPlayer(_), _))) {
            continue;
        }
        let mut people = Vec::new();
        for (control, cursor) in &controls {
            let MapControl::SocialPlayer(id) = *control else {
                continue;
            };
            if !cursor.cursor_over() {
                continue;
            }
            let Some((other, _, name)) = others.iter().find(|(other, ..)| other.id == id) else {
                continue;
            };
            let role = chat.player_role(id);
            let delta = other.position.xz() - here.translation.xz();
            let d = (cursor.normalized.unwrap_or_default() * role.diameter()).length_squared();
            people.push((d, id, role, other.position, delta.length(), name.as_str()));
        }
        people.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        use crate::ui::local_sites::Marker;
        let mut piles = Vec::new();
        let mut hits = Vec::new();
        for (marker, d) in dots.iter().filter_map(|dot| dot.hit(uv)) {
            match marker {
                Marker::Site(entity) => {
                    if let Ok((_, pose, action, _, visible)) = targets.get(entity)
                        && visible != Some(&Visibility::Hidden)
                    {
                        hits.push((d, pose.translation(), action, entity));
                    }
                }
                Marker::Pile(id) => {
                    if let Some(item) = network.pile(id) {
                        piles.push((d, item));
                    }
                }
            }
        }
        // Closest dot first, then newest drop, just like the ground overlay.
        piles.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.id.cmp(&a.1.id)));
        hits.sort_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| a.2.object_id.cmp(&b.2.object_id))
        });
        let count = hits.len() + people.len() + piles.len();
        if count == 0 {
            return;
        }
        feedback.interactive = true;
        let more = if count > 1 {
            format!(" +{}", count - 1)
        } else {
            String::new()
        };
        if let Some(&(.., id, role, _, distance, name)) = people.first() {
            feedback.player = Some(id);
            feedback.hint = Some(format!(
                "{}  /  {name}{more}  /  {distance:.0} units\nRight-click for options",
                role.label()
            ));
        } else if let Some(&(_, item)) = piles.first() {
            feedback.map_pile = Some(item.id);
            let distance = Vec2::from(item.position).distance(here.translation.xz());
            let access = if item.public { "Public" } else { "Private" };
            feedback.hint = Some(format!(
                "{}{more}  /  {distance:.0} units\n{access}  /  Right-click for options",
                pickup_label(&content, item, false)
            ));
        } else if let Some(&(_, pos, action, entity)) = hits.first() {
            feedback.map_site = Some(entity);
            let distance = pos.xz().distance(here.translation.xz());
            let availability = session
                .busy(&content, &action.object_id, &action.interaction_id)
                .map_or_else(String::new, |w| format!("  /  {}", w.availability()));
            feedback.hint = Some(format!(
                "{}{more}  /  {distance:.0} units{availability}\nRight-click for options",
                action.name
            ));
        }
        if right {
            let crowded = count > 1;
            let mut pages: Vec<_> = people
                .into_iter()
                .map(|(_, id, role, pos, distance, name)| {
                    map_player_page(id, name, role, pos, distance, &chat, &network, &session)
                })
                .collect();
            pages.extend(map_pile_pages(&content, here.translation.xz(), &piles));
            pages.extend(hits.into_iter().filter_map(|(_, pos, action, _)| {
                let mut page = object_page(&content, &session, &chat, pos, action, loaded())?;
                if crowded {
                    let offset = pos.xz() - here.translation.xz();
                    page.title = format!("{}  /  {}", action.name, stations::offset(offset));
                }
                page.choices.push(("Walk here".into(), Choice::Walk(walk)));
                page.choices.push(("Cancel".into(), Choice::Cancel));
                Some(page)
            }));
            selection.0 = None;
            menu.origin = pointer;
            let bounds = window.size() / scale.0;
            let width = Menu::width(&pages, bounds.x);
            // Keep the centre and edges of the dial visible when paging.
            let anchor = if Menu::height(&pages) + 244. <= bounds.y {
                Vec2::new(bounds.x - width * 0.5 - 12., 254.)
            } else {
                Vec2::new(bounds.x - 244. - width * 0.5, pointer.y / scale.0)
            };
            menu.open_targets(&mut commands, bounds, anchor, pages);
            menu.consumed = true;
        }
        return;
    }
    if over_panel {
        return;
    }
    // HUD controls above the world take precedence. A raised name or bubble
    // belongs to the speaker even when a different character stands behind it.
    if selection.0.is_none()
        && let Some(id) = speakers.iter().find_map(|(speaker, cursor, visible)| {
            (speaker.0 != session.actor && *visible != Visibility::Hidden && cursor.cursor_over())
                .then_some(speaker.0)
        })
        && let Some((other, _, name)) = others.iter().find(|(other, ..)| other.id == id)
        && other.position.xz().distance_squared(here.translation.xz())
            <= crate::protocol::FOLLOW_RANGE.powi(2)
    {
        let position = other.position;
        let name = name.as_str();
        feedback.interactive = true;
        feedback.player = Some(id);
        feedback.hint = Some(format!("Walk to {name}\nRight-click for options"));
        if right {
            let mut choices = vec![(
                format!("Walk to {name}"),
                Choice::WalkToPlayer(id, position),
            )];
            player_actions(
                &mut choices,
                id,
                name,
                position.xz().distance(here.translation.xz()),
                &chat,
                &network,
                &session,
            );
            choices.push(("Cancel".into(), Choice::Cancel));
            menu.origin = pointer;
            menu.open(
                &mut commands,
                window.size() / scale.0,
                pointer / scale.0,
                name,
                choices,
            );
        } else if left {
            feedback.mark(pointer, Intent::Walk);
            target.set(Some(position));
            pending.0 = None;
        }
        menu.consumed = left || right;
        return;
    }
    if selection.0.is_none() {
        let mut hits: Vec<_> = books
            .iter()
            .filter(|(_, cursor, visible)| **visible != Visibility::Hidden && cursor.cursor_over())
            .map(|(mark, cursor, _)| {
                (
                    cursor.normalized.unwrap_or_default().length_squared(),
                    mark.0,
                )
            })
            .collect();
        hits.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        if let Some(&(_, index)) = hits.first() {
            let quest = &content.game.quests[index];
            let kind = match session.state.quests.get(&quest.id).map(String::as_str) {
                Some("completed") => "Repeat quest",
                Some("started") => "In progress",
                _ => "New quest",
            };
            let more = if hits.len() > 1 {
                format!(" +{}", hits.len() - 1)
            } else {
                String::new()
            };
            feedback.interactive = true;
            feedback.hint = Some(format!(
                "{kind}  /  {}{more}\nOpen journal  /  Right-click for options",
                quest.name
            ));
            if left {
                *request = OpenJournal::Quest(index);
                *page = crate::ui::Page::Quests;
            } else if right {
                let pages = hits
                    .into_iter()
                    .map(|(_, index)| TargetPage {
                        title: content.game.quests[index].name.clone(),
                        choices: vec![
                            ("Open journal".into(), Choice::QuestEntry(index)),
                            (
                                (if tracking.tracks_quest(index) {
                                    "Unpin quest"
                                } else {
                                    "Track quest"
                                })
                                .into(),
                                Choice::TrackQuest(index),
                            ),
                            ("Cancel".into(), Choice::Cancel),
                        ],
                    })
                    .collect();
                menu.open_targets(
                    &mut commands,
                    window.size() / scale.0,
                    pointer / scale.0,
                    pages,
                );
            }
            menu.consumed = left || right;
            return;
        }
    }
    let Ok((camera, view)) = cameras.single() else {
        return;
    };
    let mut pages = Vec::new();
    if selection.0.is_none()
        && let Some(stack) = crate::ground_ui::project(&network, &content, camera, view, scale.0)
            .into_iter()
            .find(|s| (s.center - pointer / scale.0).abs().max_element() <= 16.)
    {
        let item = stack.items[0];
        feedback.interactive = true;
        let status = if item.public { "Public" } else { "Private" };
        let hint = if stack.items.len() > 1 {
            format!("Right-click to choose from {} piles", stack.items.len())
        } else {
            "Click to pick up".into()
        };
        feedback.hint = Some(format!(
            "{} / {status}\n{hint}",
            pickup_label(&content, item, false)
        ));
        if left {
            feedback.mark(pointer, Intent::Use);
            target.take(item.id, item.position);
            pending.0 = None;
        }
        menu.consumed = left || right;
        if !right || left {
            return;
        }
        // Ground icons are overlays. Keep their pickup pages in front, but
        // still raycast so a pile cannot hide a player or station's actions.
        pages = ground_pages(&stack.items, |item| pickup_label(&content, item, true));
    }
    let Ok(ray) = camera.viewport_to_world(view, pointer) else {
        return;
    };
    // The same surface limits hover, clicks and every right-click page.
    let surface = content.world.terrain_hit(ray.origin, *ray.direction, 90.);
    let in_view = |depth: &f32| surface.is_none_or(|t| *depth <= t + 0.001);
    // Keep distant downward clicks within the walking range.
    let ground = surface
        .or_else(|| (ray.direction.y < -1e-6).then_some(90.))
        .map(|t| {
            let p = content.world.clamp_point(ray.get_point(t).xz());
            Vec3::new(p.x, 0., p.y)
        });
    // Hover and left-click need only the nearest hit. Collect the rest only
    // when opening a menu, where each overlapping target gets its own page.
    let mut objects = Vec::new();
    let mut players = Vec::new();
    // A name belongs to its live entity. Never interact with geometry behind it.
    let sign = signs.iter().find_map(|(s, c, v)| {
        (c.cursor_over() && *v != Visibility::Hidden)
            .then_some(s.0)
            .flatten()
    });
    let hit = targets
        .iter()
        .filter_map(|(entity, transform, action, sight, visibility)| {
            if visibility == Some(&Visibility::Hidden) {
                return None;
            }
            if let Some(id) = sign {
                return (entity == id).then_some((0., transform.translation(), action, entity));
            }
            let hit = if let Ok(pick) = visible_picks.get(entity) {
                pick.hit(&ray, &meshes)
            } else if let Some(bounds) = sight.and_then(|s| s.active_pick_box()) {
                box_hit(&ray, transform, bounds)
            } else {
                station_hit(&ray, transform, action.pick_size, &action.extra_pick_boxes)
            };
            hit.filter(in_view)
                .map(|d| (d, transform.translation(), action, entity))
        })
        .inspect(|hit| {
            if right {
                objects.push(*hit);
            }
        })
        .min_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| a.2.object_id.cmp(&b.2.object_id))
        });
    // Leave the entity untouched so quest checkpoints and item targeting keep
    // their authored actions. All three pointer paths use the resolved default.
    let preferred = hit.and_then(|(_, _, target, _)| left_click(&content, &session, target));
    let hit = hit.map(|(depth, pos, target, entity)| {
        (
            depth,
            pos,
            preferred.as_ref().map_or(target, |(action, _)| action),
            entity,
        )
    });
    feedback.interactive = hit.is_some();
    feedback.hovered = hit.map(|h| h.3);
    if let Some((_, _, action, _)) = hit
        && let Some(job) = session.busy(&content, &action.object_id, &action.interaction_id)
    {
        feedback.hint = Some(format!(
            "{}  /  {}\nRight-click for options",
            action.name,
            job.availability()
        ));
    } else if let Some((_, _, action, _)) = hit
        && action.stock_resource.is_some()
        && crate::world::recovering(&session, &content, action).is_some()
    {
        feedback.hint = Some(format!(
            "{}  /  {}\nOut of stock  /  Right-click",
            content
                .game
                .interactions
                .iter()
                .find(|d| d.id == action.interaction_id)
                .map_or("Interact", |d| &d.prompt),
            action.name
        ));
    }
    if feedback.hint.is_none()
        && let Some((_, _, action, _)) = hit
        && let Some(def) = content
            .game
            .interactions
            .iter()
            .find(|d| d.id == action.interaction_id)
        && let Some(gate) = &def.requires_active
    {
        feedback.hint = Some(format!(
            "{}  /  {}\n{}  /  Right-click",
            def.prompt,
            action.name,
            gate.window_label(&session.work)
        ));
    }
    if let Some((action, prompt)) = &preferred
        && feedback.hint.is_none()
    {
        feedback.hint = Some(format!("{prompt}\n{}  /  Right-click", action.name));
    }
    if let Some(id) = selection.0.as_deref() {
        if right {
            selection.0 = None;
            return;
        }
        if let Some((_, pos, action, _)) = hit
            && let Some(item) = content.game.items.iter().find(|i| i.id == id)
        {
            let matches = pack::uses(&content, &session.state, &action.object_id, id);
            let mut usable = matches.iter().filter(|u| u.missing.is_none()).peekable();
            let first = usable.next();
            let reason = matches
                .first()
                .and_then(|u| u.missing.as_deref())
                .unwrap_or("Cannot use that here");
            feedback.interactive = first.is_some();
            let hint = first.map_or(reason, |u| {
                if usable.peek().is_some() {
                    "Choose an action"
                } else {
                    &u.def.prompt
                }
            });
            feedback.hint = Some(format!("Use {} on {}\n{}", item.name, action.name, hint));
            if !left {
                return;
            }
            let Some(first) = first else { return };
            let chosen = |id: &str| WorldInteractable {
                interaction_id: id.to_owned(),
                batch: default(),
                ..action.clone()
            };
            if usable.peek().is_some() || item.confirm_use {
                let mut options = matches
                    .iter()
                    .filter(|u| u.missing.is_none())
                    .map(|u| {
                        (
                            format!("{}  ({} {})", u.def.prompt, u.quantity, item.name),
                            Choice::Use(pos, chosen(&u.def.id)),
                        )
                    })
                    .collect::<Vec<_>>();
                options.push(("Cancel".into(), Choice::Cancel));
                menu.origin = pointer;
                menu.open(
                    &mut commands,
                    window.size() / scale.0,
                    pointer / scale.0,
                    &format!("Use {}", item.name),
                    options,
                );
            } else {
                feedback.mark(pointer, Intent::Use);
                target.set(Some(pos));
                pending.0 = Some(chosen(&first.def.id));
            }
            selection.0 = None;
            return;
        }
        if left {
            selection.0 = None;
        }
    }
    let other = others
        .iter()
        .filter_map(|(p, pick, name)| {
            if sign.is_some() {
                return None;
            }
            if p.position.xz().distance_squared(here.translation.xz())
                > crate::protocol::FOLLOW_RANGE.powi(2)
            {
                return None;
            }
            pick.hit(&ray, &meshes)
                .filter(in_view)
                .map(|distance| (distance, p.id, name.as_str(), p.position))
        })
        .inspect(|hit| {
            if right {
                players.push(*hit);
            }
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let front_player = other.filter(|p| hit.is_none_or(|h| p.0 < h.0));
    if let Some((_, id, name, _)) = front_player
        && selection.0.is_none()
    {
        feedback.interactive = true;
        feedback.player = Some(id);
        feedback.hovered = None;
        feedback.hint = Some(format!("Walk to {name}\nRight-click for options"));
    }
    if !left && !right {
        return;
    }
    if left {
        if let Some((_, pos, action, _)) = hit.filter(|_| front_player.is_none()) {
            feedback.mark(pointer, Intent::Use);
            target.set(Some(pos));
            pending.0 = Some(action.clone());
        } else if let Some(pos) = front_player.map(|p| p.3).or(ground) {
            feedback.mark(pointer, Intent::Walk);
            target.set(Some(pos));
            pending.0 = None;
        }
        return;
    }
    let mut ground_actions = Vec::new();
    if let Some(pos) = ground.filter(|_| sign.is_none()) {
        ground_actions.push(("Walk here".into(), Choice::Walk(pos)));
        if network.can_mark()
            && here.translation.xz().distance(pos.xz()) <= crate::protocol::CHAT_RANGE
            && crate::navigation::walkable(&content.world, pos.xz().to_array())
        {
            ground_actions.push(("Mark for nearby players".into(), Choice::Rally(pos.xz())));
        }
    }

    objects.sort_by(|a, b| a.2.object_id.cmp(&b.2.object_id));
    players.sort_by_key(|p| p.1);
    for (depth, pos, action, _) in objects {
        if let Some(mut page) = object_page(&content, &session, &chat, pos, action, loaded()) {
            page.choices.extend(ground_actions.iter().cloned());
            pages.push((depth, page));
        }
    }
    for (depth, id, name, position) in players {
        let mut choices = vec![(
            format!("Walk to {name}"),
            Choice::WalkToPlayer(id, position),
        )];
        choices.extend(ground_actions.iter().cloned());
        player_actions(
            &mut choices,
            id,
            name,
            position.xz().distance(here.translation.xz()),
            &chat,
            &network,
            &session,
        );
        pages.push((
            depth,
            TargetPage {
                title: name.into(),
                choices,
            },
        ));
    }
    if pages.is_empty() {
        pages.push((
            0.,
            TargetPage {
                title: "Choose an action".into(),
                choices: ground_actions,
            },
        ));
    }
    let pages = sorted_pages(pages);
    menu.origin = pointer;
    menu.open_targets(
        &mut commands,
        window.size() / scale.0,
        pointer / scale.0,
        pages,
    );
}

// Count only this object's options. Ground movement, other targets and
// Cancel are appended later. Generate the page only when the hover changes.
pub(crate) fn object_hint<'a>(
    content: &ContentDatabase,
    session: &GameSession,
    chat: &crate::chat::Chat,
    pos: Vec3,
    action: &WorldInteractable,
    loaded: impl Iterator<Item = (Vec3, &'a WorldInteractable)> + Clone,
) -> Option<String> {
    let page = object_page(content, session, chat, pos, action, loaded)?;
    let mut description = page.choices.first()?.0.clone();
    if !description
        .to_lowercase()
        .contains(&page.title.to_lowercase())
    {
        description.push_str(&format!("\n{}", page.title));
    }
    let extras = page.choices.len() - 1;
    if extras > 0 {
        description.push_str(&format!("   +{extras} more"));
    }
    Some(description)
}

fn object_page<'a>(
    content: &ContentDatabase,
    session: &GameSession,
    chat: &crate::chat::Chat,
    pos: Vec3,
    action: &WorldInteractable,
    loaded: impl Iterator<Item = (Vec3, &'a WorldInteractable)> + Clone,
) -> Option<TargetPage> {
    let (station, object) = content
        .world
        .objects
        .iter()
        .enumerate()
        .find(|(_, o)| o.id == action.object_id)?;
    let mut choices = Vec::new();
    for def in content.game.menu_actions(object, &action.interaction_id) {
        let mut selected = action.clone();
        selected.interaction_id.clone_from(&def.id);
        let title = &def.prompt;
        choices.push((title.clone(), Choice::Use(pos, selected.clone())));
        batch_choices(&mut choices, pos, selected, def, session);
    }
    if let Some((def, count)) =
        session
            .state
            .preferred_action(&content.game, object, &action.interaction_id)
        && let Some(i) = choices.iter().position(|(_, choice)| match choice {
            Choice::Use(_, a) => a.interaction_id == def.id && a.batch == (count > 1).into(),
            _ => false,
        })
    {
        choices[..=i].rotate_right(1);
    }
    stations::append(&mut choices, content, station, loaded);
    if let Some(primary) = object.interaction.as_deref() {
        let mut available = content.game.menu_actions(object, primary);
        if available.next().is_some_and(|def| def.repeatable())
            || available.next().is_some()
            || session.state.left_clicks.contains_key(&object.id)
        {
            choices.push((
                "Change left-click...".into(),
                Choice::EditLeftClick(station),
            ));
        }
    }
    if let Some(&skill) = content.game.station_skills(object, &session.state).first() {
        choices.push((
            "Training guide".into(),
            Choice::StationGuide(station, skill),
        ));
    }
    if !chat.members.is_empty() && object.interaction.is_some() {
        choices.push((
            "Share place with group".into(),
            Choice::Group(GroupAction::SharePlace {
                revision: chat.revision,
                object_id: object.id.clone(),
            }),
        ));
    }
    if let Some(text) = &object.examine {
        choices.push(("Examine".into(), Choice::Examine(text.clone())));
    }
    Some(TargetPage {
        title: object.name.clone(),
        choices,
    })
}

fn pickup_label(db: &ContentDatabase, item: &crate::protocol::GroundItem, compact: bool) -> String {
    let name = db
        .game
        .items
        .iter()
        .find(|def| def.id == item.item)
        .map_or(item.item.as_str(), |d| d.name.as_str());
    let quantity = format!("x{}", item.quantity);
    // Reserve room for the badge and quantity. Hover shows the full name.
    if compact && let Some((end, _)) = name.char_indices().nth(19 - quantity.len()) {
        return format!("Take {}… {quantity}", &name[..end]);
    }
    format!("Take {name} {quantity}")
}

fn map_pile_pages(
    db: &ContentDatabase,
    here: Vec2,
    piles: &[(f32, &crate::protocol::GroundItem)],
) -> Vec<TargetPage> {
    // Keep each Walk here and compass offset tied to one exact drop location.
    let mut spots: Vec<([f32; 2], Vec<_>)> = Vec::new();
    for &(_, pile) in piles {
        if let Some((_, stack)) = spots.iter_mut().find(|(pos, _)| *pos == pile.position) {
            stack.push(pile);
        } else {
            spots.push((pile.position, vec![pile]));
        }
    }
    let mut pages = Vec::new();
    for (pos, stack) in spots {
        let offset = stations::offset(Vec2::from(pos) - here);
        for (_, mut page) in ground_pages(&stack, |item| pickup_label(db, item, true)) {
            page.title = format!("On the ground  /  {offset}");
            page.choices.push(("Cancel".into(), Choice::Cancel));
            pages.push(page);
        }
    }
    pages
}

fn ground_pages(
    items: &[&crate::protocol::GroundItem],
    label: impl Fn(&crate::protocol::GroundItem) -> String,
) -> Vec<(f32, TargetPage)> {
    items
        .chunks(6)
        .map(|chunk| {
            let mut choices: Vec<_> = chunk
                .iter()
                .map(|i| (label(i), Choice::Take(i.id)))
                .collect();
            let [x, z] = chunk[0].position;
            choices.push(("Walk here".into(), Choice::Walk(Vec3::new(x, 0., z))));
            (
                -1.,
                TargetPage {
                    title: "On the ground".into(),
                    choices,
                },
            )
        })
        .collect()
}

fn sorted_pages(mut pages: Vec<(f32, TargetPage)>) -> Vec<TargetPage> {
    // Stable sort preserves the same tie-break as hover (objects, then players).
    pages.sort_by(|a, b| a.0.total_cmp(&b.0));
    pages
        .into_iter()
        .map(|(_, mut page)| {
            page.choices.push(("Cancel".into(), Choice::Cancel));
            page
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hearth_hint_counts_batch_submenu_guide_preferences_examine_and_group() {
        let db = ContentDatabase {
            game: ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        let hearth = WorldInteractable {
            object_id: "bend_fire".into(),
            interaction_id: "roast_rice".into(),
            name: "Bamboo Hearth".into(),
            radius: 1.14,
            stock_resource: None,
            batch: default(),
            pick_size: Vec3::ONE,
            extra_pick_boxes: vec![],
        };
        let mut session = GameSession::default();
        let mut chat = crate::chat::Chat::default();
        for (amount, extras) in [(1, 3), (2, 4), (10, 5), (0, 3)] {
            for item in ["sticky_rice", "bamboo"] {
                session.state.inventory.insert(item.into(), amount);
            }
            for grouped in [false, true] {
                chat.members.clear();
                if grouped {
                    chat.members.push((1, "Dao".into()));
                }
                let hint = object_hint(
                    &db,
                    &session,
                    &chat,
                    Vec3::ZERO,
                    &hearth,
                    std::iter::empty(),
                )
                .unwrap();
                assert_eq!(
                    hint,
                    format!(
                        "Roast khao lam\nBamboo Hearth   +{} more",
                        extras + usize::from(grouped)
                    )
                );
            }
        }
    }

    #[test]
    fn minimap_player_pages_respect_range_and_private_chat() {
        use crate::chart::local::PlayerRole::*;
        let chat = crate::chat::Chat::default();
        let mut network = crate::network::NetworkClient::default();
        let mut session = GameSession::default();
        session.actor = 8;
        for available in [vec![], vec![8], vec![17]] {
            network.traders = available.into_iter().collect();
            let page = map_player_page(17, "Dao", Visitor, Vec3::X, 1., &chat, &network, &session);
            assert!(
                !page
                    .choices
                    .iter()
                    .any(|(_, c)| matches!(c, Choice::Swap(_)))
            );
            assert!(
                page.choices
                    .iter()
                    .any(|(_, c)| matches!(c, Choice::Follow(Some(17))))
            );
        }
        network.traders = [8, 17].into_iter().collect();
        let make = |distance, role, session: &GameSession| {
            map_player_page(
                17,
                "Dao",
                role,
                Vec3::X * distance,
                distance,
                &chat,
                &network,
                session,
            )
            .choices
        };
        let near = make(6., Visitor, &session);
        assert!(
            near.iter()
                .any(|(_, c)| matches!(c, Choice::Swap(SwapAction::Invite { player_id: 17 })))
        );
        let mid = make(24., Visitor, &session);
        assert!(!mid.iter().any(|(_, c)| matches!(c, Choice::Swap(_))));
        assert!(
            mid.iter()
                .any(|(_, c)| matches!(c, Choice::Follow(Some(17))))
        );
        let far = make(25., Visitor, &session);
        assert!(matches!(
            &far[..],
            [(_, Choice::WalkToPlayer(17, _)), (_, Choice::Cancel)]
        ));
        assert!(
            make(25., Friend, &session)
                .iter()
                .any(|(_, c)| matches!(c, Choice::Message(17, _)))
        );
        session.state.private_chat_off = true;
        for distance in [3., 25.] {
            assert!(
                !make(distance, Friend, &session)
                    .iter()
                    .any(|(_, c)| matches!(
                        c,
                        Choice::Message(..) | Choice::Swap(_) | Choice::Group(_)
                    ))
            );
        }
    }

    #[test]
    fn identical_plot_names_preview_the_active_object_and_clear_on_close() {
        let mut app = App::new();
        let mut menu = Menu::default();
        let plots = ["paddy_-231_-640_0", "paddy_-231_-640_2"];
        let mut pages: Vec<_> = plots
            .iter()
            .map(|id| TargetPage {
                title: "Ripe Rice".into(),
                choices: vec![(
                    "Harvest ripe rice".into(),
                    Choice::Use(
                        Vec3::ZERO,
                        WorldInteractable {
                            object_id: (*id).into(),
                            interaction_id: "pick_rice".into(),
                            name: "Ripe Rice".into(),
                            radius: 0.,
                            stock_resource: None,
                            pick_size: Vec3::ONE,
                            extra_pick_boxes: vec![],
                            batch: default(),
                        },
                    ),
                )],
            })
            .collect();
        pages.push(map_player_page(
            17,
            "Dao",
            crate::chart::local::PlayerRole::Visitor,
            Vec3::X,
            1.,
            &default(),
            &default(),
            &default(),
        ));
        let mut commands = app.world_mut().commands();
        menu.open_targets(
            &mut commands,
            Vec2::new(1280., 720.),
            Vec2::new(800., 120.),
            pages,
        );
        assert_eq!(menu.site(), Some(plots[0]));
        let width = menu.width;
        assert!(width > MIN_WIDTH);
        assert_eq!(Menu::width(&menu.pages, 250.), 250.);
        menu.show_page(&mut commands, menu.turn(1).unwrap());
        assert_eq!(menu.site(), Some(plots[1]));
        assert_eq!(menu.player(), None);
        menu.show_page(&mut commands, menu.turn(1).unwrap());
        assert_eq!(menu.site(), None);
        assert_eq!(menu.player(), Some(17));
        assert_eq!(menu.width, width);
        menu.close(&mut commands);
        assert_eq!(menu.site(), None);
        assert_eq!(menu.player(), None);
        assert_eq!(stations::offset(Vec2::new(9.7, -2.34)), "10E 2N");
        assert_eq!(stations::offset(Vec2::new(9.7, 2.34)), "10E 2S");
        assert_eq!(stations::offset(Vec2::new(-1., 0.)), "1W");
        assert_eq!(stations::offset(Vec2::ZERO), "Here");
    }

    #[test]
    fn minimap_pickup_pages_keep_each_walk_and_pile_at_its_own_location() {
        let items: Vec<_> = (0..8)
            .map(|id| crate::protocol::GroundItem {
                id,
                public: id % 2 == 0,
                quantity: 1,
                item: "rice".into(),
                position: if id == 5 { [4., -2.] } else { [3., -2.] },
            })
            .collect();
        let hits: Vec<_> = items.iter().rev().map(|item| (1., item)).collect();
        let pages = map_pile_pages(&ContentDatabase::default(), Vec2::ZERO, &hits);
        assert_eq!(pages.len(), 3);
        let mut menu = Menu { pages, ..default() };
        for (page, id, x) in [(0, 7, 3.), (1, 0, 3.), (2, 5, 4.)] {
            menu.page = page;
            assert_eq!(menu.pile(), Some(id));
            let section = &menu.pages[page];
            assert!(section.title.ends_with(&format!("{x}E 2N")));
            assert!(
                matches!(section.choices.as_slice(), [.., (_, Choice::Walk(pos)), (_, Choice::Cancel)] if pos.x == x && pos.z == -2.)
            );
        }
    }

    #[test]
    fn piles_leave_underlying_targets_reachable_in_both_directions() {
        let items: Vec<_> = (0..7)
            .map(|id| crate::protocol::GroundItem {
                id,
                item: "rice".into(),
                quantity: 1,
                position: [id as f32, 2.],
                public: true,
            })
            .collect();
        let mut pages = ground_pages(&items.iter().collect::<Vec<_>>(), |_| "Take rice".into());
        for (depth, title) in [(3., "Hearth"), (2., "Mali")] {
            pages.push((
                depth,
                TargetPage {
                    title: title.into(),
                    choices: vec![],
                },
            ));
        }
        let mut menu = Menu {
            pages: sorted_pages(pages),
            ..default()
        };
        assert_eq!(
            menu.pages
                .iter()
                .map(|p| p.title.as_str())
                .collect::<Vec<_>>(),
            ["On the ground", "On the ground", "Mali", "Hearth"]
        );
        assert!(
            menu.pages
                .iter()
                .all(|p| matches!(p.choices.last().unwrap().1, Choice::Cancel))
        );
        assert!(matches!(menu.pages[0].choices[0].1, Choice::Take(0)));
        assert!(matches!(menu.pages[1].choices[0].1, Choice::Take(6)));
        assert!(matches!(menu.pages[1].choices[1].1, Choice::Walk(pos) if pos.x == 6.));
        assert_eq!(menu.turn(0), None);
        assert_eq!(menu.turn(1), Some(1));
        assert_eq!(menu.turn(-1), Some(3));
        menu.page = 3;
        assert_eq!(menu.turn(1), Some(0));
        menu.pages.clear();
        assert_eq!(menu.turn(1), None);
    }

    #[test]
    fn pickup_rows_follow_the_original_pile_even_after_an_identical_drop() {
        let mut app = App::new();
        app.init_resource::<ContentDatabase>()
            .init_resource::<GameSession>()
            .init_resource::<crate::chat::Chat>()
            .init_resource::<crate::network::NetworkClient>()
            .add_systems(Update, refresh_actions);
        let item = crate::protocol::GroundItem {
            id: 7,
            item: "Longhand กระบอกข้าวหลาม".into(),
            quantity: u32::MAX,
            position: [1., 2.],
            public: false,
        };
        let short = pickup_label(app.world().resource::<ContentDatabase>(), &item, true);
        assert!(short.ends_with("… x4294967295"));
        let row = app.world_mut().spawn(Choice::Take(item.id)).id();
        let badge = app
            .world_mut()
            .spawn((ChildOf(row), ActionBadge::default(), label("", 13., GOLD)))
            .id();
        for (id, public, expected) in [
            (7, false, "Private"),
            (7, true, "Public"),
            (8, false, "Gone"),
        ] {
            app.world_mut()
                .resource_mut::<crate::network::NetworkClient>()
                .ground = vec![crate::protocol::GroundItem {
                id,
                public,
                ..item.clone()
            }];
            app.update();
            assert_eq!(app.world().get::<Text>(badge).unwrap().0, expected);
        }
    }

    #[test]
    fn open_menu_tracks_another_players_action_then_restores_the_requirement() {
        let mut app = App::new();
        app.insert_resource(ContentDatabase {
            game: ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
            ..default()
        })
        .init_resource::<GameSession>()
        .init_resource::<crate::chat::Chat>()
        .init_resource::<crate::network::NetworkClient>()
        .add_systems(Update, refresh_actions);
        let row = app
            .world_mut()
            .spawn(Choice::Use(
                Vec3::ZERO,
                WorldInteractable {
                    object_id: "stall_04".into(),
                    interaction_id: "lift_river_silk_stall".into(),
                    name: "Indigo Textiles".into(),
                    pick_size: Vec3::ONE,
                    extra_pick_boxes: vec![],
                    radius: 0.,
                    batch: default(),
                    stock_resource: Some("stall_stock".into()),
                },
            ))
            .id();
        let badge = app
            .world_mut()
            .spawn((ChildOf(row), ActionBadge::default(), label("", 13., GOLD)))
            .id();
        let check = |app: &mut App, expected: &str| {
            app.update();
            assert_eq!(app.world().get::<Text>(badge).unwrap().0, expected);
        };
        check(&mut app, "Need Thieving 10");
        app.world_mut()
            .resource_mut::<GameSession>()
            .work
            .push(crate::protocol::Work {
                work_ms: None,
                object_id: "stall_04".into(),
                interaction_id: "lift_raw_silk_stall".into(),
                owner: Some(42),
                remaining: 1.,
                gathering: None,
                bout: None,
            });
        check(&mut app, "In use");
        {
            let mut session = app.world_mut().resource_mut::<GameSession>();
            session.work[0].owner = None;
            session.work[0].remaining = 8.8;
        }
        check(&mut app, "Unavailable");
        app.world_mut().resource_mut::<GameSession>().work[0].remaining = 0.2;
        check(&mut app, "Unavailable");
        app.world_mut().resource_mut::<GameSession>().work.clear();
        check(&mut app, "Need Thieving 10");
        app.world_mut()
            .resource_mut::<GameSession>()
            .state
            .skill_xp
            .insert("streetwise".into(), 1200);
        check(&mut app, "Thieving 10");
    }

    #[test]
    fn lift_net_picks_mesh_and_handle_but_not_the_ground_below_the_lever() {
        let defs: Vec<crate::content::PrefabDefinition> =
            ron::from_str(include_str!("../assets/definitions/prefabs.ron")).unwrap();
        let net = defs.iter().find(|p| p.id == "mill-net").unwrap();
        let pose = GlobalTransform::from(
            Transform::from_xyz(3., 0., -1.).with_rotation(Quat::from_rotation_y(0.8)),
        );
        let pick = |x, y| {
            let ray = Ray3d::new(
                pose.transform_point(Vec3::new(x, y, 4.)),
                Dir3::new(pose.rotation() * Vec3::NEG_Z).unwrap(),
            );
            station_hit(
                &ray,
                &pose,
                net.pick_size.unwrap().into(),
                &net.extra_pick_boxes,
            )
        };
        assert!(pick(2.42, 0.31).is_some());
        assert!(pick(-1.55, 1.01).is_some());
        assert!(pick(-1.55, 0.3).is_none());
        assert!(pick(2.8, 0.35).is_none());
        assert!(pick(0., 2.4).is_some());
    }

    #[test]
    fn picking_respects_rotation_and_rejects_misses_and_objects_behind_camera() {
        let size = Vec3::new(4., 2., 1.);
        let ray = Ray3d::new(Vec3::new(1.5, 1., 5.), Dir3::NEG_Z);
        assert_eq!(
            hit_distance(&ray, &GlobalTransform::IDENTITY, size),
            Some(4.5)
        );
        let rotated = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(
            std::f32::consts::FRAC_PI_2,
        )));
        assert_eq!(hit_distance(&ray, &rotated, size), None);
        let away = Ray3d::new(ray.origin, Dir3::Z);
        assert_eq!(hit_distance(&away, &GlobalTransform::IDENTITY, size), None);
    }
}
