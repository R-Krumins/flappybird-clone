use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use crate::{CANVAS_SIZE, GROUND_HEIGHT, GameState, pipes::PIPE_SPEED};

pub struct BackgrounPlugin;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct BackgroundMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub color_texture: Handle<Image>,
    #[uniform(2)]
    pub uv_offset: Vec4,
}

#[derive(Component)]
struct ScrollSpeed(f32);

impl Plugin for BackgrounPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<BackgroundMaterial>::default())
            .add_systems(Startup, spawn_background)
            .add_systems(Update, scroll_background.run_if(in_state(GameState::Play)));
    }
}

fn spawn_background(
    mut cmd: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<BackgroundMaterial>>,
) {
    cmd.spawn(
        (Sprite {
            image: assets.load("background.png"),
            ..default()
        }),
    );

    // MIDGROUND
    cmd.spawn((
        Transform::from_xyz(0.0, 0.0, 1.0),
        Mesh2d(meshes.add(Rectangle::new(CANVAS_SIZE.x, CANVAS_SIZE.y))),
        MeshMaterial2d(
            materials.add(BackgroundMaterial {
                uv_offset: Vec4::ZERO,
                color_texture: assets
                    .load_builder()
                    .with_settings(|setttings: &mut ImageLoaderSettings| {
                        setttings
                            .sampler
                            .get_or_init_descriptor()
                            .set_address_mode(ImageAddressMode::Repeat);
                    })
                    .load("midground.png"),
            }),
        ),
        ScrollSpeed(0.3),
    ));

    // FOREGROUND
    cmd.spawn((
        Transform::from_xyz(0.0, -CANVAS_SIZE.y / 2.0 + GROUND_HEIGHT / 2.0, 4.0),
        Mesh2d(meshes.add(Rectangle::new(CANVAS_SIZE.x, GROUND_HEIGHT))),
        MeshMaterial2d(
            materials.add(BackgroundMaterial {
                uv_offset: Vec4::ZERO,
                color_texture: assets
                    .load_builder()
                    .with_settings(|setttings: &mut ImageLoaderSettings| {
                        setttings
                            .sampler
                            .get_or_init_descriptor()
                            .set_address_mode(ImageAddressMode::Repeat);
                    })
                    .load("ground.png"),
            }),
        ),
        ScrollSpeed(1.0),
    ));
}

// fn scroll_ground(time: Res<Time>, mut materials: ResMut<Assets<BackgroundMaterial>>) {
//     let delta = PIPE_SPEED * time.delta_secs() / CANVAS_SIZE.x;
//     for (_, material) in materials.iter_mut() {
//         material.uv_offset.x = (material.uv_offset.x + delta).rem_euclid(1.0);
//     }
// }

fn scroll_background(
    time: Res<Time>,
    layers: Query<(&ScrollSpeed, &MeshMaterial2d<BackgroundMaterial>)>,
    mut materials: ResMut<Assets<BackgroundMaterial>>,
) {
    for (speed, handle) in &layers {
        let Some(mut material) = materials.get_mut(&handle.0) else {
            continue;
        };

        let delta = PIPE_SPEED * time.delta_secs() / CANVAS_SIZE.x * speed.0;
        material.uv_offset.x = (material.uv_offset.x + delta).rem_euclid(1.0);
    }
}

impl Material2d for BackgroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "background.wesl".into()
    }

    fn alpha_mode(&self) -> bevy::sprite_render::AlphaMode2d {
        AlphaMode2d::Blend
    }
}
