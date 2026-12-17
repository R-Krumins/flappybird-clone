use bevy::{
    audio::Volume,
    camera::ScalingMode,
    prelude::*,
    remote::{RemotePlugin, http::RemoteHttpPlugin},
};

use crate::{background::BackgrounPlugin, menu::MenuPlugin, sound::BackgroundTracks};
use crate::{
    pipes::PipesPlugin,
    sound::{SoundEffects, SoundPlugin},
};

pub const CANVAS_SIZE: Vec2 = Vec2::new(480.0, 270.0);
pub const PLAYER_SIZE: f32 = 25.0;
pub const PLAYER_START_POS: Vec3 = Vec3::new(-CANVAS_SIZE.x / 4.0, 0.0, 5.0);
pub const GROUND_HEIGHT: f32 = 16.0;

mod background;
mod menu;
mod pipes;
mod sound;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(ImagePlugin::default_nearest()),
            RemotePlugin::default(),
            RemoteHttpPlugin::default(),
        ))
        .init_state::<GameState>()
        .insert_resource(Score(0))
        .insert_resource(RestartTimer(Timer::from_seconds(1.3, TimerMode::Once)))
        .add_plugins((MenuPlugin, PipesPlugin, BackgrounPlugin, SoundPlugin))
        .add_systems(Startup, (setup, spawn_bird, setup_gizmos))
        .add_systems(PreUpdate, (flap).run_if(in_state(GameState::Play)))
        .add_systems(
            Update,
            (apply_gravity, apply_up_velocity)
                .chain()
                .run_if(in_state(GameState::Play).or_else(in_state(GameState::Died))),
        )
        .add_systems(
            Update,
            (
                animate_bird,
                rotate_bird,
                toggle_gizmos,
                tick_restart_timer.run_if(in_state(GameState::Died)),
            ),
        )
        .add_systems(
            PostUpdate,
            (check_out_of_bounds).run_if(in_state(GameState::Play)),
        )
        .add_systems(Update, shake_camera)
        .add_systems(OnEnter(GameState::GameOver), start_restart_timer)
        .add_systems(OnExit(GameState::GameOver), reset_game)
        .add_observer(on_died)
        .add_observer(on_scored)
        .run();
}

#[derive(States, Clone, Eq, PartialEq, Hash, Debug, Default)]
enum GameState {
    #[default]
    Menu,
    Play,
    Died,
    GameOver,
}
#[derive(Resource)]
struct Score(u32);

#[derive(Resource)]
struct RestartTimer(Timer);

#[derive(Component)]
struct ScreenShake {
    elapsed: f32,
    origin: Vec3,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Player;

#[derive(Component)]
struct Gravity(f32);

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
struct UpVelocity(f32);

#[derive(Event)]
struct DiedEvent;

#[derive(Event)]
struct ScoredEvent;

#[derive(Component)]
struct ScoreDisplay;

fn setup(mut cmd: Commands, mut font: ResMut<Assets<Font>>, bg_tracks: Res<BackgroundTracks>) {
    font.insert(
        AssetId::<Font>::default(),
        Font::from_bytes(include_bytes!("../assets/font.ttf").to_vec()),
    )
    .unwrap();
    // Camera
    cmd.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMax {
                max_width: CANVAS_SIZE.x,
                max_height: CANVAS_SIZE.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    // Score Display
    cmd.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            ScoreDisplay,
            Text::new("0"),
            TextFont {
                font_size: FontSize::Px(96.0),
                ..default()
            },
        )],
    ));

    cmd.spawn(bg_tracks.play_next());
}

fn spawn_bird(
    mut cmd: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    cmd.spawn((
        Sprite::from_atlas_image(
            assets.load("bird.png"),
            TextureAtlas {
                layout: layouts.add(TextureAtlasLayout::from_grid(
                    UVec2::splat(PLAYER_SIZE as u32),
                    2,
                    1,
                    None,
                    None,
                )),
                index: 0,
            },
        ),
        Transform::default().with_translation(PLAYER_START_POS),
        Player,
        Gravity(500.0),
        UpVelocity::default(),
    ));
}

fn animate_bird(bird: Single<(&mut Sprite, &UpVelocity), With<Player>>) {
    let (mut sprite, up_velocity) = bird.into_inner();
    let Some(atlas) = sprite.texture_atlas.as_mut() else {
        return;
    };

    if up_velocity.0 > 0.0 {
        atlas.index = 1;
    } else {
        atlas.index = 0;
    }
}

