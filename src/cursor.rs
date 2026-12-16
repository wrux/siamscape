use bevy::{
    prelude::*,
    ui::FocusPolicy,
    window::{CursorIcon, CustomCursor},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Intent {
    Walk,
    Use,
}

#[derive(Resource, Default)]
pub struct Feedback {
    pub interactive: bool,
    pub hovered: Option<Entity>,
    pub map_pile: Option<u64>,
    pub map_site: Option<Entity>,
    pub player: Option<u64>,
    pub hint: Option<String>,
    press: Option<Vec2>,
    pub(crate) release: Option<Vec2>,
    click: Option<(Vec2, Intent, f32)>,
}

impl Feedback {
    pub(crate) fn position(&self, window: &Window) -> Option<Vec2> {
        self.press
            .or(self.release)
            .or_else(|| window.cursor_position())
    }

    pub(crate) fn same_frame_drag(&self) -> Option<Vec2> {
        Some(self.release? - self.press?)
    }

    pub fn mark(&mut self, position: Vec2, kind: Intent) {
        self.click = Some((position, kind, 0.));
    }
}

// Winit may deliver move, down, move and up together. The Window already
// holds the final position when Update runs. Pick the scene and HUD at the
// same logical point, leaving the live cursor alone for drags.
fn capture_press(
    window: Single<(Entity, &Window)>,
    mut events: MessageReader<bevy::window::WindowEvent>,
    mut last: Local<Option<Vec2>>,
    mut feedback: ResMut<Feedback>,
    mut nodes: Query<(
        &ComputedNode,
        &bevy::ui::UiGlobalTransform,
        &InheritedVisibility,
        Option<&bevy::ui::CalculatedClip>,
        &mut bevy::ui::RelativeCursorPosition,
    )>,
) {
    use bevy::window::WindowEvent;
    let (id, window) = *window;
    feedback.press = None;
    feedback.release = None;
    for event in events.read() {
        match event {
            WindowEvent::CursorMoved(e) if e.window == id => *last = Some(e.position),
            WindowEvent::MouseButtonInput(e) if e.window == id => match e.button {
                MouseButton::Left | MouseButton::Right if e.state.is_pressed() => {
                    feedback.press = *last;
                    feedback.release = None;
                }
                MouseButton::Left => feedback.release = *last,
                _ => {}
            },
            WindowEvent::CursorLeft(e) if e.window == id => *last = None,
            WindowEvent::WindowFocused(e) if e.window == id && !e.focused => {
                *last = None;
                feedback.press = None;
                feedback.release = None;
            }
            WindowEvent::WindowScaleFactorChanged(e) if e.window == id => *last = None,
            _ => {}
        }
    }
    *last = window.cursor_position();
    let Some(press) = feedback.press.or(feedback.release) else {
        return;
    };
    if *last == Some(press) {
        return;
    }
    // Bevy's focus pass used the final cursor position. Reconcile only the
    // exceptional frame, including clip rectangles and rounded panel edges.
    let point = press * window.scale_factor();
    for (node, transform, visible, clip, mut cursor) in &mut nodes {
        let next = if visible.get() {
            bevy::ui::RelativeCursorPosition {
                cursor_over: node.contains_point(*transform, point)
                    && clip.is_none_or(|clip| clip.contains_point(point)),
                normalized: node.normalize_point(*transform, point),
            }
        } else {
            default()
        };
        cursor.set_if_neq(next);
    }
}

#[derive(Resource)]
struct Art {
    arrow: CursorIcon,
    hand: CursorIcon,
    walk: Handle<Image>,
    action: Handle<Image>,
}

#[derive(Component)]
struct Cross;

#[derive(Component)]
struct HoverLabel;

pub fn install(app: &mut App) {
    app.init_resource::<Feedback>()
        .add_systems(PreUpdate, capture_press.after(bevy::ui::UiSystems::Focus))
        .add_systems(Startup, setup)
        .add_systems(Update, render.after(crate::ui::dialogue::update));
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, window: Single<Entity, With<Window>>) {
    let pointer = |path: &'static str, hotspot| {
        #[cfg(target_arch = "wasm32")]
        let icon = CustomCursor::Url(bevy::window::CustomCursorUrl {
            url: format!("/assets/{path}"),
            hotspot,
        });
        #[cfg(not(target_arch = "wasm32"))]
        let icon = CustomCursor::Image(bevy::window::CustomCursorImage {
            handle: assets.load(path),
            hotspot,
            ..default()
        });
        CursorIcon::Custom(icon)
    };
    let art = Art {
        arrow: pointer("ui/cursor.png", (2, 2)),
        hand: pointer("ui/cursor-use.png", (14, 2)),
        walk: assets.load("ui/click-walk.png"),
        action: assets.load("ui/click-use.png"),
    };
    commands.entity(*window).insert(art.arrow.clone());
    commands.spawn((
        Cross,
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        ImageNode::new(art.walk.clone()),
        Visibility::Hidden,
        FocusPolicy::Pass,
        Pickable::IGNORE,
        GlobalZIndex(200),
    ));
    commands.spawn((
        HoverLabel,
        Node {
            position_type: PositionType::Absolute,
            left: px(15),
            top: px(79),
            max_width: percent(52),
            padding: UiRect::axes(px(11), px(6)),
            border: UiRect::left(px(3)),
            ..default()
        },
        BorderColor::all(Color::srgb(0.91, 0.64, 0.25)),
        BackgroundColor(Color::srgba(0.105, 0.06, 0.04, 0.9)),
        crate::ui::label("", 16., Color::srgb(1., 0.87, 0.53)),
        Visibility::Hidden,
        FocusPolicy::Pass,
        Pickable::IGNORE,
        GlobalZIndex(6),
    ));
    commands.insert_resource(art);
}

