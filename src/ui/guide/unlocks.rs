use super::*;
use crate::content::Unlock;

// Spread a short final page across the others. Nine spells fit as three
// groups of three, instead of leaving the last spell on its own.
pub(super) fn page_size(count: usize) -> usize {
    let pages = count.div_ceil(4).max(1);
    count.div_ceil(pages).max(1)
}

pub(super) fn draw(
    p: &mut ChildSpawnerCommands,
    view: View,
    db: &ContentDatabase,
    assets: &AssetServer,
    entries: &[Unlock],
    page: usize,
) {
    let level = level_progress(view.xp).0;
    let skill = &db.game.skills[view.skill];
    let size = page_size(entries.len());
    let start = page * size;
    p.spawn(label(
        &format!(
            "Page {} of {}    /    {} {}",
            page + 1,
            entries.len().div_ceil(size),
            entries.len(),
            if entries.len() == 1 {
                "unlock"
            } else {
                "unlocks"
            }
        ),
        16.,
        GOLD,
    ));
    for (row_index, &entry) in entries.iter().skip(start).take(size).enumerate() {
        let required = entry.level();
        let locked = required > level;
        let selected = view
            .goal
            .is_some_and(|g| g.skill == view.skill && g.level == required);
        let (icon, detail, button_label, action) = match entry {
            Unlock::Tool(item, upgrade) => {
                let seller = db
                    .game
                    .interactions
                    .iter()
                    .enumerate()
                    .find_map(|(i, def)| {
                        let row = def.shop.iter().find(|r| r.item == item.id)?;
                        let object = nearest_station(db, view.origin, i)?;
                        Some((object, i, row.buy))
                    });
                let detail = seller.map_or_else(
                    || "Reusable tool".to_owned(),
                    |(object, _, price)| {
                        let shop = &db.world.objects[object];
                        let [x, _, z] = shop.position;
                        let town = db.world.districts.iter().find(|d| {
                            let [left, north, right, south] = d.bounds;
                            d.city && (left..=right).contains(&x) && (north..=south).contains(&z)
                        });
                        format!(
                            "{} / {} baht / -{}% time",
                            town.map_or(&shop.name, |d| &d.name),
                            price,
                            100 - upgrade.work_percent
                        )
                    },
                );
                (
                    item.icon.as_ref(),
                    detail,
                    "Map",
                    seller.map(|(object, i, _)| Control::Map(Source::Training(object, i))),
                )
            }
            Unlock::Prayer(prayer) => (
                Some(&prayer.icon),
                format!("{}   /   Cost {}", prayer.effect.description(), prayer.cost),
                "Prayer",
                Some(Control::Open(Page::Prayer)),
            ),
            Unlock::Spell(spell) => (
                Some(&spell.icon),
                format!(
                    "Combat   /   Power {}   /   +{} Guard",
                    spell.power_at(level.max(required)),
                    spell.guard
                ),
                "Spells",
                Some(Control::Open(Page::Spells)),
            ),
            Unlock::Activity(_, def, _) if def.spell_icon.is_some() => {
                let costs = def
                    .actions
                    .iter()
                    .filter_map(|action| {
                        if let GameAction::ConsumeItem { item_id, amount } = action {
                            let item = db.game.items.iter().find(|i| i.id == *item_id)?;
                            Some(format!("{amount} x {}", item.name))
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                (
                    def.spell_icon.as_ref(),
                    costs.join(", "),
                    "Spells",
                    Some(Control::Open(Page::Spells)),
                )
            }
            Unlock::Activity(i, def, _) => {
                let source = nearest_station(db, view.origin, i);
                let detail = source.map_or_else(
                    || "Activity".into(),
                    |object| {
                        let obj = &db.world.objects[object];
                        if obj.alternatives.contains(&def.id) {
                            format!("Right-click {}", obj.name)
                        } else {
                            obj.name.clone()
                        }
                    },
                );
                (
                    skill.icon.as_ref(),
                    detail,
                    "Map",
                    source.map(|object| Control::Map(Source::Training(object, i))),
                )
            }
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
                    width: px(38),
                    height: px(38),
                    flex_shrink: 0.,
                    ..default()
                },
                ImageNode::new(
                    assets.load(icon.cloned().unwrap_or_else(|| "ui/skills.png".into())),
                ),
            ));
            let title = format!("Lv {required}    {}", entry.name());
            line.spawn(Node {
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                ..default()
            })
            .with_children(|info| {
                info.spawn(lettering(
                    assets,
                    &title,
                    20.,
                    if locked { GOLD } else { GREEN },
                    true,
                ));
                info.spawn(lettering(assets, &detail, 16., CREAM, false));
            });
            line.spawn(Node {
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                row_gap: px(3),
                ..default()
            })
            .with_children(|right| {
                if view.new_rows & (1 << row_index) != 0 {
                    right.spawn(label("NEW", 14., GOLD));
                }
                if locked {
                    let difference = LEVEL_XP[required as usize - 1] - view.xp;
                    right.spawn(label(&format!("{} XP left", number(difference)), 14., GOLD));
                    if selected {
                        right.spawn(label("Current goal", 15., GREEN));
                    } else {
                        button(right, "Set goal", Control::Goal(required), false);
                    }
                } else if let Some(action) = action {
                    button(right, button_label, action, false);
                }
            });
        });
    }
}
