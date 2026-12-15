use super::*;
use bevy::ui::FocusPolicy;

#[derive(Default)]
pub(super) struct Tracker {
    actor: Option<u64>,
    previous: Vec<u64>,
    recent: Vec<Gain>,
    panel: Option<Entity>,
}

struct Gain {
    skill: usize,
    from: u64,
    to: u64,
    seconds: f32,
}

impl Tracker {
    fn observe(
        &mut self,
        session: &GameSession,
        skills: &[crate::content::SkillDefinition],
        dt: f32,
    ) -> bool {
        let old_len = self.recent.len();
        for gain in &mut self.recent {
            gain.seconds -= dt;
        }
        self.recent.retain(|g| g.seconds > 0.);
        let reset = self.actor != Some(session.actor) || self.previous.len() != skills.len();
        if reset {
            self.actor = Some(session.actor);
            self.previous.resize(skills.len(), 0);
            self.recent.clear();
        }
        let mut changed = old_len != self.recent.len();
        for (i, skill) in skills.iter().enumerate() {
            let xp = session
                .state
                .skill_xp
                .get(&skill.id)
                .copied()
                .unwrap_or_default();
            let before = std::mem::replace(&mut self.previous[i], xp);
            if reset || before == xp {
                continue;
            }
            changed = true;
            let mut from = before;
            if let Some(index) = self.recent.iter().position(|g| g.skill == i) {
                let prior = self.recent.remove(index);
                if prior.to == before {
                    from = prior.from;
                }
            }
            if xp > before {
                let levelled = level_progress(xp).0 > level_progress(from).0;
                self.recent.push(Gain {
                    skill: i,
                    from,
                    to: xp,
                    seconds: if levelled { 6. } else { 3. },
                });
            }
        }
        changed
    }
}

pub(super) fn update(
    mut commands: Commands,
    mut tracker: Local<Tracker>,
    time: Res<Time>,
    session: Res<GameSession>,
    db: Res<ContentDatabase>,
    assets: Res<AssetServer>,
) {
    if !tracker.observe(&session, &db.game.skills, time.delta_secs()) {
        return;
    }
    if let Some(panel) = tracker.panel.take() {
        commands.entity(panel).despawn();
    }
    if tracker.recent.is_empty() {
        return;
    }
    let mut root = commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            width: percent(100),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
        FocusPolicy::Pass,
        Pickable::IGNORE,
        GlobalZIndex(5),
    ));
    root.with_children(|p| {
        for gain in tracker.recent.iter().rev().take(4) {
            let skill = &db.game.skills[gain.skill];
            let before = level_progress(gain.from).0;
            let level = level_progress(gain.to).0;
            let raised = level > before;
            let (progress, fraction) = guide::progress(gain.to);
            let unlocks = db
                .game
                .interactions
                .iter()
                .filter(|d| {
                    d.requirement
                        .as_ref()
                        .is_some_and(|(id, n)| id == &skill.id && *n > before && *n <= level)
                })
                .map(|d| d.prompt.as_str())
                .collect::<Vec<_>>();
            p.spawn((
                Node {
                    width: px(344),
                    align_items: AlignItems::Center,
                    column_gap: px(9),
                    padding: UiRect::axes(px(11), px(7)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.11, 0.065, 0.04, 0.94)),
                BorderColor::all(if raised {
                    GOLD
                } else {
                    Color::srgb(0.6, 0.4, 0.2)
                }),
                FocusPolicy::Pass,
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: px(33),
                        height: px(33),
                        ..default()
                    },
                    ImageNode::new(
                        assets.load(skill.icon.clone().unwrap_or_else(|| "ui/skills.png".into())),
                    ),
                ));
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    width: px(276),
                    ..default()
                })
                .with_children(|p| {
                    let title = if raised {
                        format!("{} level up!   {level}", skill.name)
                    } else {
                        skill.name.clone()
                    };
                    p.spawn((
                        Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        children![
                            label(&title, 16., GOLD),
                            label(
                                &format!("+{} XP", guide::number(gain.to - gain.from)),
                                16.,
                                CREAM
                            )
                        ],
                    ));
                    p.spawn((
                        Node {
                            height: px(5),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.36, 0.14, 0.08)),
                        children![(
                            Node {
                                width: percent(fraction),
                                height: percent(100),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.55, 0.78, 0.28))
                        )],
                    ));
                    p.spawn(label(&progress, 13., CREAM));
                    if !unlocks.is_empty() {
                        p.spawn(label(
                            &format!("Unlocked {}", unlocks.join(", ")),
                            14.,
                            GOLD,
                        ));
                    }
                });
            });
        }
    });
    tracker.panel = Some(root.id());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gains_merge_expire_and_skip_restored_saves() {
        let game: crate::content::GameDefinitions =
            ron::from_str(include_str!("../../assets/definitions/gameplay.ron")).unwrap();
        let mut tracker = Tracker::default();
        let mut session = GameSession::default();
        let set = |s: &mut GameSession, xp| {
            s.state.skill_xp.insert("fishing".into(), xp);
        };
        set(&mut session, 60);
        assert!(!tracker.observe(&session, &game.skills, 0.));
        for xp in [75, 90] {
            set(&mut session, xp);
            assert!(tracker.observe(&session, &game.skills, 1.));
        }
        assert_eq!(tracker.recent.len(), 1);
        let gain = &tracker.recent[0];
        assert_eq!((gain.from, gain.to), (60, 90));
        assert!(!tracker.observe(&session, &game.skills, 4.));
        assert!(tracker.observe(&session, &game.skills, 2.));
        assert!(tracker.recent.is_empty());
        set(&mut session, 105);
        tracker.observe(&session, &game.skills, 0.);
        session.actor = 9;
        set(&mut session, 500);
        assert!(tracker.observe(&session, &game.skills, 0.));
        assert!(tracker.recent.is_empty());
    }
}
