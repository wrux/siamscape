mod unlocks;
use super::journal::Source;
use super::*;
use crate::{
    actions::{LEVEL_XP, MAX_LEVEL},
    content::GameAction,
};
use bevy::ui::FocusPolicy;

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum GuideTab {
    #[default]
    Training,
    Levels(usize),
    Unlocks(usize),
}

#[derive(Resource, Default)]
pub(crate) struct Guide {
    selected: Option<usize>,
    goal: Option<Goal>,
    tab: GuideTab,
    training_page: usize,
    station: Option<usize>,
    origin: Vec2,
    overlay: Option<(Entity, View)>,
    // Inventory and shared resource availability may change while the guide is open.
    shown_sources: Vec<(Source, Option<usize>)>,
    shown_pack: std::collections::HashMap<String, u32>,
}
impl Guide {
    pub(crate) fn has_goal(&self) -> bool {
        self.goal.is_some()
    }

    pub(crate) fn inspect_skill(&mut self, skill: usize, tab: GuideTab, origin: Vec2) {
        self.selected = Some(skill);
        self.station = None;
        self.origin = origin;
        self.tab = tab;
        self.training_page = 0;
    }

    pub(crate) fn set_goal(
        &mut self,
        skill: usize,
        level: Option<u8>,
        db: &ContentDatabase,
        session: &GameSession,
        network: &NetworkClient,
    ) {
        let Some(level) = level else {
            if self.goal.is_some_and(|g| g.skill == skill) {
                network.set_goal(None, 0);
                self.goal = None;
            }
            return;
        };
        let id = &db.game.skills[skill].id;
        let xp = session.state.skill_xp.get(id).copied().unwrap_or_default();
        if (2..=MAX_LEVEL).contains(&level) && xp < LEVEL_XP[level as usize - 1] {
            network.set_goal(Some(id.clone()), level);
            self.goal = Some(Goal {
                skill,
                level,
                start: xp,
            });
        }
    }

    fn options(
        &self,
        i: usize,
        db: &ContentDatabase,
        session: &GameSession,
        unread: Option<usize>,
    ) -> Vec<(String, crate::pointer::Choice)> {
        use crate::{pointer::Choice, protocol::XpSource};
        let skill = &db.game.skills[i];
        let xp = session
            .state
            .skill_xp
            .get(&skill.id)
            .copied()
            .unwrap_or_default();
        let (level, left) = level_progress(xp);
        let mut choices = vec![(
            "View guide".into(),
            Choice::SkillGuide(i, GuideTab::Training),
        )];
        let entries = db.game.unlocks(&skill.id);
        if !entries.is_empty() {
            let next = unread
                .or_else(|| entries.iter().position(|u| u.level() > level))
                .unwrap_or(0);
            choices.push((
                if unread.is_some() {
                    "View new unlocks"
                } else {
                    "View unlocks"
                }
                .into(),
                Choice::SkillGuide(
                    i,
                    GuideTab::Unlocks(next / unlocks::page_size(entries.len())),
                ),
            ));
        }
        choices.push((
            "View XP table".into(),
            Choice::SkillGuide(i, GuideTab::Levels((level as usize - 1) / PER_PAGE)),
        ));
        if let Some(goal) = self.goal.filter(|g| g.skill == i) {
            choices.push((
                format!("Clear level {} goal", goal.level),
                Choice::SkillGoal(i, None),
            ));
        }
        if left.is_some()
            && !self
                .goal
                .is_some_and(|g| g.skill == i && g.level == level + 1)
        {
            let verb = if self.goal.is_some() {
                "Replace goal with"
            } else {
                "Set goal for"
            };
            choices.push((
                format!("{verb} level {}", level + 1),
                Choice::SkillGoal(i, Some(level + 1)),
            ));
        }
        let mut hud = session.state.xp_hud.clone();
        let source = XpSource::Skill(skill.id.clone());
        let hide = hud.visible && hud.source == source;
        hud.visible = !hide;
        hud.source = source;
        choices.push((
            (if hide { "Hide XP counter" } else { "Track XP" }).into(),
            Choice::Xp(hud),
        ));
        choices.push(("Cancel".into(), Choice::Cancel));
        choices
    }

    pub(crate) fn inspect_station(&mut self, station: usize, skill: usize, origin: Vec2) {
        self.selected = Some(skill);
        self.station = Some(station);
        self.origin = origin;
        self.tab = GuideTab::Training;
        self.training_page = 0;
    }

    pub fn open(&self) -> bool {
        self.selected.is_some()
    }
}
#[derive(Clone, Copy, PartialEq)]
struct View {
    new_rows: u8,
    unread: Option<usize>,
    skill: usize,
    xp: u64,
    dialog: bool,
    goal: Option<Goal>,
    tab: GuideTab,
    training_page: usize,
    station: Option<usize>,
    origin: Vec2,
}

