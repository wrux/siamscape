use crate::{
    content::{ContentDatabase, GameDefinitions},
    game::GameSession,
    pointer::Choice,
    protocol::PlayerGameState,
};
use bevy::{audio::Volume, prelude::*};

pub fn install(app: &mut App) {
    app.init_resource::<Music>()
        .add_systems(PostUpdate, station_sounds)
        .add_systems(Update, (play, refresh).chain().after(crate::pointer::point));
}

#[derive(Clone, Copy)]
pub enum Control {
    Song(usize),
    Shuffle,
    Volume,
    Stop,
}

#[derive(Resource, Default)]
pub struct Music {
    current: Option<usize>,
    shuffle: bool,
    volume: usize,
    paused: bool,
    seconds: Option<u64>,
    failed: Option<usize>,
}

#[derive(Component)]
enum Caption {
    Title,
    Track(usize),
    Shuffle,
    Volume,
}

const VOLUMES: [u8; 4] = [30, 60, 10, 0];

#[derive(Component)]
struct Chime(f64);

fn station_sounds(
    mut commands: Commands,
    assets: Res<AssetServer>,
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    music: Res<Music>,
    time: Res<Time>,
    listener: Single<&Transform, With<crate::game::Player>>,
    playing: Query<(Entity, &Chime)>,
    mut heard: Local<std::collections::HashSet<String>>,
) {
    // Despawn manually if loading failed or the machine has no output device.
    for (entity, chime) in &playing {
        if time.elapsed_secs_f64() >= chime.0 || VOLUMES[music.volume] == 0 {
            commands.entity(entity).despawn();
        }
    }
    heard.retain(|id| {
        session
            .work
            .iter()
            .any(|w| w.owner.is_none() && &w.object_id == id)
    });
    for w in session.work.iter().filter(|w| w.owner.is_none()) {
        if heard.contains(&w.object_id) {
            continue;
        }
        let Some(def) = db
            .game
            .interactions
            .iter()
            .find(|d| d.id == w.interaction_id)
        else {
            continue;
        };
        let Some(file) = &def.recovery_sound else {
            continue;
        };
        heard.insert(w.object_id.clone());
        // Loading into an already ringing courtyard shouldn't replay old notes.
        if w.remaining < def.recovery_ms as f32 / 1000. - 0.45 {
            continue;
        }
        let Some(obj) = db.world.objects.iter().find(|o| o.id == w.object_id) else {
            continue;
        };
        let distance = listener
            .translation
            .distance(Vec3::from_array(obj.position));
        let gain = (1. - distance / 20.).max(0.) * f32::from(VOLUMES[music.volume]) / 100.;
        if gain > 0. {
            commands.spawn((
                Chime(time.elapsed_secs_f64() + 6.),
                AudioPlayer::new(assets.load(file.clone())),
                PlaybackSettings::ONCE.with_volume(Volume::Linear(gain)),
            ));
        }
    }
}

fn available(game: &GameDefinitions, state: &PlayerGameState, i: usize) -> bool {
    game.music.get(i).is_some_and(|song| {
        song.stamp
            .as_ref()
            .is_none_or(|id| state.diary_stamps.contains(id))
    })
}

impl Control {
    pub fn locked_task(self, game: &GameDefinitions, state: &PlayerGameState) -> Option<usize> {
        let Self::Song(i) = self else { return None };
        let id = game.music.get(i)?.stamp.as_ref()?;
        if state.diary_stamps.contains(id) {
            return None;
        }
        game.diary.iter().position(|task| &task.action == id)
    }
}

