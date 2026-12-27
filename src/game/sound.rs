use bevy::audio::Volume;
use bevy::prelude::*;
use rand::Rng;

use super::{Screen, Step};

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

pub fn plugin(app: &mut App) {
    app.add_message::<Sound>()
        .add_systems(OnEnter(Screen::Title), |commands: Commands, assets: Res<AssetServer>, music: Query<Entity, With<Music>>| {
            change_music(commands, assets, music, "music_title");
        })
        .add_systems(OnEnter(Screen::Playing), |commands: Commands, assets: Res<AssetServer>, music: Query<Entity, With<Music>>| {
            change_music(commands, assets, music, "music_forest");
        })
        .add_systems(Update, play_sounds.in_set(Step::Show));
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