#[derive(Component, Clone, Copy)]
pub(super) enum Control {
    Close,
    Goal(u8),
    ClearGoal,
    Training(usize),
    Turn(isize, usize),
    StationSkill(usize),
    AllMethods,
    Levels(usize),
    Unlocks(usize),
    Open(Page),
    Walk(Source),
    Map(Source),
}

const EDGE: Color = Color::srgb(0.74, 0.53, 0.25);
const DARK: Color = Color::srgb(0.105, 0.062, 0.046);
const GREEN: Color = Color::srgb(0.66, 0.86, 0.42);
const ACTIVITIES_PER_PAGE: usize = 3;
const PER_PAGE: usize = 18;

pub(super) fn number(xp: u64) -> String {
    let mut s = xp.to_string();
    for i in (1..s.len()).rev().skip(2).step_by(3) {
        s.insert(i, ',');
    }
    s
}

pub(super) fn percent_complete(xp: u64) -> f32 {
    let (level, Some(left)) = level_progress(xp) else {
        return 100.;
    };
    let start = LEVEL_XP[level as usize - 1];
    ((xp - start) * 1000 / (xp + left - start)) as f32 / 10.
}
pub(super) fn progress(xp: u64) -> (String, f32) {
    let (level, left) = level_progress(xp);
    let Some(left) = left else {
        return ("Maximum level reached".into(), 100.);
    };
    let percent = percent_complete(xp);
    (
        format!(
            "{} XP to level {}   ({:.1}%)",
            number(left),
            level + 1,
            percent
        ),
        percent,
    )
}
fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(10),
        ..default()
    }
}
fn button(p: &mut ChildSpawnerCommands, text: &str, control: Control, active: bool) {
    p.spawn((
        control,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(11), px(7)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BorderColor::all(if active { GOLD } else { EDGE }),
        BackgroundColor(INK),
        children![label(text, 17., if active { GOLD } else { CREAM })],
    ));
}

struct Activity {
    title: String,
    info: String,
    xp: u64,
    level: u8,
    source: Source,
}

fn nearest_station(db: &ContentDatabase, origin: Vec2, method: usize) -> Option<usize> {
    let def = &db.game.interactions[method];
    db.world
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| db.game.offers(o, &def.id, |_| true))
        .min_by(|(_, a), (_, b)| {
            let distance = |p: [f32; 3]| Vec3::from_array(p).xz().distance_squared(origin);
            distance(a.position).total_cmp(&distance(b.position))
        })
        .map(|(i, _)| i)
}

fn append_materials(
    info: &mut String,
    db: &ContentDatabase,
    session: &GameSession,
    actions: &[GameAction],
) {
    let mut seen = Vec::new();
    let mut costs = Vec::new();
    let mut products = Vec::new();
    for action in actions {
        let (id, amount) = match action {
            GameAction::ConsumeItem { item_id, .. } if !seen.contains(&item_id) => {
                seen.push(item_id);
                (item_id, None)
            }
            GameAction::GiveItem { item_id, amount } => (item_id, Some(amount)),
            _ => continue,
        };
        let name = db
            .game
            .items
            .iter()
            .find(|v| v.id == *id)
            .map_or(id.as_str(), |v| v.name.as_str());
        if let Some(count) = amount {
            products.push(format!("{count} x {name}"));
        } else {
            let have = session.state.inventory.get(id).copied().unwrap_or_default();
            let need = crate::content::item_cost(actions, id);
            costs.push(format!("{have}/{need} {name}"));
        }
    }
    if !costs.is_empty() {
        info.push_str(&format!("\nPack  {}", costs.join(", ")));
    }
    if !products.is_empty() {
        info.push_str(&format!("\nGives {}", products.join(", ")));
    }
}