fn render(
    mut state: ResMut<Feedback>,
    art: Res<Art>,
    scale: Res<UiScale>,
    time: Res<Time>,
    mut icon: Single<&mut CursorIcon, With<Window>>,
    content: Res<crate::content::ContentDatabase>,
    session: Res<crate::game::GameSession>,
    mut last_inventory: Local<std::collections::HashMap<String, u32>>,
    targets: Query<Ref<crate::world::WorldInteractable>>,
    guide: Res<crate::ui::guide::Guide>,
    hover: Single<(&mut Text, &mut Visibility, &mut Node), (With<HoverLabel>, Without<Cross>)>,
    mut previous: Local<Option<Option<Entity>>>,
    cross: Single<(&mut Node, &mut ImageNode, &mut Visibility), With<Cross>>,
) {
    let (mut text, mut visibility, mut label) = hover.into_inner();
    let left = px(if guide.has_goal() { 252 } else { 15 });
    if label.left != left {
        label.left = left;
    }
    if let Some(hint) = &state.hint {
        *previous = None;
        if text.0 != *hint {
            text.0.clone_from(hint);
        }
        visibility.set_if_neq(Visibility::Inherited);
    } else if *previous != Some(state.hovered)
        || state
            .hovered
            .is_some_and(|entity| targets.get(entity).is_ok_and(|target| target.is_changed()))
        || (state.hovered.is_some() && *last_inventory != session.state.inventory)
    {
        if *last_inventory != session.state.inventory {
            last_inventory.clone_from(&session.state.inventory);
        }
        *previous = Some(state.hovered);
        *visibility = Visibility::Hidden;
        if let Some(entity) = state.hovered
            && let Ok(target) = targets.get(entity)
            && let Some(def) = content
                .game
                .interactions
                .iter()
                .find(|d| d.id == target.interaction_id)
            && let Some(obj) = content
                .world
                .objects
                .iter()
                .find(|o| o.id == target.object_id)
        {
            let mut description = def.prompt.clone();
            if !description
                .to_lowercase()
                .contains(&obj.name.to_lowercase())
            {
                description.push_str(&format!("\n{}", obj.name));
            }
            let extras = content
                .game
                .menu_actions(obj, &target.interaction_id)
                .map(|option| 1 + usize::from(option.repeat_count(&session.state.inventory) > 1))
                .sum::<usize>()
                .saturating_sub(1)
                + usize::from(obj.examine.is_some());
            if extras > 0 {
                description.push_str(&format!("   +{extras} more"));
            }
            text.0 = description;
            *visibility = Visibility::Inherited;
        }
    }
    let desired = if state.interactive {
        &art.hand
    } else {
        &art.arrow
    };
    if **icon != *desired {
        **icon = desired.clone();
    }
    let (mut node, mut image, mut visible) = cross.into_inner();
    let Some((pos, kind, elapsed)) = state.click else {
        return;
    };
    // Position is in logical window pixels, independent of the HUD's scale.
    let t = elapsed / 0.48;
    if t >= 1. {
        *visible = Visibility::Hidden;
        state.click = None;
        return;
    }
    let size = if t < 0.24 {
        36. - 14. * t / 0.24
    } else {
        22. + 11. * (t - 0.24) / 0.76
    };
    node.left = px((pos.x - size * 0.5) / scale.0);
    node.top = px((pos.y - size * 0.5) / scale.0);
    node.width = px(size / scale.0);
    node.height = px(size / scale.0);
    image.image = match kind {
        Intent::Walk => art.walk.clone(),
        Intent::Use => art.action.clone(),
    };
    image.color = Color::WHITE.with_alpha(((1. - t) * 2.4).min(1.));
    *visible = Visibility::Inherited;
    state.click = Some((pos, kind, elapsed + time.delta_secs()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        input::{ButtonState, mouse::MouseButtonInput},
        math::Affine2,
        ui::{CalculatedClip, RelativeCursorPosition, UiGlobalTransform},
        window::{CursorMoved, WindowEvent},
    };

    #[test]
    fn fast_click_uses_press_for_world_and_hud_even_when_release_moves_again() {
        let mut app = App::new();
        app.add_message::<WindowEvent>()
            .init_resource::<Feedback>()
            .add_systems(PreUpdate, capture_press);
        let mut window = Window::default();
        window.resolution.set_scale_factor_override(Some(2.));
        let end = Vec2::new(230., 140.);
        window.set_cursor_position(Some(end));
        let id = app.world_mut().spawn(window).id();
        let start = Vec2::new(120., 90.);
        let drop = Vec2::new(174., 90.);
        let node = |point: Vec2| {
            (
                ComputedNode {
                    size: Vec2::splat(60.),
                    ..default()
                },
                UiGlobalTransform::from(Affine2::from_translation(point * 2.)),
                InheritedVisibility::VISIBLE,
                RelativeCursorPosition::default(),
            )
        };
        let at_start = app.world_mut().spawn(node(start)).id();
        let at_end = app.world_mut().spawn(node(end)).id();
        let clipped = app
            .world_mut()
            .spawn((node(start), CalculatedClip::FullyClipped))
            .id();
        let moved = |position| {
            WindowEvent::CursorMoved(CursorMoved {
                window: id,
                position,
                delta: None,
            })
        };
        let button = |button, state| {
            WindowEvent::MouseButtonInput(MouseButtonInput {
                window: id,
                button,
                state,
            })
        };
        for event in [
            moved(start),
            button(MouseButton::Left, ButtonState::Pressed),
            moved(drop),
            button(MouseButton::Left, ButtonState::Released),
            moved(end),
        ] {
            app.world_mut().write_message(event);
        }
        app.update();
        let feedback = app.world().resource::<Feedback>();
        let window = app.world().get::<Window>(id).unwrap();
        assert_eq!(window.cursor_position(), Some(end));
        assert_eq!(feedback.position(window), Some(start));
        assert_eq!(feedback.release, Some(drop));
        assert_eq!(feedback.same_frame_drag(), Some(drop - start));
        let focus = |id| app.world().get::<RelativeCursorPosition>(id).unwrap();
        assert!(focus(at_start).cursor_over());
        assert_eq!(focus(at_start).normalized, Some(Vec2::ZERO));
        assert!(!focus(at_end).cursor_over());
        assert!(!focus(clipped).cursor_over());

        // With no new movement before right-down, use the previous frame's end.
        app.world_mut()
            .write_message(button(MouseButton::Right, ButtonState::Pressed));
        app.world_mut().write_message(moved(start));
        app.world_mut()
            .get_mut::<Window>(id)
            .unwrap()
            .set_cursor_position(Some(start));
        app.update();
        assert_eq!(app.world().resource::<Feedback>().press, Some(end));
        assert!(
            app.world()
                .get::<RelativeCursorPosition>(at_end)
                .unwrap()
                .cursor_over()
        );
        app.update();
        let feedback = app.world().resource::<Feedback>();
        assert_eq!(
            feedback.position(app.world().get::<Window>(id).unwrap()),
            Some(start)
        );
        assert!(feedback.same_frame_drag().is_none());
    }
}