impl Music {
    pub fn status(&self, game: &GameDefinitions) -> String {
        match self.current.and_then(|i| game.music.get(i)) {
            Some(song) => format!(
                "{}  /  {}  /  {}%",
                song.title,
                if self.paused {
                    "Paused"
                } else if self.shuffle {
                    "Shuffle"
                } else {
                    "Repeat"
                },
                VOLUMES[self.volume]
            ),
            None => "Music player  /  Collect tracks in the city diary".into(),
        }
    }
    pub fn hint(&self, c: Control, game: &GameDefinitions, state: &PlayerGameState) -> String {
        if let Some(index) = c.locked_task(game, state) {
            let task = &game.diary[index];
            return format!("Open city diary  /  {}\n{}", task.city, task.hint);
        }
        match c {
            Control::Song(i) if self.failed == Some(i) => {
                "Audio unavailable  /  Click to retry".into()
            }
            Control::Song(i) if self.current == Some(i) => format!(
                "{} {}",
                if self.paused { "Resume" } else { "Pause" },
                game.music[i].title
            ),
            Control::Song(i) => format!("Repeat {}", game.music[i].title),
            Control::Shuffle => "Play unlocked tracks in random order".into(),
            Control::Stop => "Stop music".into(),
            Control::Volume => format!(
                "Change music and effects to {}%",
                VOLUMES[(self.volume + 1) % VOLUMES.len()]
            ),
        }
    }
    pub fn panel(
        &self,
        commands: &mut Commands,
        assets: &AssetServer,
        session: &GameSession,
        game: &GameDefinitions,
        bounds: Vec2,
        cursor: Vec2,
    ) -> Entity {
        use crate::ui::{CREAM, lettering};
        use bevy::ui::RelativeCursorPosition;
        let width = 332.;
        let height = 91. + game.music.len() as f32 * 39.;
        let gold = Color::srgb(1., 0.81, 0.43);
        let green = Color::srgb(0.48, 0.92, 0.71);
        let muted = Color::srgb(0.78, 0.66, 0.54);
        let state = &session.state;

        let row = Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            height: px(35),
            ..default()
        };
        let button = |choice: Choice, text: &str, color: Color| {
            (
                choice,
                RelativeCursorPosition::default(),
                BackgroundColor(Color::NONE),
                Node {
                    padding: UiRect::all(px(5)),
                    ..default()
                },
                lettering(assets, text, 16., color, true),
            )
        };
        commands
            .spawn((
                GlobalZIndex(100),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(width),
                    height: px(height),
                    left: px((cursor.x - width * 0.65).clamp(0., (bounds.x - width).max(0.))),
                    top: px((cursor.y - height - 22.).clamp(0., (bounds.y - height).max(0.))),
                    border: UiRect::all(px(2)),
                    padding: UiRect::axes(px(10), px(6)),
                    row_gap: px(4),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.095, 0.065)),
                BorderColor::all(gold),
            ))
            .with_children(|panel| {
                panel.spawn((
                    row.clone(),
                    children![
                        (Caption::Title, lettering(assets, "", 19., gold, true)),
                        button(Choice::Cancel, "Close [Esc]", CREAM)
                    ],
                ));
                for (i, song) in game.music.iter().enumerate() {
                    panel.spawn((
                        Choice::Music(Control::Song(i)),
                        RelativeCursorPosition::default(),
                        BackgroundColor(Color::NONE),
                        Node {
                            column_gap: px(10),
                            padding: UiRect::horizontal(px(6)),
                            border: UiRect::bottom(px(1)),
                            ..row.clone()
                        },
                        BorderColor::all(Color::srgb(0.38, 0.26, 0.16)),
                        children![
                            (
                                ImageNode::new(assets.load(song.icon.clone())),
                                Node {
                                    width: px(28),
                                    height: px(28),
                                    ..default()
                                }
                            ),
                            (
                                lettering(
                                    assets,
                                    &song.title,
                                    17.,
                                    if available(game, state, i) {
                                        CREAM
                                    } else {
                                        muted
                                    },
                                    true
                                ),
                                Node {
                                    margin: UiRect::right(Val::Auto),
                                    ..default()
                                }
                            ),
                            (Caption::Track(i), lettering(assets, "", 15., green, true))
                        ],
                    ));
                }
                panel.spawn((
                    row,
                    children![
                        (
                            Caption::Shuffle,
                            button(Choice::Music(Control::Shuffle), "Shuffle", gold)
                        ),
                        (
                            Caption::Volume,
                            button(Choice::Music(Control::Volume), "", CREAM)
                        ),
                        button(Choice::Music(Control::Stop), "Stop", gold)
                    ],
                ));
            })
            .id()
    }
    pub fn select(
        &mut self,
        c: Control,
        game: &GameDefinitions,
        state: &PlayerGameState,
        seed: usize,
    ) {
        match c {
            Control::Song(i) => {
                if available(game, state, i) {
                    if self.current == Some(i) {
                        self.paused = !self.paused;
                        return;
                    }
                    self.current = Some(i);
                    self.shuffle = false;
                } else {
                    return;
                }
            }
            Control::Stop => {
                self.current = None;
                self.shuffle = false;
            }
            Control::Volume => {
                self.volume = (self.volume + 1) % VOLUMES.len();
                return;
            }
            Control::Shuffle => {
                let mut pool: Vec<_> = (0..game.music.len())
                    .filter(|&i| available(game, state, i))
                    .collect();
                if pool.len() > 1 {
                    pool.retain(|&i| Some(i) != self.current);
                }
                self.current = if pool.is_empty() {
                    None
                } else {
                    Some(pool[seed % pool.len()])
                };
                self.shuffle = self.current.is_some();
            }
        }
        self.failed = None;
        self.seconds = None;
        self.paused = false;
    }
}