fn activities(
    db: &ContentDatabase,
    id: &str,
    origin: Vec2,
    session: &GameSession,
    station: Option<usize>,
) -> Vec<Activity> {
    let mut entries = Vec::new();
    for (method, def) in db.game.interactions.iter().enumerate() {
        let object = if let Some(i) = station {
            let obj = &db.world.objects[i];
            if obj.interaction.as_ref() != Some(&def.id) && !obj.alternatives.contains(&def.id) {
                continue;
            }
            i
        } else {
            let Some(i) = nearest_station(db, origin, method) else {
                continue;
            };
            i
        };
        let training = Source::Training(object, method);
        let Some(stop) = training.stop(db, session, None) else {
            continue;
        };
        let obj = &db.world.objects[stop.chosen];
        let [x, _, z] = obj.position;
        let area = db
            .world
            .districts
            .iter()
            .find(|d| {
                let [a, b, c, e] = d.bounds;
                (a..=c).contains(&x) && (b..=e).contains(&z)
            })
            .map_or(db.world.name.as_str(), |d| &d.name);
        let mut sources = vec![(&def.actions, None)];
        while let Some((actions, quest)) = sources.pop() {
            for action in actions {
                match action {
                    GameAction::AdvanceQuest {
                        on_advance,
                        quest_id,
                        ..
                    } if station.is_none() => sources.push((on_advance, Some(quest_id))),
                    GameAction::GrantExperience { .. }
                    | GameAction::GrantStyleExperience { .. } => {
                        let Some((reward, style)) = crate::guidance::training_reward(
                            &db.game,
                            &session.state,
                            action,
                            def.bout.is_some(),
                            id,
                        ) else {
                            continue;
                        };
                        let mut info = if stop.action != method {
                            format!("First  /  {}  /  {}", obj.name, area)
                        } else {
                            format!("{}  /  {}", obj.name, area)
                        };
                        if obj.alternatives.contains(&def.id) {
                            info = format!("Right-click {} / {}", obj.name, area);
                        }
                        if def.bout.is_some() {
                            if id == "sak_yant" {
                                info.push_str(&format!(
                                    "  /  Win with autocast [{}]",
                                    Page::Spells.digit(&session.state.tab_hud)
                                ));
                            } else {
                                info.push_str("  /  Win bout");
                            }
                        }
                        if let Some(style) = style {
                            info.push_str(&format!("  /  {style}"));
                        }
                        if station.is_some() || def.mastery.is_some() {
                            if let Some(gate) = &def.requires_active {
                                info.push_str(&format!("\n{}", gate.message));
                            }
                            if def.duration_ms > 0 && def.bout.is_none() {
                                info.push_str(&format!(
                                    "\n{:.2}s work",
                                    db.game.work_ms(&session.state, def) as f32 / 1000.
                                ));
                            }
                        }
                        if let Some(id) = &def.tool
                            && let Some(tool) = db.game.items.iter().find(|it| it.id == *id)
                        {
                            let packed = db.game.packed_tool(&session.state, id);
                            let tool = packed.unwrap_or(tool);
                            let status = if packed.is_some() {
                                "packed"
                            } else if session.state.storage.contains_key(id) {
                                "in chest"
                            } else if tool.loan {
                                "right-click to borrow"
                            } else {
                                "required"
                            };
                            info.push_str(&format!("\n{} ({status})", tool.name));
                        }
                        append_materials(&mut info, db, session, actions);
                        let mut unlock = def.requirement.as_ref().map_or(1, |(_, level)| *level);
                        let (title, source) = if let Some((i, q)) = db
                            .game
                            .quests
                            .iter()
                            .enumerate()
                            .find(|(_, q)| quest == Some(&q.id))
                        {
                            // The finish pays XP, but the start controls admission.
                            if let Some(limit) = q.time_limit_ms {
                                if let Some((_, level)) =
                                    db.game.interactions.iter().find_map(|start| {
                                        let gate = start.requirement.as_ref()?;
                                        (gate.0 == id && start.actions.iter().any(|a| matches!(a,
                                        GameAction::StartQuest { quest_id } if quest_id == &q.id
                                    ))).then_some(gate)
                                    })
                                {
                                    unlock = unlock.max(*level);
                                }
                                if let Some(next) = Source::Quest(i).object(db, &session.state) {
                                    info = format!(
                                        "{}  /  {}  /  {}s limit",
                                        db.world.objects[next].name,
                                        area,
                                        limit / 1000
                                    );
                                }
                            }
                            let kind = if q.repeatable { "Repeat" } else { "Quest" };
                            (format!("{kind}  /  {}", q.name), Source::Quest(i))
                        } else {
                            (def.prompt.clone(), training)
                        };
                        entries.push(Activity {
                            title,
                            info,
                            xp: reward,
                            level: unlock,
                            source,
                        });
                    }
                    _ => {}
                }
            }
        }
    }
    entries.sort_by_key(|v| (v.level, v.xp));
    entries
}
fn draw(
    p: &mut ChildSpawnerCommands,
    view: View,
    db: &ContentDatabase,
    assets: &AssetServer,
    session: &GameSession,
    shown_sources: &mut Vec<(Source, Option<usize>)>,
) {
    let skill = &db.game.skills[view.skill];
    let (level, remaining) = level_progress(view.xp);
    let (caption, percent) = progress(view.xp);
    p.spawn(row()).with_children(|h| {
        let size = if view.dialog { 42. } else { 30. };
        h.spawn((
            ImageNode::new(
                assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into())),
            ),
            Node {
                width: px(size),
                height: px(size),
                ..default()
            },
        ));
        if view.dialog {
            h.spawn(lettering(
                assets,
                &format!("{} guide", skill.name),
                27.,
                GOLD,
                true,
            ));
        } else {
            h.spawn(lettering(assets, &skill.name, 22., GOLD, true));
        }
        h.spawn(lettering(
            assets,
            &format!("Level {level}"),
            18.,
            CREAM,
            true,
        ));
        if view.dialog {
            button(h, "X", Control::Close, false);
        }
    });
    p.spawn((
        row(),
        children![
            lettering(
                assets,
                &format!("XP   {}", number(view.xp)),
                17.,
                CREAM,
                false
            ),
            lettering(
                assets,
                &remaining.map_or(String::new(), |n| format!("Next   {}", number(view.xp + n))),
                17.,
                CREAM,
                false
            )
        ],
    ));
    p.spawn((
        Node {
            height: px(10),
            ..default()
        },
        BackgroundColor(Color::srgb(0.37, 0.13, 0.09)),
        children![(
            Node {
                width: Val::Percent(percent),
                ..default()
            },
            BackgroundColor(Color::srgb(0.41, 0.82, 0.67))
        )],
    ));
    p.spawn(lettering(assets, &caption, 17., GREEN, true));
    let entries = db.game.unlocks(&skill.id);
    let next = entries.iter().position(|u| u.level() > level);
    if !view.dialog {
        p.spawn((
            xp_panel::SessionRate::new(Some(view.skill), remaining),
            lettering(assets, "", 16., Color::srgb(0.47, 0.92, 0.85), true),
        ));
        if let Some(i) = next {
            let first = entries[i];
            let more = entries[i + 1..]
                .iter()
                .take_while(|u| u.level() == first.level())
                .count();
            let extra = if more > 0 {
                format!(" +{more}")
            } else {
                String::new()
            };
            p.spawn(lettering(
                assets,
                &format!("Lv {}   {}{extra}", first.level(), first.name()),
                16.,
                GOLD,
                true,
            ));
        }
        p.spawn(lettering(
            assets,
            if view.unread.is_some() {
                "Click to see new unlocks"
            } else {
                "Click for guide   /   Right-click for options"
            },
            14.,
            CREAM,
            false,
        ));
        return;
    }
    let goal = view.goal.filter(|g| g.skill == view.skill);
    let page_size = if view.station.is_some() {
        2
    } else {
        ACTIVITIES_PER_PAGE
    };
    let methods = if view.tab == GuideTab::Training {
        activities(db, &skill.id, view.origin, session, view.station)
    } else {
        Vec::new()
    };
    p.spawn(row()).with_children(|tabs| {
        button(
            tabs,
            "Training",
            Control::Training(view.training_page),
            view.tab == GuideTab::Training,
        );
        if !entries.is_empty() {
            button(
                tabs,
                "Unlocks",
                Control::Unlocks(
                    view.unread.or(next).unwrap_or(0) / unlocks::page_size(entries.len()),
                ),
                matches!(view.tab, GuideTab::Unlocks(_)),
            );
        }
        button(
            tabs,
            "XP table",
            Control::Levels((level as usize - 1) / PER_PAGE),
            matches!(view.tab, GuideTab::Levels(_)),
        );
        let (page, count) = match view.tab {
            GuideTab::Levels(page) => (page, LEVEL_XP.len().div_ceil(PER_PAGE)),
            GuideTab::Unlocks(page) => (
                page,
                entries.len().div_ceil(unlocks::page_size(entries.len())),
            ),
            GuideTab::Training => (view.training_page, methods.len().div_ceil(page_size)),
        };
        if page > 0 {
            button(tabs, "< Back", Control::Turn(-1, page - 1), false);
        }
        if page + 1 < count {
            button(tabs, "Next >", Control::Turn(1, page + 1), false);
        }
    });
    if let Some(goal) = goal {
        p.spawn(row()).with_children(|r| {
            r.spawn(label(
                &format!("Goal   Lv {}    /    {}", goal.level, goal.caption(view.xp)),
                16.,
                GREEN,
            ));
            button(r, "Clear goal", Control::ClearGoal, false);
        });
    }
    if let GuideTab::Unlocks(page) = view.tab {
        unlocks::draw(p, view, db, assets, &entries, page);
    } else if let GuideTab::Levels(page) = view.tab {
        let start = page * PER_PAGE;
        p.spawn(label(
            &format!(
                "Levels {} to {}    /    Total XP    /    Click a future level to set a goal",
                start + 1,
                (start + PER_PAGE).min(MAX_LEVEL as usize)
            ),
            16.,
            GOLD,
        ));
        p.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            column_gap: px(6),
            ..default()
        })
        .with_children(|grid| {
            for (i, &xp) in LEVEL_XP.iter().enumerate().skip(start).take(PER_PAGE) {
                let selected = goal.is_some_and(|g| g.level as usize == i + 1);
                let tint = if selected || i + 1 == level as usize {
                    GOLD
                } else if xp <= view.xp {
                    GREEN
                } else {
                    CREAM
                };
                let mut cell = grid.spawn((
                    Node {
                        width: px(176),
                        padding: UiRect::axes(px(10), px(6)),
                        ..row()
                    },
                    BackgroundColor(INK),
                    children![
                        label(
                            &if selected {
                                format!("Goal {}", i + 1)
                            } else {
                                (i + 1).to_string()
                            },
                            16.,
                            tint
                        ),
                        label(&number(xp), 16., tint)
                    ],
                ));
                if xp > view.xp {
                    cell.insert((
                        Control::Goal((i + 1) as u8),
                        RelativeCursorPosition::default(),
                    ));
                }
            }
        });
    } else {
        if let Some(i) = view.station {
            let object = &db.world.objects[i];
            p.spawn(row()).with_children(|r| {
                r.spawn(lettering(assets, &object.name, 21., GOLD, true));
                button(r, "All methods", Control::AllMethods, false);
            });
            let skills = db.game.station_skills(object, &session.state);
            if skills.len() > 1 {
                p.spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(6),
                    row_gap: px(4),
                    ..default()
                })
                .with_children(|r| {
                    for index in skills {
                        button(
                            r,
                            &db.game.skills[index].name,
                            Control::StationSkill(index),
                            index == view.skill,
                        );
                    }
                });
            }
        } else {
            p.spawn(label(&skill.hint, 17., GOLD));
        }
        for Activity {
            title: action,
            info: where_to,
            xp,
            level: required,
            source,
        } in methods
            .into_iter()
            .skip(view.training_page * page_size)
            .take(page_size)
        {
            let other_skill = match source {
                Source::Training(_, method) => db.game.interactions[method]
                    .requirement
                    .as_ref()
                    .and_then(|(id, _)| {
                        db.game
                            .skills
                            .iter()
                            .find(|s| &s.id == id && s.id != skill.id)
                    }),
                _ => None,
            };
            let locked = required
                > other_skill.map_or(level, |s| {
                    level_progress(
                        session
                            .state
                            .skill_xp
                            .get(&s.id)
                            .copied()
                            .unwrap_or_default(),
                    )
                    .0
                });
            let destination = source.stop(db, session, None).map(|stop| stop.chosen);
            shown_sources.push((source, destination));
            let where_to = match source {
                Source::Quest(_) => destination.map_or_else(
                    || "Quest complete".into(),
                    |i| format!("Next stop  /  {}", db.world.objects[i].name),
                ),
                Source::Training(_, _) | Source::Recipe(..) => where_to,
            };
            let title = match other_skill {
                Some(s) => format!("{} {required}    {action}", s.name),
                None => format!("Lv {required}    {action}"),
            };
            p.spawn((
                Node {
                    padding: UiRect::all(px(10)),
                    ..row()
                },
                BackgroundColor(INK),
            ))
            .with_children(|line| {
                line.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        ..default()
                    },
                    children![
                        label(
                            &title,
                            18.,
                            if locked {
                                Color::srgb(1., 0.55, 0.38)
                            } else {
                                CREAM
                            }
                        ),
                        label(&where_to, 15., GOLD)
                    ],
                ));
                line.spawn((Node {
                    flex_shrink: 0.,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(5),
                    ..default()
                },))
                    .with_children(|p| {
                        let xp_label = if destination.is_some() {
                            if let Some(goal) = goal
                                && match source {
                                    Source::Training(..) | Source::Recipe(..) => true,
                                    Source::Quest(i) => db.game.quests[i].repeatable,
                                }
                                && !locked
                                && xp > 0
                                && view.xp < goal.target()
                            {
                                let count = (goal.target() - view.xp).div_ceil(xp);
                                let noun = match (source, count) {
                                    (Source::Quest(_), 1) => "run",
                                    (Source::Quest(_), _) => "runs",
                                    (_, 1) => "action",
                                    _ => "actions",
                                };
                                format!("+{} XP   /   {} {noun}", number(xp), number(count))
                            } else {
                                format!("+{} XP", number(xp))
                            }
                        } else {
                            format!("{} XP earned", number(xp))
                        };
                        p.spawn(label(&xp_label, 16., if locked { GOLD } else { GREEN }));
                        if destination.is_some() {
                            p.spawn(Node {
                                column_gap: px(5),
                                ..default()
                            })
                            .with_children(|buttons| {
                                if let Some(recipe) = source.recipe(db) {
                                    button(buttons, "Supplies", Control::Map(recipe), false);
                                }
                                button(buttons, "Map", Control::Map(source), false);
                                button(buttons, "Walk", Control::Walk(source), false);
                            });
                        }
                    });
            });
        }
    }
}

