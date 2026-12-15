use super::*;
use crate::{pointer::Choice, protocol::TabHud};

pub(super) const KEYS: [KeyCode; 10] = [
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];
pub(super) const PAGES: [Page; 7] = [
    Page::Skills,
    Page::Pack,
    Page::Quests,
    Page::Combat,
    Page::Gear,
    Page::Prayer,
    Page::Spells,
];

impl Page {
    pub(crate) fn digit(self, hud: &TabHud) -> u8 {
        hud.digits[self as usize]
    }
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Skills => "Skills",
            Self::Pack => "Inventory",
            Self::Quests => "Quest journal",
            Self::Combat => "Combat options",
            Self::Gear => "Worn equipment",
            Self::Prayer => "Prayer",
            Self::Spells => "Spellbook",
        }
    }
}

#[derive(Component)]
pub(super) struct Cabinet;
#[derive(Component)]
pub(super) struct Strip;

pub(super) fn layout(
    session: Res<GameSession>,
    mut cabinet: Single<&mut Node, With<Cabinet>>,
    mut strip: Single<&mut Node, (With<Strip>, Without<Cabinet>)>,
) {
    let bottom = session.state.tab_hud.bottom;
    let (top, base) = if bottom {
        (Val::Auto, px(14))
    } else {
        (px(14), Val::Auto)
    };
    if strip.top != top || strip.bottom != base {
        strip.top = top;
        strip.bottom = base;
        cabinet.padding.top = px(if bottom { 14 } else { 60 });
        cabinet.padding.bottom = px(if bottom { 60 } else { 14 });
    }
}

fn button(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    name: &str,
    digit: Option<u8>,
    active: bool,
    choice: Choice,
) {
    let tint = if active {
        Color::srgb(0.43, 0.94, 0.79)
    } else {
        CREAM
    };
    parent
        .spawn((
            choice,
            RelativeCursorPosition::default(),
            BackgroundColor(Color::NONE),
            BorderColor::all(if active {
                tint
            } else {
                Color::srgb(0.42, 0.29, 0.17)
            }),
            Node {
                flex_grow: 1.,
                flex_basis: px(0),
                height: px(36),
                align_items: AlignItems::Center,
                justify_content: if digit.is_some() {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                padding: UiRect::horizontal(px(6)),
                column_gap: px(7),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
        ))
        .with_children(|p| {
            if let Some(key) = digit {
                p.spawn((
                    ImageNode::new(assets.load(if active {
                        "ui/hud-active.png"
                    } else {
                        "ui/hud-tab.png"
                    }))
                    .with_mode(bevy::ui::widget::NodeImageMode::Stretch),
                    Node {
                        width: px(26),
                        height: px(26),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    children![lettering(assets, &key.to_string(), 18., GOLD, true)],
                ));
            }
            p.spawn(lettering(assets, name, 16., tint, true));
        });
}

pub(super) fn settings(
    commands: &mut Commands,
    assets: &AssetServer,
    page: Page,
    hud: TabHud,
    graphics: crate::lighting::Graphics,
) -> Entity {
    let row = || Node {
        column_gap: px(6),
        ..default()
    };
    commands
        .spawn((
            GlobalZIndex(100),
            BackgroundColor(INK),
            BorderColor::all(Color::srgb(0.68, 0.46, 0.22)),
            Node {
                position_type: PositionType::Absolute,
                right: px(326),
                bottom: px(14),
                width: px(382),
                padding: UiRect::all(px(13)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8)),
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn(lettering(
                assets,
                &format!("{}   /   Shortcut [{}]", page.title(), page.digit(&hud)),
                22.,
                GOLD,
                true,
            ));
            p.spawn(lettering(
                assets,
                "Pick a number. Assigned keys swap places.",
                16.,
                CREAM,
                false,
            ));
            for pair in [1, 2, 3, 4, 5, 6, 7, 8, 9, 0].chunks_exact(2) {
                p.spawn(row()).with_children(|r| {
                    for &key in pair {
                        let owner = PAGES.into_iter().find(|tab| tab.digit(&hud) == key);
                        button(
                            r,
                            assets,
                            owner.map_or("Unused", Page::title),
                            Some(key),
                            owner == Some(page),
                            Choice::Tabs(hud.bind(page as usize, key)),
                        );
                    }
                });
            }
            p.spawn(lettering(assets, "Tab bar position", 17., GOLD, true));
            p.spawn(row()).with_children(|r| {
                for (name, bottom) in [("Top", false), ("Bottom", true)] {
                    button(
                        r,
                        assets,
                        name,
                        None,
                        hud.bottom == bottom,
                        Choice::Tabs(TabHud { bottom, ..hud }),
                    );
                }
            });
            if page == Page::Pack {
                p.spawn(lettering(
                    assets,
                    "Drag stacks   /   Shift to reverse",
                    17.,
                    GOLD,
                    true,
                ));
                p.spawn(row()).with_children(|r| {
                    for (name, insert_stacks) in [("Swap", false), ("Insert", true)] {
                        button(
                            r,
                            assets,
                            name,
                            None,
                            hud.insert_stacks == insert_stacks,
                            Choice::Tabs(TabHud {
                                insert_stacks,
                                ..hud
                            }),
                        );
                    }
                });
            }
            use crate::lighting::Graphics;
            p.spawn(lettering(assets, "Graphics", 17., GOLD, true));
            p.spawn(row()).with_children(|r| {
                for (name, mode) in [
                    ("Full", Graphics::Full),
                    ("Balanced", Graphics::Balanced),
                    ("Fast", Graphics::Fast),
                ] {
                    button(
                        r,
                        assets,
                        name,
                        None,
                        graphics == mode,
                        Choice::Graphics(mode),
                    );
                }
            });
            p.spawn(row()).with_children(|r| {
                button(
                    r,
                    assets,
                    "Reset tab settings",
                    None,
                    false,
                    Choice::Tabs(TabHud {
                        insert_stacks: hud.insert_stacks,
                        spells: hud.spells,
                        ready_only: hud.ready_only,
                        ..TabHud::default()
                    }),
                );
                button(r, assets, "Close", None, false, Choice::Cancel);
            });
        })
        .id()
}
