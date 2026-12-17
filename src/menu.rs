use bevy::{
    asset::asset_value,
    image::TextureAtlasTemplate,
    prelude::*,
    ui::Pressed,
    ui_widgets::{
        Activate, Button, Slider, SliderRange, SliderStep, SliderThumb, SliderValue, TrackClick,
        ValueChange,
    },
};

use crate::{
    GameState::{self, Menu},
    SoundEffects,
};

pub struct MenuPlugin;

#[derive(SubStates, Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
#[source(GameState = GameState::Menu)]
enum MenuPage {
    #[default]
    Main,
    Settings,
}

#[derive(Component, Clone, Copy)]
enum VolumeControl {
    Background,
    SFX,
}

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<MenuPage>()
            .add_systems(OnEnter(MenuPage::Main), main_menu_scene.spawn())
            .add_systems(OnEnter(GameState::GameOver), game_over_menu_scene.spawn())
            .add_systems(OnEnter(MenuPage::Settings), settings_menu_scene.spawn())
            .add_systems(Update, (update_button_visuals, play_button_sound));
    }
}

fn main_menu_scene() -> impl Scene {
    bsn! {
        DespawnOnExit::<MenuPage>(MenuPage::Main)
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(16)
        }
        Children [
            @button("Play")
            on(|_: On<Activate>, mut next_state: ResMut<NextState<GameState>>|
                next_state.set(GameState::Play)
            )
            --
            @button("Settings")
            on(|_: On<Activate>, mut next_state: ResMut<NextState<MenuPage>>|
                next_state.set(MenuPage::Settings)
            )
            --
            @button("Quit")
            on(|_: On<Activate>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            }
            )
        ]
    }
}

fn settings_menu_scene() -> impl Scene {
    bsn! {
        DespawnOnExit::<MenuPage>(MenuPage::Settings)
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(16)
        }
        Children [
            Text("Sound")
            TextFont {
                font_size: FontSize::Px(32.0),
                font_smoothing: FontSmoothing::None,
            }
            --
            @volume_slider("Background", VolumeControl::Background, 0.5)
            --
            @volume_slider("SFX", VolumeControl::SFX, 0.5)
        ]
    }
}

fn game_over_menu_scene() -> impl Scene {
    bsn! {
        DespawnOnExit::<GameState>(GameState::GameOver)
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(32)
        }
        Children [
            @button("Restart")
            on(|_: On<Activate>, mut next_state: ResMut<NextState<GameState>>|
                next_state.set(GameState::Play)
            )
            --
            @button("Main Menu")
            on(|_: On<Activate>, mut next_state: ResMut<NextState<GameState>>|
                next_state.set(GameState::Menu)
            )
        ]
    }
}

fn button(text: &str) -> impl Scene {
    bsn! {
        Button
        Node {
            width: px(264),
            height: px(96),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        ImageNode {
            image: "button.png",
            texture_atlas: {TextureAtlasTemplate {
                layout: asset_value(TextureAtlasLayout::from_grid(UVec2::new(124, 48), 2, 1, None, None)),
                index: 0
            }}

        }
        //BoxShadow(vec![
         //   ShadowStyle {
          //      color: Color::BLACK.with_alpha(0.2),
           //     x_offset: px(-6),
            //    y_offset: px(12),
             //   blur_radius: px(0),
              //  spread_radius: px(-16),
               // ..default()
            //}
        //])
        Children [
            Text(text)
            Node {
                position_type: PositionType::Relative,
                top: px(0),
            }
            TextFont {
                font_size: FontSize::Px(32.0),
                font_smoothing: FontSmoothing::None,
            }
        ]

    }
}

fn volume_slider(text: &str, control: VolumeControl, value: f32) -> impl Scene {
    bsn! {
        Node {
            display: Display::Block
        }
        Children [
            Text(text)
            TextFont {
                font_size: FontSize::Px(16.0),
                font_smoothing: FontSmoothing::None,
            }
            --
            control
            Slider {
                track_click: TrackClick::Snap
            }
            SliderRange::new(0.0, 1.0)
            SliderStep(0.01)
            SliderValue(value)
            Node {
                width: px(200),
                height: px(16)
            }
            BackgroundColor(Color::srgb(0.2, 0.2, 0.2))
            on(change_volume)
            Children [
                SliderThumb
                Node {
                    position_type: PositionType::Absolute,
                    width: px(16),
                    height: px(16),
                    left: px(value * 184.0)
                }
                BackgroundColor(Color::WHITE)
            ]
        ]
    }
}

fn change_volume(_: On<ValueChange<f32>>) {}

fn update_button_visuals(
    buttons: Query<(&mut ImageNode, Has<Pressed>, &Children), With<Button>>,
    mut labels: Query<&mut Node, With<Text>>,
) {
    for (mut image, pressed, children) in buttons {
        if let Some(atlas) = image.texture_atlas.as_mut() {
            atlas.index = if pressed { 1 } else { 0 };
        }

        for child in children.iter() {
            if let Ok(mut node) = labels.get_mut(child) {
                node.top = px(if pressed { 2.0 } else { 0.0 });
            }
        }
    }
}

fn play_button_sound(
    buttons: Query<Entity, (With<Button>, Added<Pressed>)>,
    sound_effects: Res<SoundEffects>,
    mut cmd: Commands,
) {
    for _ in &buttons {
        cmd.spawn(sound_effects.click.play_new());
    }
}