pub(super) fn update(
    mut commands: Commands,
    (mut guide, wheel): (ResMut<Guide>, Res<wheel::Wheel>),
    mut gains: ResMut<gains::Tracking>,
    mut menu: ResMut<crate::pointer::Menu>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut page: ResMut<Page>,
    db: Res<ContentDatabase>,
    (mut session, player, mut target, mut pending, residents, mut tracking, atlas, network): (
        ResMut<GameSession>,
        Query<&Transform, With<Player>>,
        ResMut<crate::game::MoveTarget>,
        ResMut<crate::game::PendingInteraction>,
        Query<(&crate::world::WorldInteractable, &Transform), With<crate::navigation::Patrol>>,
        ResMut<Tracking>,
        Single<Entity, With<wayfinding::Atlas>>,
        Res<crate::network::NetworkClient>,
    ),
    assets: Res<AssetServer>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    tiles: Query<(&SkillTile, &RelativeCursorPosition)>,
    mut controls: Query<(&Control, &RelativeCursorPosition, &mut BackgroundColor)>,
    mut nodes: Query<&mut Node>,
) {
    if network.connected {
        let saved = session
            .state
            .training_goal
            .as_ref()
            .and_then(|(id, level, start)| {
                if !(2..=MAX_LEVEL).contains(level) || *start >= LEVEL_XP[*level as usize - 1] {
                    return None;
                }
                let skill = db.game.skills.iter().position(|s| s.id == *id)?;
                Some(Goal {
                    skill,
                    level: *level,
                    start: *start,
                })
            });
        if saved != guide.goal {
            guide.goal = saved;
        }
    }
    let pos = feedback.position(&window).map(|v| v / scale.0);
    let over = (*page == Page::Skills && !menu.consumed && menu.root.is_none() && pos.is_some())
        .then(|| {
            tiles
                .iter()
                .find(|(_, c)| c.cursor_over())
                .map(|(t, _)| t.0)
        })
        .flatten();
    let click = mouse.just_pressed(MouseButton::Left);
    if guide.open() {
        if keys.just_pressed(KeyCode::Escape) {
            guide.selected = None;
        }
        for (control, cursor, mut color) in &mut controls {
            color.set_if_neq(BackgroundColor(if cursor.cursor_over() {
                Color::srgb(0.54, 0.23, 0.1)
            } else {
                INK
            }));
            let hovered = cursor.cursor_over();
            if hovered {
                feedback.interactive = true;
            }
            let turn = matches!(*control, Control::Turn(dir, _) if dir == wheel.guide);
            if (hovered && click) || turn {
                match *control {
                    Control::Turn(_, page) => match guide.tab {
                        GuideTab::Levels(_) => guide.tab = GuideTab::Levels(page),
                        GuideTab::Unlocks(_) => guide.tab = GuideTab::Unlocks(page),
                        GuideTab::Training => guide.training_page = page,
                    },
                    Control::Map(source) => {
                        tracking.source = Some(source);
                        tracking.station = None;
                        tracking.withdrawal = None;
                        nodes.get_mut(*atlas).unwrap().display = Display::Flex;
                        guide.selected = None;
                    }
                    Control::Walk(source) => {
                        let Some(stop) = source.stop(&db, &session, None) else {
                            continue;
                        };
                        let obj = &db.world.objects[stop.chosen];
                        let position = residents
                            .iter()
                            .find(|(npc, _)| npc.object_id == obj.id)
                            .map_or(Vec3::from_array(obj.position), |(_, t)| t.translation);
                        let Ok(here) = player.single() else { continue };
                        target.visit(
                            &db.world,
                            here.translation.xz(),
                            position.xz(),
                            obj.patrol.as_ref().map(|_| obj.id.as_str()),
                        );
                        target.station = Some(stop);
                        pending.0 = None;
                        guide.selected = None;
                    }
                    Control::Close => guide.selected = None,
                    Control::ClearGoal | Control::Goal(_) => {
                        if let Some(skill) = guide.selected {
                            let level = if let Control::Goal(level) = *control {
                                guide.tab = GuideTab::Training;
                                Some(level)
                            } else {
                                None
                            };
                            guide.set_goal(skill, level, &db, &session, &network);
                        }
                    }
                    Control::StationSkill(index) => {
                        guide.selected = Some(index);
                        guide.training_page = 0;
                    }
                    Control::AllMethods => {
                        guide.station = None;
                        guide.training_page = 0;
                    }
                    Control::Training(page) => {
                        guide.tab = GuideTab::Training;
                        guide.training_page = page;
                    }
                    Control::Levels(i) => guide.tab = GuideTab::Levels(i),
                    Control::Unlocks(i) => guide.tab = GuideTab::Unlocks(i),
                    Control::Open(panel) => {
                        *page = panel;
                        guide.selected = None;
                    }
                }
            }
        }
    } else if let Some(i) = over {
        feedback.interactive = true;
        if click {
            guide.inspect_skill(
                i,
                gains.0.first_unread(i).map_or(GuideTab::Training, |index| {
                    let count = db.game.unlocks(&db.game.skills[i].id).len();
                    GuideTab::Unlocks(index / unlocks::page_size(count))
                }),
                player.single().map_or(Vec2::ZERO, |t| t.translation.xz()),
            );
        } else if mouse.just_pressed(MouseButton::Right)
            && let Some(point) = pos
        {
            let skill = &db.game.skills[i];
            menu.open(
                &mut commands,
                window.size() / scale.0,
                point,
                &skill.name,
                guide.options(i, &db, &session, gains.0.first_unread(i)),
            );
            menu.consumed = true;
        }
    }
    let over = over.filter(|_| menu.root.is_none());
    let mut view = guide.selected.or(over).map(|i| View {
        new_rows: 0,
        unread: gains.0.first_unread(i),
        skill: i,
        xp: session
            .state
            .skill_xp
            .get(&db.game.skills[i].id)
            .copied()
            .unwrap_or_default(),
        dialog: guide.open(),
        goal: guide.goal,
        tab: guide.tab,
        training_page: guide.training_page,
        station: guide.station,
        origin: guide.origin,
    });
    // Retain the labels until the player leaves this page, even on a redraw.
    if let Some(current) = &mut view
        && current.dialog
        && let GuideTab::Unlocks(page) = current.tab
    {
        if let Some((_, old)) = guide.overlay
            && old.dialog
            && old.skill == current.skill
            && old.tab == current.tab
        {
            current.new_rows = old.new_rows;
        }
        if current.unread.is_some() {
            let size = unlocks::page_size(db.game.unlocks(&db.game.skills[current.skill].id).len());
            let (rows, keys) = gains.0.read_page(current.skill, page * size, size);
            if rows != 0 {
                current.new_rows |= rows;
                network.read_unlocks(&mut session.state, keys);
            }
            current.unread = gains.0.first_unread(current.skill);
        }
    }
    let locate = |node: &mut Node| {
        if let Some(point) = pos {
            node.left = px((point.x - 344.).max(0.));
            node.top = px((point.y - 64.).clamp(0., (window.height() / scale.0 - 239.).max(0.)));
        }
    };
    if let Some((root, old)) = guide.overlay {
        if Some(old) == view
            && (guide.shown_sources.is_empty() || guide.shown_pack == session.state.inventory)
            && guide
                .shown_sources
                .iter()
                .all(|(source, shown)| source.stop(&db, &session, None).map(|s| s.chosen) == *shown)
        {
            if !old.dialog
                && let Ok(mut node) = nodes.get_mut(root)
            {
                locate(&mut node);
            }
            return;
        }
        commands.entity(root).despawn();
        guide.overlay = None;
        guide.shown_sources.clear();
    }
    let Some(view) = view else { return };
    let mut panel = Node {
        width: px(if view.dialog { 596. } else { 328. }),
        flex_direction: FlexDirection::Column,
        border: UiRect::all(px(2)),
        padding: UiRect::all(px(if view.dialog { 20. } else { 12. })),
        row_gap: px(if view.dialog { 12. } else { 7. }),
        ..default()
    };
    let mut root = commands.spawn((GlobalZIndex(120), FocusPolicy::Pass));
    if view.dialog {
        root.insert((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.4)),
        ))
        .with_children(|p| {
            p.spawn((
                panel,
                wheel::GuidePanel,
                RelativeCursorPosition::default(),
                BorderColor::all(EDGE),
                BackgroundColor(DARK),
            ))
            .with_children(|p| draw(p, view, &db, &assets, &session, &mut guide.shown_sources));
        });
    } else {
        panel.position_type = PositionType::Absolute;
        locate(&mut panel);
        root.insert((panel, BorderColor::all(EDGE), BackgroundColor(DARK)))
            .with_children(|p| draw(p, view, &db, &assets, &session, &mut guide.shown_sources));
    }
    if !guide.shown_sources.is_empty() {
        guide.shown_pack.clone_from(&session.state.inventory);
    }
    guide.overlay = Some((root.id(), view));
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Goal {
    skill: usize,
    level: u8,
    start: u64,
}

