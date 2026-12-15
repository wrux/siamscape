use super::*;
use crate::protocol::{SWAP_SLOTS, SwapAction, SwapView};
const JADE: Color = Color::srgb(0.59, 0.89, 0.67);
const RED: Color = Color::srgb(1., 0.62, 0.49);
const BRASS: Color = Color::srgb(0.58, 0.39, 0.19);
const WOOD: Color = Color::srgb(0.13, 0.078, 0.06);

#[derive(Component, Clone)]
pub(super) enum Click {
    Send(SwapAction),
    Page(usize),
}

fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: px(8),
        ..default()
    }
}
fn button(p: &mut ChildSpawnerCommands, text: &str, color: Color, action: Click) {
    p.spawn((
        action,
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(px(10), px(5)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(INK),
        BorderColor::all(color),
        children![label(text, 16., color)],
    ));
}

#[derive(Default)]
pub(super) struct Panel {
    root: Option<Entity>,
    shown: Option<SwapView>,
    page: usize,
    unlock_at: Option<f64>,
    inventory: Vec<(String, u32)>,
}

pub(super) fn update(
    mut commands: Commands,
    network: Res<NetworkClient>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
    mut panel: Local<Panel>,
    time: Res<Time<Real>>,
    buttons: Query<(&Click, &RelativeCursorPosition)>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let Some(v) = network.swap.as_ref().filter(|v| !v.incoming) else {
        if let Some(id) = panel.root.take() {
            commands.entity(id).despawn();
            *panel = default();
        }
        return;
    };
    let decline = SwapAction::Decline { token: v.token };
    if keys.just_pressed(KeyCode::Escape) {
        network.swap_action(decline.clone());
        return;
    }
    let mut dirty = false;
    // The review must receive a fresh click after the previous press is released.
    if v.review
        && panel
            .shown
            .as_ref()
            .is_none_or(|old| old.revision != v.revision)
    {
        panel.unlock_at = Some(time.elapsed_secs_f64() + 0.8);
    }
    if panel
        .unlock_at
        .is_some_and(|t| time.elapsed_secs_f64() >= t)
        && !mouse.pressed(MouseButton::Left)
    {
        panel.unlock_at = None;
        dirty = true;
    }
    if mouse.just_pressed(MouseButton::Left)
        && panel.shown.as_ref() == Some(v)
        && let Some((action, _)) = buttons.iter().find(|(_, c)| c.cursor_over())
    {
        match action {
            Click::Send(a) => network.swap_action(a.clone()),
            Click::Page(page) => {
                panel.page = *page;
                dirty = true;
            }
        }
    }
    let available = |id: &String| {
        session
            .state
            .inventory
            .get(id)
            .copied()
            .unwrap_or(0)
            .saturating_sub(u32::from(session.state.worn.contains(id)))
    };
    let inventory: Vec<_> = db
        .game
        .items
        .iter()
        .filter(|item| {
            (item.market_price.is_some() || item.id == "baht") && available(&item.id) > 0
        })
        .map(|item| (item.id.clone(), available(&item.id)))
        .collect();
    if !dirty && panel.shown.as_ref() == Some(v) && inventory == panel.inventory {
        return;
    }
    if let Some(id) = panel.root.take() {
        commands.entity(id).despawn();
    }
    panel.shown = Some(v.clone());
    panel.inventory = inventory;
    let pages = panel.inventory.len().div_ceil(3).max(1);
    panel.page = panel.page.min(pages - 1);
    let page = panel.page;
    let set = |id: &str, quantity| {
        Click::Send(SwapAction::Set {
            revision: v.revision,
            item: id.into(),
            quantity,
        })
    };
    let goods = |p: &mut ChildSpawnerCommands, id: &str, n: u32| {
        let item = db.game.items.iter().find(|i| i.id == id);
        p.spawn(Node {
            column_gap: px(6),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|p| {
            let path = item
                .and_then(|i| i.icon.clone())
                .unwrap_or_else(|| "ui/pack.png".into());
            p.spawn((
                Node {
                    width: px(26),
                    height: px(26),
                    ..default()
                },
                ImageNode::new(assets.load(path)),
            ));
            p.spawn(lettering(
                &assets,
                item.map_or(id, |i| i.name.as_str()),
                17.,
                CREAM,
                true,
            ));
            p.spawn(label(&format!("x{}", guide::number(n.into())), 15., GOLD));
        });
    };
    let mut root = commands.spawn((
        GlobalZIndex(145),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::BLACK.with_alpha(0.46)),
    ));
    panel.root = Some(root.id());
    root.with_children(|outer| {
        outer
            .spawn((
                Node {
                    width: px(if v.waiting { 420 } else { 736 }),
                    max_width: percent(98),
                    padding: UiRect::all(px(16)),
                    border: UiRect::all(px(2)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    ..default()
                },
                BackgroundColor(WOOD),
                BorderColor::all(BRASS),
            ))
            .with_children(|p| {
                p.spawn(row()).with_children(|p| {
                    p.spawn(lettering(
                        &assets,
                        &format!(
                            "{}   /   {}",
                            if v.review { "Final review" } else { "Trade" },
                            v.name
                        ),
                        26.,
                        GOLD,
                        true,
                    ));
                    button(
                        p,
                        if v.waiting { "Cancel" } else { "Decline" },
                        RED,
                        Click::Send(decline),
                    );
                });
                if v.waiting {
                    p.spawn(label("Waiting for a reply near you...", 16., CREAM));
                    return;
                }
                p.spawn(row()).with_children(|p| {
                    for (mine, title, basket, ready, color) in [
                        (true, "You give", &v.mine, v.ready, GOLD),
                        (false, "You receive", &v.theirs, v.peer_ready, JADE),
                    ] {
                        p.spawn((
                            Node {
                                width: percent(49),
                                min_height: px(228),
                                align_self: AlignSelf::Stretch,
                                padding: UiRect::all(px(9)),
                                flex_direction: FlexDirection::Column,
                                row_gap: px(5),
                                ..default()
                            },
                            BackgroundColor(INK),
                        ))
                        .with_children(|p| {
                            p.spawn(row()).with_children(|p| {
                                p.spawn(lettering(&assets, title, 21., color, true));
                                p.spawn(label(
                                    if ready { "Accepted" } else { "Pending" },
                                    15.,
                                    if ready { JADE } else { CREAM },
                                ));
                            });
                            if basket.is_empty() {
                                p.spawn(label("Nothing", 17., if v.review { RED } else { CREAM }));
                            }
                            for (id, n) in basket {
                                p.spawn(row()).with_children(|p| {
                                    goods(p, id, *n);
                                    if mine && !v.review {
                                        button(p, "Remove", RED, set(id, 0));
                                    }
                                });
                            }
                        });
                    }
                });
                if !v.review {
                    p.spawn(row()).with_children(|p| {
                        p.spawn(lettering(
                            &assets,
                            &format!(
                                "Your pack     /     {} of {SWAP_SLOTS} offered",
                                v.mine.len()
                            ),
                            19.,
                            GOLD,
                            true,
                        ));
                        if pages > 1 {
                            button(p, "Prev", CREAM, Click::Page((page + pages - 1) % pages));
                            p.spawn(label(&format!("{} / {pages}", page + 1), 15., CREAM));
                            button(p, "Next", CREAM, Click::Page((page + 1) % pages));
                        }
                    });
                    if panel.inventory.is_empty() {
                        p.spawn(label("No tradable goods in your pack.", 16., CREAM));
                    }
                    for (id, n) in panel.inventory.iter().skip(page * 3).take(3) {
                        let given = v.mine.get(id).copied().unwrap_or(0);
                        p.spawn(row()).with_children(|p| {
                            goods(p, id, *n);
                            p.spawn(Node {
                                column_gap: px(6),
                                ..default()
                            })
                            .with_children(|p| {
                                if given == 0 && v.mine.len() >= SWAP_SLOTS {
                                    p.spawn(label("Offer full", 16., GOLD));
                                    return;
                                }
                                if given > 0 {
                                    button(p, "-1", CREAM, set(id, given - 1));
                                }
                                if given < *n {
                                    button(p, "+1", CREAM, set(id, given + 1));
                                    if n - given > 10 {
                                        button(p, "+10", CREAM, set(id, given + 10));
                                    }
                                    button(p, "All", GOLD, set(id, *n));
                                }
                            });
                        });
                    }
                }
                p.spawn(row()).with_children(|p| {
                    let empty = v.mine.is_empty() && v.theirs.is_empty();
                    let message = if v.ready {
                        "Waiting for the other player..."
                    } else if v.review {
                        "Check both sides. This trade is final."
                    } else if empty {
                        "Add items below to start."
                    } else {
                        "Changes clear both approvals."
                    };
                    let revision = v.revision;
                    if v.review && !v.ready {
                        if panel.unlock_at.is_some() {
                            p.spawn(label("Reviewing...", 16., CREAM));
                        } else {
                            button(
                                p,
                                "Confirm trade",
                                JADE,
                                Click::Send(SwapAction::Confirm { revision }),
                            );
                        }
                    }
                    p.spawn(label(message, 16., if v.review { GOLD } else { CREAM }));
                    if !v.review && !v.ready && !empty {
                        button(
                            p,
                            "Accept offer",
                            JADE,
                            Click::Send(SwapAction::Accept { revision }),
                        );
                    }
                });
            });
    });
}
