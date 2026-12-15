//! A second view of the local player's animated rig, including live attachments.
use super::*;
use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    render::render_resource::TextureFormat,
};

const PORTRAIT: usize = 1;

#[derive(Component)]
struct PortraitCamera;

#[derive(Component)]
struct Turntable {
    angle: f32,
    target: f32,
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, turn.after(switch_page))
        .add_systems(PostUpdate, follow.before(TransformSystems::Propagate));
}

pub(super) fn camera(commands: &mut Commands, images: &mut Assets<Image>) -> Handle<Image> {
    // WebGL2 cannot reinterpret the target through a second view format.
    let target = images.add(Image::new_target_texture(
        240,
        384,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands.spawn((
        PortraitCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            is_active: false,
            clear_color: Color::NONE.into(),
            ..default()
        },
        RenderTarget::Image(target.clone().into()),
        RenderLayers::layer(PORTRAIT),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 2.68,
            },
            ..OrthographicProjection::default_3d()
        }),
        AmbientLight {
            color: Color::srgb(1., 0.94, 0.86),
            brightness: 3200.,
            ..default()
        },
        Msaa::Off,
    ));
    target
}

pub(super) fn panel(p: &mut ChildSpawnerCommands, image: Handle<Image>) {
    p.spawn((
        Node {
            width: px(118),
            height: px(188),
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.235, 0.165, 0.115)),
        BorderColor::all(Color::srgb(0.58, 0.39, 0.2)),
        RelativeCursorPosition::default(),
        Turntable {
            angle: -0.45,
            target: -0.45,
        },
        children![(
            ImageNode::new(image),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            }
        )],
    ));
}

fn turn(
    page: Res<Page>,
    session: Res<GameSession>,
    content: Res<ContentDatabase>,
    mut previous_back: Local<Option<String>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    menu: Res<crate::pointer::Menu>,
    mut feedback: ResMut<crate::cursor::Feedback>,
    panel: Single<(&RelativeCursorPosition, &mut Turntable)>,
) {
    if *page != Page::Gear {
        return;
    }
    let (cursor, mut dial) = panel.into_inner();
    // Follow confirmed equipment changes, including swaps made from the pack.
    // Keep the player's chosen angle on subsequent visits to the same outfit.
    let back = session.state.worn.iter().find(|id| {
        content
            .game
            .equipment(id)
            .is_some_and(|e| e.slot == crate::content::EquipmentSlot::Back)
    });
    if previous_back.as_ref() != back {
        *previous_back = back.cloned();
        let desired = if back.is_some() {
            std::f32::consts::PI
        } else {
            -0.45
        };
        let delta = desired - dial.target;
        dial.target += delta.sin().atan2(delta.cos());
    }
    if cursor.cursor_over() && menu.root.is_none() && !menu.consumed {
        feedback.interactive = true;
        feedback.hint = Some("Rotate character  /  Right-click to turn back".into());
        let step = i32::from(mouse.just_pressed(MouseButton::Left))
            - i32::from(mouse.just_pressed(MouseButton::Right));
        dial.target += step as f32 * std::f32::consts::FRAC_PI_2;
    }
    dial.angle += (dial.target - dial.angle) * (1. - (-14. * time.delta_secs()).exp());
}

fn follow(
    mut commands: Commands,
    page: Res<Page>,
    dial: Single<&Turntable>,
    player: Single<(Entity, &Transform), (With<Player>, Without<PortraitCamera>)>,
    camera: Single<(&mut Camera, &mut Transform), With<PortraitCamera>>,
    children: Query<&Children>,
    untagged: Query<(), (With<Mesh3d>, Without<RenderLayers>)>,
) {
    let (mut camera, mut view) = camera.into_inner();
    let open = *page == Page::Gear;
    if camera.is_active != open {
        camera.is_active = open;
    }
    if !open {
        return;
    }
    let (root, actor) = *player;
    // Scene assets arrive asynchronously, including equipment added while open.
    for entity in children.iter_descendants(root) {
        if untagged.contains(entity) {
            commands
                .entity(entity)
                .insert(RenderLayers::layer(0).with(PORTRAIT));
        }
    }
    let center = actor.translation + Vec3::Y * 1.16;
    let offset = actor.rotation * Quat::from_rotation_y(dial.angle) * Vec3::new(0., 0.55, 4.);
    *view = Transform::from_translation(center + offset).looking_at(center, Vec3::Y);
}