#[derive(Component)]
struct Playing(usize, f64);

fn refresh(
    music: Res<Music>,
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    mut captions: Query<(&Caption, &mut Text, &mut TextColor)>,
) {
    if captions.is_empty()
        || !(music.is_changed()
            || session.is_changed()
            || captions.iter_mut().any(|(_, text, _)| text.is_added()))
    {
        return;
    }
    let gold = Color::srgb(1., 0.81, 0.43);
    let green = Color::srgb(0.48, 0.92, 0.71);
    let muted = Color::srgb(0.78, 0.66, 0.54);
    for (caption, mut text, mut tint) in &mut captions {
        let (label, color) = match *caption {
            Caption::Title => {
                let count = (0..db.game.music.len())
                    .filter(|&i| available(&db.game, &session.state, i))
                    .count();
                (
                    format!("Music player    {count} / {}", db.game.music.len()),
                    gold,
                )
            }
            Caption::Volume => (
                format!("Volume  {}%", VOLUMES[music.volume]),
                crate::ui::CREAM,
            ),
            Caption::Shuffle => ("Shuffle".into(), if music.shuffle { green } else { gold }),
            Caption::Track(i) if !available(&db.game, &session.state, i) => ("Diary".into(), muted),
            Caption::Track(i) if music.failed == Some(i) => ("Retry".into(), gold),
            Caption::Track(i) if music.current == Some(i) => match music.seconds {
                Some(t) => (
                    format!(
                        "{}  {}:{:02}",
                        if music.paused { "Resume" } else { "Pause" },
                        t / 60,
                        t % 60
                    ),
                    gold,
                ),
                None => ("Loading".into(), gold),
            },
            Caption::Track(_) => ("Play".into(), green),
        };
        text.set_if_neq(Text::new(label));
        tint.set_if_neq(TextColor(color));
    }
}

