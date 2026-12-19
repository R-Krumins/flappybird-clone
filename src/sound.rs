use bevy::{audio::Volume, prelude::*};

pub struct SoundPlugin;

#[derive(Event, Clone, Copy)]
pub enum PlaySfx {
    Crash,
    Click,
    Flap,
    Score,
}

#[derive(Event, Clone, Copy)]
pub enum PlayMusic {
    Track1,
}

#[derive(Resource)]
struct AudioAssets {
    crash: Handle<AudioSource>,
    click: Handle<AudioSource>,
    flap: Handle<AudioSource>,
    score: Handle<AudioSource>,
    bg_track_1: Handle<AudioSource>,
}

#[derive(Resource)]
pub struct SoundSettings {
    pub music: f32,
    pub sfx: f32,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            music: 0.5,
            sfx: 0.8,
        }
    }
}

#[derive(Component, Clone, Copy)]
pub enum AudioChannel {
    Music,
    Sfx,
}

#[derive(Component)]
struct BackgroundMusic;

#[derive(Component)]
struct BaseVolume(Volume);

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SoundSettings::default())
            .add_systems(PreStartup, load_audio)
            .add_systems(
                PostUpdate,
                update_volumes.run_if(resource_changed::<SoundSettings>),
            )
            .add_observer(play_sfx)
            .add_observer(play_music);
    }
}

fn load_audio(mut cmd: Commands, assets: Res<AssetServer>) {
    cmd.insert_resource(AudioAssets {
        crash: assets.load("crash.wav"),
        click: assets.load("ui-button-cassette-eject-click-fast-heavy-01.wav"),
        flap: assets.load("creature-skeleton-attack-weapon-swing-whoosh-light-02.wav"),
        score: assets.load("coin.wav"),
        bg_track_1: assets.load("atmo-forest-birds-strong-wind-01.wav"),
    });
}

fn play_sfx(
    e: On<PlaySfx>,
    assets: Res<AudioAssets>,
    settings: Res<SoundSettings>,
    mut cmd: Commands,
) {
    use PlaySfx::*;
    let requested_sfx = *e.event();
    let (source, decibels, speed) = match requested_sfx {
        Crash => (&assets.crash, 0.0, 1.0),
        Click => (&assets.click, 0.0, 1.0),
        Flap => (&assets.flap, -10.0, rand::random_range(0.90..=1.05)),
        Score => (&assets.score, 0.0, rand::random_range(0.95..=1.05)),
    };

    let volume = settings.volume(AudioChannel::Sfx, Volume::Decibels(decibels));

    cmd.spawn((
        AudioPlayer::new(source.clone()),
        PlaybackSettings::DESPAWN
            .with_volume(volume)
            .with_speed(speed),
        AudioChannel::Sfx,
        BaseVolume(volume),
    ));
}

fn play_music(
    e: On<PlayMusic>,
    assets: Res<AudioAssets>,
    settings: Res<SoundSettings>,
    currently_playing: Query<Entity, With<BackgroundMusic>>,
    mut cmd: Commands,
) {
    for entity in currently_playing {
        cmd.entity(entity).despawn();
    }

    use PlayMusic::*;
    let requested_music = *e.event();
    let (source, decibels) = match requested_music {
        Track1 => (&assets.bg_track_1, 0.0),
    };

    let volume = settings.volume(AudioChannel::Music, Volume::Decibels(decibels));

    cmd.spawn((
        AudioPlayer::new(source.clone()),
        PlaybackSettings::LOOP.with_volume(volume),
        AudioChannel::Music,
        BackgroundMusic,
        BaseVolume(volume),
    ));
}

fn update_volumes(
    settings: Res<SoundSettings>,
    mut audio: Query<(
        &mut PlaybackSettings,
        &AudioChannel,
        &BaseVolume,
        Option<&mut AudioSink>,
    )>,
) {
    for (mut playback, channel, base_volume, sink) in &mut audio {
        let volume = settings.volume(*channel, base_volume.0);

        // Audio that hasn't started playing yet.
        playback.volume = volume;

        // Audio that is already playing.
        if let Some(mut sink) = sink {
            sink.set_volume(volume);
        }
    }
}

impl SoundSettings {
    fn volume(&self, channel: AudioChannel, base: Volume) -> Volume {
        let channel_volume = match channel {
            AudioChannel::Music => self.music,
            AudioChannel::Sfx => self.sfx,
        };

        base * Volume::Linear(channel_volume.powi(2))
    }

    pub fn set_volume(&mut self, channel: AudioChannel, mut value: f32) {
        value = value.clamp(0.0, 1.0);
        match channel {
            AudioChannel::Music => self.music = value,
            AudioChannel::Sfx => self.sfx = value,
        }
    }
}
