use bevy::audio::Volume;
use bevy::prelude::*;
use rand::Rng;

use super::{Presence, Screen, Step};

const EFFECT_VOLUME: f32 = 0.7;
const MUSIC_VOLUME: f32 = 0.4;

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sound {
    Slash,
    Hit,
    Fed,
    Hurt,
    Throw,
    Stick,
    Jump,
    Land,
    Step,
    Slide,
    Naruto,
    Checkpoint,
    Unlock,
    Groan,
    Fail,
    Confirm,
}

impl Sound {
    fn takes(self) -> &'static [&'static str] {
        match self {
            Self::Slash => &["slash1", "slash2", "slash3"],
            Self::Hit => &["hit"],
            Self::Fed => &["kill"],
            Self::Hurt => &["hurt"],
            Self::Throw => &["throw"],
            Self::Stick => &["stick"],
            Self::Jump => &["jump"],
            Self::Land => &["land"],
            Self::Step => &["step1", "step2", "step3"],
            Self::Slide => &["slide"],
            Self::Naruto => &["ember"],
            Self::Checkpoint => &["shrine"],
            Self::Unlock => &["unlock"],
            Self::Groan => &["groan"],
            Self::Fail => &["death"],
            Self::Confirm => &["ui_ok"],
        }
    }
}

#[derive(Component, Debug)]
struct Music;

pub struct SoundPlugin {
    pub presence: Presence,
}

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sound>();
        if self.presence == Presence::Hidden {
            return;
        }
        app.add_systems(OnEnter(Screen::Title), start_title_music)
            .add_systems(OnEnter(Screen::Playing), start_forest_music)
            .add_systems(Update, play_sounds.in_set(Step::Show));
    }
}

fn start_title_music(
    commands: Commands,
    assets: Res<AssetServer>,
    playing: Query<Entity, With<Music>>,
) {
    change_music(commands, assets, playing, "music_title");
}

fn start_forest_music(
    commands: Commands,
    assets: Res<AssetServer>,
    playing: Query<Entity, With<Music>>,
) {
    change_music(commands, assets, playing, "music_forest");
}

fn change_music(
    mut commands: Commands,
    assets: Res<AssetServer>,
    playing: Query<Entity, With<Music>>,
    track: &str,
) {
    for entity in &playing {
        commands.entity(entity).despawn();
    }
    commands.spawn((
        Music,
        AudioPlayer::new(assets.load(format!("audio/{track}.wav"))),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(MUSIC_VOLUME)),
    ));
}

fn play_sounds(mut commands: Commands, assets: Res<AssetServer>, mut sounds: MessageReader<Sound>) {
    let mut rng = rand::rng();
    for sound in sounds.read() {
        let takes = sound.takes();
        let take = takes[rng.random_range(0..takes.len())];
        commands.spawn((
            AudioPlayer::new(assets.load(format!("audio/{take}.wav"))),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(EFFECT_VOLUME))
                .with_speed(rng.random_range(0.93..1.07)),
        ));
    }
}