impl Goal {
    fn target(self) -> u64 {
        LEVEL_XP[self.level as usize - 1]
    }
    fn caption(self, xp: u64) -> String {
        if xp >= self.target() {
            "Goal reached!".into()
        } else {
            format!("{} XP left", number(self.target() - xp))
        }
    }
}

// Online goals follow the saved character. Offline goals last for this session.
pub(super) fn render_goal(
    mut commands: Commands,
    guide: Res<Guide>,
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    assets: Res<AssetServer>,
    mut shown: Local<Option<(Goal, u64, Entity)>>,
) {
    let current = guide.goal.map(|goal| {
        let skill = &db.game.skills[goal.skill];
        let xp = session
            .state
            .skill_xp
            .get(&skill.id)
            .copied()
            .unwrap_or_default();
        (goal, xp)
    });
    if current == shown.map(|(goal, xp, _)| (goal, xp)) {
        return;
    }
    if let Some((_, _, entity)) = shown.take() {
        commands.entity(entity).despawn();
    }
    let Some((goal, xp)) = current else { return };
    let skill = &db.game.skills[goal.skill];
    let fraction =
        (xp.saturating_sub(goal.start) as f32 / (goal.target() - goal.start) as f32).min(1.);
    let entity = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(80),
                left: px(14),
                width: px(228),
                padding: UiRect::axes(px(11), px(8)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(6)),
                column_gap: px(10),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(DARK.with_alpha(0.91)),
            BorderColor::all(EDGE),
            FocusPolicy::Pass,
            Pickable::IGNORE,
            children![
                (
                    Node {
                        width: px(30),
                        height: px(30),
                        ..default()
                    },
                    ImageNode::new(
                        assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into()))
                    )
                ),
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        width: px(162),
                        row_gap: px(4),
                        ..default()
                    },
                    children![
                        label(&format!("{}   Lv {}", skill.name, goal.level), 15., GOLD),
                        (
                            Node {
                                height: px(5),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.37, 0.13, 0.09)),
                            children![(
                                Node {
                                    width: percent(fraction * 100.),
                                    ..default()
                                },
                                BackgroundColor(if xp >= goal.target() { GOLD } else { GREEN })
                            )]
                        ),
                        label(&goal.caption(xp), 13., CREAM)
                    ]
                )
            ],
        ))
        .id();
    *shown = Some((goal, xp, entity));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_has_a_training_method() {
        let db = ContentDatabase {
            game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        for skill in &db.game.skills {
            let entries = activities(&db, &skill.id, Vec2::ZERO, &default(), None);
            assert!(!entries.is_empty(), "{}", skill.name);
        }
        let laps = activities(&db, "agility", Vec2::ZERO, &default(), None);
        for (name, level, xp) in [("Khlong Dash", 10, 95), ("Lanna Wall Run", 25, 180)] {
            let lap = laps.iter().find(|a| a.title.contains(name)).unwrap();
            assert_eq!((lap.level, lap.xp), (level, xp));
            assert!(lap.info.contains("Drum"));
            let target = lap.source.object(&db, &default()).unwrap();
            assert!(db.world.objects[target].name.contains(name));
        }
        let crafting = activities(&db, "crafting", Vec2::ZERO, &default(), None);
        assert!(
            crafting
                .iter()
                .any(|a| a.title.contains("Mali") && a.xp == 60)
        );
        assert!(
            crafting
                .iter()
                .any(|a| a.info.contains("Bamboo Bundle") && a.xp == 24)
        );
    }

    #[test]
    fn guide_shows_current_pack_counts_for_the_selected_recipe() {
        let db = ContentDatabase {
            game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        let mut session = GameSession::default();
        session.state.inventory.insert("bamboo".into(), 1);
        let crafting = activities(&db, "crafting", Vec2::ZERO, &session, None);
        assert!(
            crafting
                .iter()
                .any(|a| a.info.contains("Pack  1/2 Bamboo Bundle"))
        );
        session.state.inventory.insert("river_prawn".into(), 3);
        let cooking = activities(&db, "street_wok", Vec2::ZERO, &session, None);
        let prawns = cooking
            .iter()
            .find(|a| a.title == "Fry basil prawns")
            .unwrap();
        assert!(
            prawns.info.contains("3/1 River Prawn") && prawns.info.contains("0/1 Holy Basil"),
            "{}",
            prawns.info
        );
    }

    #[test]
    fn training_routes_end_in_reach_from_each_district() {
        let db = ContentDatabase {
            game: ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap(),
            world: ron::from_str(include_str!("../../assets/definitions/world.ron")).unwrap(),
            ..default()
        };
        for district in &db.world.districts {
            let entry = district.entry;
            let start = Vec2::from_array(entry);
            for skill in &db.game.skills {
                for entry in activities(&db, &skill.id, start, &default(), None) {
                    let index = entry.source.object(&db, &default()).unwrap();
                    let obj = &db.world.objects[index];
                    let goal = Vec3::from_array(obj.position).xz();
                    let mut route = crate::navigation::Route::default();
                    route.plan(&db.world, start, goal);
                    let stop = route.points.first().copied().unwrap_or(start);
                    assert!(
                        stop.distance(goal) <= 4.5,
                        "{} to {} stops at {:?}",
                        district.name,
                        obj.id,
                        stop
                    );
                }
            }
        }
    }

    #[test]
    fn tooltip_resets_progress_and_handles_max() {
        assert_eq!(number(13_034_431), "13,034,431");
        assert_eq!(progress(83).1, 0.);
        assert_eq!(progress(83 + 46).1, 50.5);
        assert_eq!(progress(13_034_431).1, 100.);
        assert_eq!(progress(u64::MAX).1, 100.);
    }
}
