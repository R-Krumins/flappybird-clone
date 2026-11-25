use bevy::{
    camera::ScalingMode,
    prelude::*,
    remote::{RemotePlugin, http::RemoteHttpPlugin},
};

use crate::background::BackgrounPlugin;
use crate::pipes::PipesPlugin;

pub const CANVAS_SIZE: Vec2 = Vec2::new(480.0, 270.0);
pub const PLAYER_SIZE: f32 = 25.0;
pub const PLAYER_START_POS: Vec3 = Vec3::new(-CANVAS_SIZE.x / 4.0, 0.0, 5.0);
pub const GROUND_HEIGHT: f32 = 16.0;

mod background;
mod pipes;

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
        .add_plugins((PipesPlugin, BackgrounPlugin))
        .add_systems(Startup, (setup, spawn_bird, setup_gizmos))
        .add_systems(PreUpdate, (flap).run_if(in_state(GameState::Play)))
        .add_systems(Update, (apply_gravity, apply_up_velocity).chain())
        .add_systems(
            Update,
            (
                animate_bird,
                rotate_bird,
                toggle_gizmos,
                tick_restart_timer.run_if(in_state(GameState::GameOver)),
            ),
        )
        .add_systems(
            PostUpdate,
            (check_out_of_bounds).run_if(in_state(GameState::Play)),
        )
        .add_systems(OnEnter(GameState::GameOver), start_restart_timer)
        .add_systems(OnExit(GameState::GameOver), reset_game)
        .add_observer(on_died)
        .add_observer(on_scored)
        .run();
}

#[derive(States, Clone, Eq, PartialEq, Hash, Debug, Default)]
enum GameState {
    #[default]
    Play,
    GameOver,
}
#[derive(Resource)]
struct Score(u32);

#[derive(Resource)]
struct RestartTimer(Timer);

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

fn setup(mut cmd: Commands) {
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
) {
    if input.just_pressed(KeyCode::Space) || mouse.just_pressed(MouseButton::Left) {
        player_up_velocity.0 = 200.0;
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
    if player.translation.y < -CANVAS_SIZE.y / 2.0 - PLAYER_SIZE
        || player.translation.y > CANVAS_SIZE.y / 2.0 + PLAYER_SIZE
    {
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

fn on_died(_: On<DiedEvent>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::GameOver);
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
        next_state.set(GameState::Play);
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
) {
    score.0 += 1;
    score_display.0 = score.0.to_string();
}

fn setup_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    config.enabled = false;
}

fn rotate_bird(mut player: Single<(&mut Transform, &UpVelocity), With<Player>>) {
    let calculated_velocity = Vec2::new(pipes::PIPE_SPEED, player.1.0 * 0.3);
    player.0.rotation = Quat::from_rotation_z(calculated_velocity.to_angle());
}