fn play(
    mut commands: Commands,
    assets: Res<AssetServer>,
    db: Res<ContentDatabase>,
    session: Res<GameSession>,
    mut music: ResMut<Music>,
    time: Res<Time>,
    mut players: Query<(
        Entity,
        &Playing,
        &AudioPlayer,
        Option<&mut AudioSink>,
        &mut PlaybackSettings,
    )>,
) {
    if music
        .current
        .is_some_and(|i| !available(&db.game, &session.state, i))
    {
        music.select(Control::Stop, &db.game, &session.state, 0);
    }
    let volume = Volume::Linear(f32::from(VOLUMES[music.volume]) / 100.);
    for (entity, track, source, sink, mut settings) in &mut players {
        if music.current == Some(track.0) {
            let Some(mut sink) = sink else {
                // Missing devices can leave a loaded player without a sink.
                if assets.load_state(source.0.id()).is_failed()
                    || time.elapsed_secs_f64() - track.1 > 12.
                {
                    music.select(Control::Stop, &db.game, &session.state, 0);
                    music.failed = Some(track.0);
                    commands.entity(entity).despawn();
                } else {
                    if settings.volume != volume {
                        settings.volume = volume;
                    }
                    if settings.paused != music.paused {
                        settings.paused = music.paused;
                    }
                }
                return;
            };
            if !sink.empty() {
                if sink.is_paused() != music.paused {
                    sink.toggle_playback();
                }
                if settings.volume != volume {
                    settings.volume = volume;
                    sink.set_volume(volume);
                }
                let seconds = Some(sink.position().as_secs());
                if music.seconds != seconds {
                    music.seconds = seconds;
                }
                return;
            }
            music.seconds = None;
            if music.shuffle {
                music.select(
                    Control::Shuffle,
                    &db.game,
                    &session.state,
                    time.elapsed().as_nanos() as usize,
                );
            }
        }
        commands.entity(entity).despawn();
    }
    if let Some(i) = music.current {
        commands.spawn((
            Playing(i, time.elapsed_secs_f64()),
            AudioPlayer::new(assets.load(db.game.music[i].file.clone())),
            PlaybackSettings::ONCE.with_volume(volume),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn songs() -> GameDefinitions {
        ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap()
    }
    #[test]
    fn unlocked_tracks_follow_existing_diary_and_shuffle_avoids_repeats() {
        let game = songs();
        let mut music = Music::default();
        let mut state = PlayerGameState::default();
        music.select(Control::Song(1), &game, &state, 0);
        assert_eq!(music.current, None);
        music.select(Control::Shuffle, &game, &state, 4);
        assert_eq!(music.current, Some(0));
        state.diary_stamps.insert("pick_tea".into());
        let old: PlayerGameState =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        for seed in 0..10 {
            music.select(Control::Shuffle, &game, &old, seed);
            assert_eq!(
                game.music[music.current.unwrap()].stamp.as_deref(),
                if seed % 2 == 0 {
                    Some("pick_tea")
                } else {
                    None
                }
            );
        }
        music.select(Control::Stop, &game, &old, 0);
        assert_eq!(music.current, None);
        assert!(!music.shuffle);
    }
    #[test]
    fn pause_preserves_shuffle_and_playback_position() {
        let game = songs();
        let state = PlayerGameState::default();
        let mut music = Music::default();
        music.select(Control::Shuffle, &game, &state, 42);
        music.seconds = Some(13);
        for command in [Control::Song(0), Control::Volume, Control::Song(1)] {
            music.select(command, &game, &state, 0);
            assert!(music.paused && music.shuffle);
            assert_eq!(music.current, Some(0));
            assert_eq!(music.seconds, Some(13));
        }
        music.select(Control::Song(0), &game, &state, 0);
        assert!(!music.paused && music.shuffle);
        assert_eq!(music.seconds, Some(13));
        music.select(Control::Stop, &game, &state, 0);
        assert_eq!(music.seconds, None);
        assert!(music.current.is_none() && !music.paused && !music.shuffle);
    }

    #[test]
    fn all_scores_decode_with_the_game_audio_backend() {
        use bevy::audio::Decodable;
        for song in songs().music {
            let bytes = std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("assets")
                    .join(song.file),
            )
            .unwrap();
            let source = AudioSource {
                bytes: bytes.into(),
            };
            let mut peak = 0f32;
            let mut n = 0;
            for sample in source.decoder() {
                peak = peak.max(sample.abs());
                n += 1;
            }
            assert!(
                n > 1_000_000 && peak > 0.1 && peak < 1.0,
                "{}: {n} samples, peak {peak}",
                song.title
            );
        }
    }
}
