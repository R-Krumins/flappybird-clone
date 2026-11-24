use std::time::Duration;

use bevy::{
    color::palettes::css::{BLUE, RED},
    image::ImageLoaderSettings,
    prelude::*,
    sprite::Anchor,
    time::common_conditions::on_timer,
};

use crate::{CANVAS_SIZE, GameState, PLAYER_SIZE};

pub struct PipesPlugin;

const PIPE_SIZE: Vec2 = Vec2::new(32., CANVAS_SIZE.y);
const PIPE_GAP_SIZE: f32 = 100.0;
pub const PIPE_SPEED: f32 = 100.0;

#[derive(Component, Reflect)]
struct Pipe;

#[derive(Component)]
struct PipeColumn;

#[derive(Component)]
struct ScoreZone;

impl Plugin for PipesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_pipes.run_if(on_timer(Duration::from_millis(1000))),
                move_pipes,
                check_column_collisions.after(crate::check_out_of_bounds),
                despawn_pipes.run_if(on_timer(Duration::from_millis(1000))),
            )
                .chain()
                .run_if(in_state(GameState::Play)),
        )
        .add_systems(OnExit(GameState::GameOver), clear_pipes);
    }
}

fn spawn_pipes(mut cmd: Commands, assets: Res<AssetServer>, time: Res<Time>) {
    let image: Handle<Image> = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings
                .sampler
                .get_or_init_descriptor()
                .set_filter(bevy::image::ImageFilterMode::Nearest);
        })
        .load("pipe.png");

    let image_mode = SpriteImageMode::Sliced(TextureSlicer {
        border: BorderRect::axes(8., 19.),
        center_scale_mode: SliceScaleMode::Stretch,
        ..default()
    });

    let gap_y_pos = (time.elapsed_secs() * 4.2309875).sin() * CANVAS_SIZE.y / 4.;

    cmd.spawn((
        PipeColumn,
        ScoreZone,
        Transform::from_xyz(CANVAS_SIZE.x / 2.0 + 50.0, gap_y_pos, 1.0),
        Visibility::Visible,
        children![
            (
                Pipe,
                Sprite {
                    image: image.clone(),
                    image_mode: image_mode.clone(),
                    custom_size: Some(PIPE_SIZE),
                    ..default()
                },
                Anchor::TOP_CENTER,
                Transform::from_xyz(0.0, -PIPE_GAP_SIZE / 2.0, 1.0),
            ),
            (
                Pipe,
                Sprite {
                    image,
                    image_mode,
                    custom_size: Some(PIPE_SIZE),
                    flip_y: true,
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, PIPE_GAP_SIZE / 2.0, 1.0),
            ),
        ],
    ));
}

fn move_pipes(mut columns: Query<&mut Transform, With<PipeColumn>>, time: Res<Time>) {
    for mut column in &mut columns {
        column.translation.x -= PIPE_SPEED * time.delta_secs();
    }
}

fn despawn_pipes(mut cmd: Commands, pipes: Query<(Entity, &Transform), With<PipeColumn>>) {
    for (entity, tranform) in pipes {
        if tranform.translation.x < -CANVAS_SIZE.x / 2.0 {
            cmd.entity(entity).despawn();
        }
    }
}

fn clear_pipes(mut cmd: Commands, columns: Query<Entity, With<PipeColumn>>) {
    for column in columns {
        cmd.entity(column).despawn();
    }
}

fn check_column_collisions(
    mut cmd: Commands,
    player: Single<&Transform, With<crate::Player>>,
    columns: Query<(Entity, &Transform, Option<&ScoreZone>), With<PipeColumn>>,
    mut gizmos: Gizmos,
) {
    const MERCY: f32 = PLAYER_SIZE * 0.15;
    let bird = BoundingCircle::new(player.translation.xy(), PLAYER_SIZE / 2.0 - MERCY);

    gizmos.circle_2d(player.translation.xy(), PLAYER_SIZE / 2.0 - MERCY, RED);

    let half_pipe = PIPE_SIZE / 2.0;
    let offset = PIPE_GAP_SIZE / 2.0 + half_pipe.y;

    for (entity, transform, score_zone) in &columns {
        let position = transform.translation.xy();

        let top = Aabb2d::new(position + Vec2::Y * offset, half_pipe);
        let middle = Aabb2d::new(position, Vec2::new(2.0, PIPE_GAP_SIZE / 2.0));
        let bottom = Aabb2d::new(position - Vec2::Y * offset, half_pipe);

        gizmos.rect_2d(
            (middle.min + middle.max) / 2.0,
            middle.max - middle.min,
            BLUE,
        );

        gizmos.rect_2d((top.min + top.max) / 2.0, top.max - top.min, RED);

        gizmos.rect_2d(
            (bottom.min + bottom.max) / 2.0,
            bottom.max - bottom.min,
            RED,
        );

        if bird.intersects(&top) || bird.intersects(&bottom) {
            cmd.trigger(crate::DiedEvent);
            break;
        }

        if bird.intersects(&middle) && score_zone.is_some() {
            cmd.entity(entity).remove::<ScoreZone>();
            cmd.trigger(crate::ScoredEvent);
        }
    }
}
