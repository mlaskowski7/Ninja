use bevy::prelude::*;

use super::i18n::{Language, Phrase};
use super::tea_break::Talk;
use super::text::label;
use super::{Screen, Step};

const RISE_SPEED: f32 = 42.0;
const WHISPER_DEPTH: f32 = 50.0;

#[derive(Message, Debug, Clone, Copy)]
pub struct Whisper {
    pub words: Phrase,
    pub at: Vec2,
    pub seconds: f32,
}

#[derive(Component, Debug)]
#[require(Talk)]
struct Fading {
    left: f32,
}

pub fn plugin(app: &mut App) {
    app.add_message::<Whisper>()
        .add_systems(Update, (speak, fade).chain().in_set(Step::Show));
}

fn speak(language: Res<Language>, mut commands: Commands, mut whispers: MessageReader<Whisper>) {
    for whisper in whispers.read() {
        commands.spawn((
            Fading {
                left: whisper.seconds,
            },
            label(
                language.text(whisper.words),
                28.0,
                whisper.at.extend(WHISPER_DEPTH),
            ),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn fade(
    mut commands: Commands,
    time: Res<Time>,
    mut whispers: Query<(Entity, &mut Fading, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut fading, mut transform, mut color) in &mut whispers {
        fading.left -= time.delta_secs();
        if fading.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.y += RISE_SPEED * time.delta_secs() * fading.left.min(1.0);
        color.0.set_alpha((fading.left * 3.0).min(1.0));
    }
}