fn flap(
    mut player_up_velocity: Single<&mut UpVelocity, With<Player>>,
    input: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sound_effects: Res<SoundEffects>,
    mut cmd: Commands,
) {
    if input.just_pressed(KeyCode::Space) || mouse.just_pressed(MouseButton::Left) {
        player_up_velocity.0 = 200.0;
        cmd.spawn(sound_effects.flap.play_new());
    }
}

fn apply_gravity(query: Query<(&mut UpVelocity, &Gravity), With<Gravity>>, time: Res<Time>) {
    for (mut up_velocity, gravity) in query {
        up_velocity.0 -= gravity.0 * time.delta_secs();
    }
}

fn apply_up_velocity(
    query: Query<(&mut Transform, &UpVelocity), With<UpVelocity>>,
    time: Res<Time>,
) {
    for (mut transform, up_velocity) in query {
        transform.translation.y += up_velocity.0 * time.delta_secs();
    }
}

fn check_out_of_bounds(mut cmd: Commands, player: Single<&Transform, With<Player>>) {
    if player.translation.y < -CANVAS_SIZE.y / 2.0 - PLAYER_SIZE {
        cmd.trigger(DiedEvent);
    }
}

fn reset_game(
    player: Single<(&mut Transform, &mut UpVelocity), With<Player>>,
    mut score: ResMut<Score>,
    mut score_display: Single<&mut Text, With<ScoreDisplay>>,
) {
    let (mut transform, mut up_velocity) = player.into_inner();
    transform.translation = PLAYER_START_POS;
    up_velocity.0 = 0.0;
    score.0 = 0;
    score_display.0 = "0".to_string();
}

fn on_died(
    _: On<DiedEvent>,
    mut next_state: ResMut<NextState<GameState>>,
    sound_effects: Res<SoundEffects>,
    camera: Single<(Entity, &Transform), With<Camera2d>>,
    mut cmd: Commands,
) {
    let (entity, transform) = camera.into_inner();

    // shake camera
    cmd.entity(entity).insert(ScreenShake {
        elapsed: 0.0,
        origin: transform.translation,
    });

    cmd.spawn(sound_effects.crash.play_new());

    next_state.set(GameState::Died);
}

fn shake_camera(
    mut cmd: Commands,
    time: Res<Time>,
    mut cameras: Query<(Entity, &mut Transform, &mut ScreenShake)>,
) {
    const DURATION: f32 = 0.25;
    const STRENGTH: f32 = 2.0;

    for (entity, mut transform, mut shake) in &mut cameras {
        shake.elapsed += time.delta_secs();

        if shake.elapsed >= DURATION {
            transform.translation = shake.origin;
            cmd.entity(entity).remove::<ScreenShake>();
            continue;
        }

        let fade = 1.0 - shake.elapsed / DURATION;
        let t = shake.elapsed;
        let offset = Vec3::new((t * 95.0).sin(), (t * 121.0).sin(), 0.0) * STRENGTH * fade;

        // Offset from the original position so the camera never accumulates drift.
        transform.translation = shake.origin + offset;
    }
}

fn start_restart_timer(mut timer: ResMut<RestartTimer>) {
    timer.0.reset();
}

fn tick_restart_timer(
    time: Res<Time>,
    mut timer: ResMut<RestartTimer>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    timer.0.tick(time.delta());

    if timer.0.just_finished() {
        next_state.set(GameState::GameOver);
    }
}

fn toggle_gizmos(keys: Res<ButtonInput<KeyCode>>, mut store: ResMut<GizmoConfigStore>) {
    if keys.just_pressed(KeyCode::KeyG) {
        let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();

        config.enabled = !config.enabled;
    }
}

fn on_scored(
    _: On<ScoredEvent>,
    mut score_display: Single<&mut Text, With<ScoreDisplay>>,
    mut score: ResMut<Score>,
    sound_effects: Res<SoundEffects>,
    mut cmd: Commands,
) {
    score.0 += 1;
    score_display.0 = score.0.to_string();
    cmd.spawn(sound_effects.point.play_new());
}

fn setup_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.enabled = false;
}

fn rotate_bird(mut player: Single<(&mut Transform, &UpVelocity), With<Player>>) {
    let calculated_velocity = Vec2::new(pipes::PIPE_SPEED, player.1.0 * 0.3);
    player.0.rotation = Quat::from_rotation_z(calculated_velocity.to_angle());
}
