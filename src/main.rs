mod actions;
#[cfg(target_arch = "wasm32")]
mod browser;
mod character;
mod chart;
mod chat;
mod content;
mod crowd;
mod cursor;
mod game;
mod ground_ui;
mod guidance;
mod inventory;
mod lighting;
mod motion;
mod music;
mod navigation;
mod network;
mod pointer;
mod protocol;
mod scroll;
mod sparring;
mod ui;
mod world;
mod xp;

use bevy::prelude::*;
use content::{ContentDatabase, load_definitions};
use game::GamePlugin;
use network::NetworkPlugin;
use ui::UiPlugin;
use world::WorldPlugin;

fn main() {
    let plugins = DefaultPlugins.build();
    // Consecutive window captures on Metal intermittently returned blank textures.
    #[cfg(target_os = "macos")]
    let plugins = plugins.disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>();
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.64, 0.78, 0.83)))
        .add_plugins(
            plugins
                .set(AssetPlugin {
                    #[cfg(target_arch = "wasm32")]
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    #[cfg(not(target_arch = "wasm32"))]
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Siamscape | Krung Thep Sape".into(),
                        #[cfg(target_arch = "wasm32")]
                        canvas: Some("#game".into()),
                        #[cfg(target_arch = "wasm32")]
                        fit_canvas_to_parent: true,
                        resolution: (1440, 900).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(character::install)
        .add_plugins(cursor::install)
        .add_systems(Update, ground_ui::draw)
        .add_plugins(chat::install)
        .add_plugins(music::install)
        .add_plugins(lighting::install)
        .add_plugins(sparring::install)
        .init_resource::<ContentDatabase>()
        .add_plugins((WorldPlugin, GamePlugin, NetworkPlugin, UiPlugin))
        .add_systems(Startup, load_definitions);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, capture);
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Update, fit_hud)
        .add_plugins(browser::install);
    app.run();
}

#[cfg(target_arch = "wasm32")]
fn fit_hud(window: Single<&Window>, mut scale: ResMut<UiScale>) {
    let factor = (window.width() / 1200.)
        .min(window.height() / 780.)
        .clamp(0.45, 1.);
    if scale.0 != factor {
        scale.0 = factor;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn capture(
    mut commands: Commands,
    time: Res<Time>,
    mut done: Local<u32>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let manual = keys.just_pressed(KeyCode::F12);
    if manual
        || (*done < 5
            && time.elapsed_secs() > 4.0 * (*done + 1) as f32
            && std::env::var_os("SIAMSCAPE_CAPTURE").is_some())
    {
        let path = if manual {
            "target/market.png".to_owned()
        } else {
            *done += 1;
            format!("target/market-{}.png", *done)
        };
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}
