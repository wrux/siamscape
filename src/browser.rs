//! Keep the HTML cover until the first usable frame has been presented.
use crate::network::NetworkClient;
use bevy::camera::RenderTarget;
use bevy::{
    prelude::*,
    render::{ExtractSchedule, MainWorld, RenderApp, render_resource::PipelineCache},
    world_serialization::WorldInstance,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    pub(crate) fn siamRouteStart();
    pub(crate) fn siamRouteEnd(points: usize);
    pub(crate) fn siamGraphics() -> u32;
    pub(crate) fn siamSaveGraphics(mode: u32);
    fn siamCanvasWidth() -> u32;
    fn siamCanvasHeight() -> u32;
    fn siamSceneSize(width: u32, height: u32);
    fn siamBegin();
    fn siamLoading(loaded: u32, total: u32, waiting_for_server: bool);
    fn siamReady();
    fn siamChartOpen(open: bool);
    fn siamLoadError(path: &str);
}

#[derive(Resource, Default)]
struct Boot {
    pipelines_ready: bool,
    stable_frames: u8,
}

pub fn install(app: &mut App) {
    app.init_resource::<Boot>()
        .add_systems(PostStartup, || siamBegin())
        .add_systems(PreUpdate, scene_resolution)
        .add_systems(Last, chart_controls)
        .add_systems(Last, check_scene.run_if(resource_exists::<Boot>));
    app.sub_app_mut(RenderApp)
        .add_systems(ExtractSchedule, check_renderer);
}

fn chart_controls(
    chart: Single<&Node, With<crate::ui::wayfinding::Atlas>>,
    mut was_open: Local<bool>,
) {
    let open = chart.display != Display::None;
    if *was_open != open {
        siamChartOpen(open);
        *was_open = open;
    }
}

fn check_renderer(mut world: ResMut<MainWorld>, cache: Res<PipelineCache>) {
    if let Some(mut boot) = world.get_resource_mut::<Boot>() {
        boot.pipelines_ready = cache.waiting_pipelines().next().is_none();
    }
}

fn loaded<T: Asset>(assets: &AssetServer, handle: &Handle<T>) -> Result<bool, String> {
    // Built-in UI textures do not come from the asset server.
    let Some(path) = handle.path() else {
        return Ok(true);
    };
    match assets.get_load_states(handle.id()) {
        Some((asset, direct, recursive)) => {
            if asset.is_failed() || direct.is_failed() || recursive.is_failed() {
                Err(path.to_string())
            } else {
                Ok(asset.is_loaded() && direct.is_loaded() && recursive.is_loaded())
            }
        }
        None => Ok(false),
    }
}

fn check_scene(
    mut commands: Commands,
    mut boot: ResMut<Boot>,

    client: Res<NetworkClient>,
    server: Res<AssetServer>,
    instances: Res<WorldInstanceSpawner>,
    models: Query<(&WorldAssetRoot, Option<&WorldInstance>)>,
    images: Query<&ImageNode>,
) {
    let mut ready = 0;
    let mut total = 0;
    let models = models.iter().map(|(root, instance)| {
        loaded(&server, &root.0)
            .map(|ok| ok && instance.is_some_and(|id| instances.instance_is_ready(**id)))
    });
    let images = images
        .iter()
        .filter(|image| image.image.path().is_some())
        .map(|image| loaded(&server, &image.image));
    for result in models.chain(images) {
        total += 1;
        match result {
            Ok(true) => ready += 1,
            Ok(false) => (),
            Err(path) => {
                commands.remove_resource::<Boot>();
                siamLoadError(&path);
                return;
            }
        }
    }
    // Never let a signed-in character accumulate unsaved local progress.
    let waiting = client.tick.is_none() || client.position.is_none();
    siamLoading(ready, total, waiting);
    if total == 0 || ready != total || waiting || !boot.pipelines_ready {
        boot.stable_frames = 0;
        return;
    }
    // The extract schedule reports on the preceding render. Give newly
    // spawned meshes time to queue their pipelines before dropping the cover.
    boot.stable_frames += 1;
    if boot.stable_frames >= 4 {
        commands.remove_resource::<Boot>();
        siamReady();
    }
}

// Render the world before compositing it behind the native-resolution HUD.
// Keep the camera's logical viewport in window units so picking, speech and
// player labels continue to share the same coordinate space.
fn scene_resolution(
    mut commands: Commands,
    mut window: Single<&mut Window>,
    graphics: Res<crate::lighting::Graphics>,
    mut images: ResMut<Assets<Image>>,
    view: Single<(&mut RenderTarget, &mut Projection), With<crate::game::FollowCamera>>,
    mut previous: Local<Option<(UVec2, f32, crate::lighting::Graphics)>>,
    mut composite: Local<Option<(Entity, Entity)>>,
) {
    use crate::lighting::Graphics;
    use bevy::{
        camera::ImageRenderTarget, render::render_resource::TextureFormat, ui::FocusPolicy,
    };
    let density = window.scale_factor();
    // On a density change the browser may report a device-pixel content
    // box at the previous scale. Winit uses the new scale for pointer events.
    // Reconcile with the CSS box only on resize, allowing rounding at zoom.
    if previous.is_none_or(|(size, ratio, _)| size != window.physical_size() || ratio != density) {
        let css = UVec2::new(siamCanvasWidth(), siamCanvasHeight());
        let expected = (css.as_vec2() * density).round().as_uvec2();
        if expected.min_element() > 0
            && expected
                .as_vec2()
                .distance(window.physical_size().as_vec2())
                > density.max(2.)
        {
            window
                .resolution
                .set_physical_resolution(expected.x, expected.y);
        }
    }
    let physical = window.physical_size();
    let key = (physical, density, *graphics);
    if *previous == Some(key) || physical.min_element() == 0 {
        return;
    }
    *previous = Some(key);
    let scale = density.min(match *graphics {
        Graphics::Full => density,
        Graphics::Balanced => 1.5,
        Graphics::Fast => 1.,
    });
    let (mut target, mut projection) = view.into_inner();
    if scale == density {
        siamSceneSize(physical.x, physical.y);
        if let Some((camera, backdrop)) = composite.take() {
            commands.entity(camera).despawn();
            commands.entity(backdrop).despawn();
            *target = RenderTarget::default();
            projection.set_changed();
        }
        return;
    }
    let size = (physical.as_vec2() * (scale / density))
        .round()
        .as_uvec2()
        .max(UVec2::ONE);
    siamSceneSize(size.x, size.y);
    let image = images.add(Image::new_target_texture(
        size.x,
        size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    *target = RenderTarget::Image(ImageRenderTarget {
        handle: image.clone(),
        scale_factor: scale,
    });
    projection.set_changed();
    let (_, backdrop) = *composite.get_or_insert_with(|| {
        let camera = commands
            .spawn((
                Camera2d,
                Camera {
                    order: 1,
                    ..default()
                },
                Msaa::Off,
                IsDefaultUiCamera,
            ))
            .id();
        let backdrop = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                FocusPolicy::Pass,
                GlobalZIndex(-100),
            ))
            .id();
        (camera, backdrop)
    });
    commands.entity(backdrop).insert(ImageNode::new(image));
}
