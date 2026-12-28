use std::f32::consts::PI;

use bevy::prelude::*;

use super::camera::Gaze;
use super::cast::{Speaker, script, spawn_ninja_figure, spawn_portrait};
use super::effects::Burst;
use super::gallery::Gallery;
use super::hero::Hero;
use super::i18n::{Language, Phrase};
use super::sound::Sound;
use super::tea_break::Talk;
use super::text::handwriting;
use super::{Screen, Step};

const BOX_RISE: f32 = 205.0;
const BOX_DEPTH: f32 = 86.0;
const BASE_SECONDS: f32 = 2.2;
const SECONDS_PER_LETTER: f32 = 0.045;
const CAMEO_DISTANCE: f32 = 420.0;
const CAMEO_PATIENCE: f32 = 1.7;
const CAMEO_LEAP: Vec2 = vec2(620.0, 980.0);
const CAMEO_GRAVITY: f32 = 1300.0;

#[derive(Component, Debug, Clone, Copy)]
pub struct Chat {
    pub speaker: Speaker,
    pub words: Phrase,
}

#[derive(Message, Debug, Clone, Copy)]
struct Say(Chat);

#[derive(Component, Debug)]
#[require(Talk)]
struct ChatBox {
    left: f32,
}

#[derive(Component, Debug)]
pub struct Cameo {
    words: Phrase,
    patience: f32,
    velocity: Vec2,
    has_spoken: bool,
}

pub fn plugin(app: &mut App) {
    app.add_message::<Say>()
        .add_systems(
            Update,
            ((overhear, act_cameo), open_box)
                .chain()
                .in_set(Step::Fight),
        )
        .add_systems(Update, hang_box.in_set(Step::Show));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Load {
    Pot,
    Nothing,
}

pub fn spawn_cameo(
    commands: &mut Commands,
    gallery: &Gallery,
    at: Vec2,
    load: Load,
    words: Phrase,
) {
    commands
        .spawn((
            Cameo {
                words,
                patience: CAMEO_PATIENCE,
                velocity: Vec2::ZERO,
                has_spoken: false,
            },
            Transform::from_translation(at.extend(5.5)).with_scale(vec3(-1.0, 1.0, 1.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|figure| {
            spawn_ninja_figure(figure, &gallery.suzu);
            if load == Load::Pot {
                figure.spawn((
                    gallery.scenic.pot.sprite_shrunk(2.6),
                    Transform::from_xyz(-26.0, 44.0, 0.05),
                ));
            }
        });
}

fn overhear(
    mut commands: Commands,
    hero: Single<&Transform, With<Hero>>,
    chats: Query<(Entity, &Chat, &Transform)>,
    mut lines: MessageWriter<Say>,
) {
    for (entity, chat, place) in &chats {
        if hero.translation.x >= place.translation.x {
            commands.entity(entity).despawn();
            lines.write(Say(*chat));
        }
    }
}

fn open_box(
    language: Res<Language>,
    mut commands: Commands,
    gallery: Res<Gallery>,
    mut lines: MessageReader<Say>,
    open: Query<Entity, With<ChatBox>>,
    mut sounds: MessageWriter<Sound>,
) {
    let Some(Say(chat)) = lines.read().last() else {
        return;
    };
    sounds.write(Sound::Confirm);
    for entity in &open {
        commands.entity(entity).despawn();
    }
    let words = script(language.text(chat.words));
    let seconds = BASE_SECONDS + words.chars().count() as f32 * SECONDS_PER_LETTER;
    commands
        .spawn((
            ChatBox { left: seconds },
            gallery.scenic.chat_panel.sprite(),
            Transform::from_xyz(0.0, 0.0, BOX_DEPTH),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|card| {
            spawn_portrait(
                card,
                &gallery,
                chat.speaker,
                Transform::from_xyz(-262.0, 0.0, 1.0),
            );
            card.spawn(handwriting(
                chat.speaker.name(*language),
                21.0,
                vec3(-200.0, 42.0, 1.0),
            ));
            card.spawn(handwriting(words, 21.0, vec3(-200.0, 13.0, 1.0)));
        });
}

fn hang_box(
    mut commands: Commands,
    time: Res<Time>,
    gaze: Res<Gaze>,
    mut boxes: Query<(Entity, &mut ChatBox, &mut Transform)>,
) {
    for (entity, mut chat, mut transform) in &mut boxes {
        chat.left -= time.delta_secs();
        if chat.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let shown = (chat.left * 6.0).min(1.0);
        transform.translation = (gaze.0 + Vec2::Y * BOX_RISE).extend(BOX_DEPTH);
        transform.scale = Vec3::splat((shown * PI / 2.0).sin());
    }
}

fn act_cameo(
    mut commands: Commands,
    time: Res<Time>,
    hero: Single<&Transform, With<Hero>>,
    mut cameos: Query<(Entity, &mut Cameo, &mut Transform), Without<Hero>>,
    mut lines: MessageWriter<Say>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let seconds = time.delta_secs();
    for (entity, mut cameo, mut transform) in &mut cameos {
        let distance = transform.translation.x - hero.translation.x;
        if !cameo.has_spoken && distance < CAMEO_DISTANCE {
            cameo.has_spoken = true;
            lines.write(Say(Chat {
                speaker: Speaker::Suzu,
                words: cameo.words,
            }));
        }
        if !cameo.has_spoken {
            continue;
        }
        let was_waiting = cameo.patience > 0.0;
        cameo.patience -= seconds;
        if cameo.patience > 0.0 {
            continue;
        }
        if was_waiting {
            cameo.velocity = CAMEO_LEAP;
            transform.scale.x = 1.0;
            bursts.write(Burst::Dust(transform.translation.truncate()));
            sounds.write(Sound::Dash);
        }
        cameo.velocity.y -= CAMEO_GRAVITY * seconds;
        transform.translation += (cameo.velocity * seconds).extend(0.0);
        if cameo.velocity.y < -900.0 {
            commands.entity(entity).despawn();
        }
    }
}
