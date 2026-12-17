use bevy::prelude::*;

pub struct SoundPlugin;

#[derive(Resource)]
pub struct SoundEffects {
    pub flap: SoundEffect,
    pub click: SoundEffect,
    pub crash: SoundEffect,
    pub point: SoundEffect,
}

#[derive(Resource)]
pub struct BackgroundTracks {
    tracks: Vec<Handle<AudioSource>>,
}

pub struct SoundEffect {
    handle: Handle<AudioSource>,
    volume: f32,
}

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SoundEffects>()
            .init_resource::<BackgroundTracks>();
    }
}

impl FromWorld for SoundEffects {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let sound = |volume, src| SoundEffect {
            handle: assets.load(src),
            volume,
        };
        SoundEffects {
            flap: sound(
                0.2,
                "creature-skeleton-attack-weapon-swing-whoosh-light-02.wav",
            ),
            crash: sound(1.0, "crash.wav"),
            click: sound(1.0, "ui-button-cassette-eject-click-fast-heavy-01.wav"),
            point: sound(0.2, "coin.wav"),
        }
    }
}

impl FromWorld for BackgroundTracks {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        BackgroundTracks {
            tracks: vec![assets.load("atmo-forest-birds-strong-wind-01.wav")],
        }
    }
}

impl SoundEffect {
    pub fn play_new(&self) -> impl Bundle {
        (
            AudioPlayer::new(self.handle.clone()),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Despawn,
                volume: bevy::audio::Volume::Linear(self.volume),
                ..default()
            },
        )
    }
}

impl BackgroundTracks {
    pub fn play_next(&self) -> impl Bundle {
        (
            AudioPlayer::new(self.tracks[0].clone()),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Loop,
                volume: bevy::audio::Volume::Linear(0.05),
                ..default()
            },
        )
    }
}
