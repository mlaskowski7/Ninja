use bevy::audio::Volume;
use bevy::prelude::*;
use rand::Rng;

use super::chapter::Chapter;
use super::controls::Setting;
use super::settings::Settings;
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
    FishCake,
    Checkpoint,
    Unlock,
    Groan,
    Fail,
    Confirm,
    Alert,
    Slam,
    Dash,
    Return,
    Firework,
}

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tune {
    Title,
    Level,
    Stampede,
    Boss,
}

impl Tune {
    fn track(self, chapter: Chapter) -> &'static str {
        match self {
            Self::Title => "music_title",
            Self::Level => chapter.track(),
            Self::Stampede => "music_keep",
            Self::Boss => "music_boss",
        }
    }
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
            Self::FishCake => &["ember"],
            Self::Checkpoint => &["shrine"],
            Self::Unlock => &["unlock"],
            Self::Groan => &["groan"],
            Self::Fail => &["death"],
            Self::Confirm => &["ui_ok"],
            Self::Alert => &["alert"],
            Self::Slam => &["slam"],
            Self::Dash => &["dash"],
            Self::Return => &["deflect"],
            Self::Firework => &["shot"],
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
        app.add_message::<Sound>()
            .add_message::<Tune>()
            .add_systems(OnEnter(Screen::Title), request(Tune::Title))
            .add_systems(OnEnter(Screen::Playing), request(Tune::Level));
        if self.presence == Presence::Hidden {
            return;
        }
        app.add_systems(Update, (change_music, play_sounds).in_set(Step::Show))
            .add_systems(PostUpdate, mix);
    }
}

fn mix(settings: Res<Settings>, mut sinks: Query<(&mut AudioSink, Has<Music>)>) {
    for (mut sink, is_music) in &mut sinks {
        if settings.is_changed() || sink.is_added() {
            let volume = if is_music {
                MUSIC_VOLUME * settings.multiplier(Setting::Music)
            } else {
                EFFECT_VOLUME * settings.multiplier(Setting::Effects)
            };
            sink.set_volume(Volume::Linear(volume));
        }
    }
}

fn request(tune: Tune) -> impl Fn(MessageWriter<Tune>) {
    move |mut tunes| {
        tunes.write(tune);
    }
}

fn change_music(
    mut commands: Commands,
    assets: Res<AssetServer>,
    chapter: Res<Chapter>,
    mut tunes: MessageReader<Tune>,
    playing: Query<Entity, With<Music>>,
    settings: Res<Settings>,
) {
    let Some(tune) = tunes.read().last() else {
        return;
    };
    for entity in &playing {
        commands.entity(entity).despawn();
    }
    commands.spawn((
        Music,
        AudioPlayer::new(assets.load(format!("audio/{}.wav", tune.track(*chapter)))),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(
            MUSIC_VOLUME * settings.multiplier(Setting::Music),
        )),
    ));
}

fn play_sounds(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut sounds: MessageReader<Sound>,
    settings: Res<Settings>,
) {
    let mut rng = rand::rng();
    for sound in sounds.read() {
        let takes = sound.takes();
        let take = takes[rng.random_range(0..takes.len())];
        commands.spawn((
            AudioPlayer::new(assets.load(format!("audio/{take}.wav"))),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(
                    EFFECT_VOLUME * settings.multiplier(Setting::Effects),
                ))
                .with_speed(rng.random_range(0.93..1.07)),
        ));
    }
}
