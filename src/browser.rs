//! Keep the HTML cover until the first usable frame has been presented.
use crate::network::NetworkClient;
use bevy::{
    prelude::*,
    render::{ExtractSchedule, MainWorld, RenderApp, render_resource::PipelineCache},
    world_serialization::WorldInstance,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn siamBegin();
    fn siamLoading(loaded: u32, total: u32, waiting_for_server: bool);
    fn siamReady();
    fn siamLoadError(path: &str);
}

#[derive(Resource, Default)]
struct Boot {
    pipelines_ready: bool,
    stable_frames: u8,
    elapsed: f64,
}

pub fn install(app: &mut App) {
    app.init_resource::<Boot>()
        .add_systems(PostStartup, || siamBegin())
        .add_systems(Last, check_scene.run_if(resource_exists::<Boot>));
    app.sub_app_mut(RenderApp)
        .add_systems(ExtractSchedule, check_renderer);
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
    time: Res<Time<Real>>,
    client: Res<NetworkClient>,
    server: Res<AssetServer>,
    instances: Res<WorldInstanceSpawner>,
    models: Query<(&WorldAssetRoot, Option<&WorldInstance>)>,
    images: Query<&ImageNode>,
) {
    boot.elapsed += time.delta_secs_f64();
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
    // An unavailable server must not prevent solo play. Online, wait for
    // the first position snapshot so alternate starts open in the right ward.
    let waiting = client.tick.is_none() && boot.elapsed < 5.;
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
