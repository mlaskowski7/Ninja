use std::f32::consts::TAU;

use bevy::prelude::*;
use rand::seq::IndexedRandom;

use super::camera::{Gaze, VIEW_HEIGHT};
use super::controls::{Controls, Deed};
use super::gallery::Gallery;
use super::keycaps::{CapSize, cap};
use super::rig::Pose;
use super::text::label;
use super::{Screen, Step};

const CARD_DEPTH: f32 = 95.0;
const MOCHI_SIZE: f32 = 2.3;
const SIP_EVERY_SECONDS: f32 = 5.0;
const SIP_SECONDS: f32 = 1.6;
const STEAM_PUFFS: usize = 3;
const STEAM_SECONDS: f32 = 2.4;
const WISDOM: [&str; 5] = [
    "The soup can wait.\nIt has waited 400 years.",
    "A calm ninja is only a little bit late.",
    "Breathe in. Breathe out.\nTry not to think about noodles.",
    "Be like water.\nPreferably hot, with a tea bag in it.",
    "The dead are also taking a break.\nThey insisted.",
];

#[derive(Component, Debug)]
struct Card;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Body,
    Head,
    Eyes,
    LeftFoot,
    RightFoot,
    RestingHand,
    CupHand,
    Cup,
}

#[derive(Component, Debug)]
struct Steam(usize);

pub fn plugin(app: &mut App) {
    app.add_systems(OnExit(Screen::Playing), resume)
        .add_systems(
            Update,
            (toggle, quit)
                .in_set(Step::Sense)
                .after(super::keycaps::click_caps)
                .run_if(in_state(Screen::Playing)),
        )
        .add_systems(Update, (meditate, rise_steam).in_set(Step::Show));
}

fn toggle(
    commands: Commands,
    controls: Res<Controls>,
    gaze: Res<Gaze>,
    gallery: Res<Gallery>,
    mut clock: ResMut<Time<Virtual>>,
    card: Query<Entity, With<Card>>,
) {
    if !controls.pause {
        return;
    }
    if clock.is_paused() {
        clock.unpause();
        clear_table(commands, card);
    } else {
        clock.pause();
        set_table(commands, &gallery, gaze.0);
    }
}

fn clear_table(mut commands: Commands, card: Query<Entity, With<Card>>) {
    for entity in &card {
        commands.entity(entity).despawn();
    }
}

fn quit(controls: Res<Controls>, clock: Res<Time<Virtual>>, mut screen: ResMut<NextState<Screen>>) {
    if controls.quit && clock.is_paused() {
        screen.set(Screen::Title);
    }
}

fn resume(mut clock: ResMut<Time<Virtual>>) {
    clock.unpause();
}

fn set_table(mut commands: Commands, gallery: &Gallery, center: Vec2) {
    let wisdom = WISDOM.choose(&mut rand::rng()).copied().unwrap_or_default();
    commands
        .spawn((
            Card,
            Sprite::from_color(
                Color::srgba(0.16, 0.1, 0.24, 0.72),
                vec2(4000.0, VIEW_HEIGHT * 1.5),
            ),
            Transform::from_translation(center.extend(CARD_DEPTH)),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|card| {
            card.spawn(label("Tea break", 58.0, vec3(0.0, 270.0, 1.0)));
            card.spawn(label(wisdom, 28.0, vec3(0.0, -170.0, 1.0)));
            card.spawn((
                cap(gallery, Deed::Pause, CapSize::Wide, "Carry on"),
                Transform::from_xyz(-100.0, -265.0, 1.0).with_scale(Vec3::splat(1.3)),
            ));
            card.spawn((
                cap(gallery, Deed::Quit, CapSize::Wide, "Give up"),
                Transform::from_xyz(100.0, -265.0, 1.0).with_scale(Vec3::splat(1.3)),
            ));
            card.spawn(label("Esc", 18.0, vec3(-100.0, -312.0, 1.0)));
            card.spawn(label("Backspace", 18.0, vec3(100.0, -312.0, 1.0)));
            seat_mochi(card, gallery);
        });
}

fn seat_mochi(card: &mut ChildSpawnerCommands, gallery: &Gallery) {
    let mochi = &gallery.mochi;
    let parts = [
        (Part::RestingHand, &mochi.hand, 0.6),
        (Part::Body, &mochi.body, 0.1),
        (Part::RightFoot, &mochi.foot, 0.2),
        (Part::LeftFoot, &mochi.foot, 0.3),
        (Part::Head, &mochi.head, 0.4),
        (Part::Eyes, &mochi.eyes_blink, 0.5),
        (Part::Cup, &gallery.scenic.teacup, 0.7),
        (Part::CupHand, &mochi.hand, 0.8),
    ];
    card.spawn((
        Transform::from_xyz(0.0, -80.0, 1.0).with_scale(Vec3::splat(MOCHI_SIZE)),
        Visibility::default(),
    ))
    .with_children(|seat| {
        seat.spawn((
            gallery.scenic.cushion.sprite(),
            Transform::from_xyz(0.0, 0.0, 0.0),
        ));
        for (part, picture, depth) in parts {
            seat.spawn((
                part,
                picture.sprite(),
                Transform::from_translation(seated(part, 0.0).offset.extend(depth)),
            ));
        }
        for index in 0..STEAM_PUFFS {
            seat.spawn((
                Steam(index),
                gallery.items.steam.sprite(),
                Transform::from_xyz(30.0, 30.0, 0.9),
            ));
        }
    });
}

fn seated(part: Part, now: f32) -> Pose {
    let breath = (now * 1.6).sin();
    let hover = 12.0 + breath * 3.0;
    let is_sipping = now % SIP_EVERY_SECONDS > SIP_EVERY_SECONDS - SIP_SECONDS;
    let cup = if is_sipping {
        vec2(27.0, 49.0)
    } else {
        vec2(27.0, 23.0)
    };
    match part {
        Part::Body => Pose::at(0.0, hover + 18.0).scaled(vec2(1.0 + breath * 0.02, 1.0)),
        Part::Head => {
            Pose::at(3.0, hover + 53.0 + breath).turned(if is_sipping { 7.0 } else { breath * 1.5 })
        }
        Part::Eyes => Pose::at(19.0, hover + 51.0 + breath),
        Part::LeftFoot => Pose::at(13.0, hover + 2.0).turned(172.0),
        Part::RightFoot => Pose::at(-11.0, hover + 2.0).turned(8.0),
        Part::RestingHand => Pose::at(-22.0, hover + 12.0),
        Part::Cup => Pose::at(cup.x, hover + cup.y).turned(if is_sipping { 22.0 } else { 0.0 }),
        Part::CupHand => Pose::at(cup.x + 6.0, hover + cup.y - 5.0),
    }
}

fn meditate(time: Res<Time<Real>>, mut parts: Query<(&Part, &mut Transform)>) {
    for (part, mut transform) in &mut parts {
        let pose = seated(*part, time.elapsed_secs());
        pose.settle(&mut transform, time.delta_secs() * 0.35);
    }
}

fn rise_steam(
    time: Res<Time<Real>>,
    mut puffs: Query<(&Steam, &mut Transform, &mut Sprite), Without<Part>>,
    cup: Query<(&Part, &Transform)>,
) {
    let Some((_, cup)) = cup.iter().find(|(part, _)| **part == Part::Cup) else {
        return;
    };
    for (steam, mut transform, mut sprite) in &mut puffs {
        let offset = steam.0 as f32 / STEAM_PUFFS as f32;
        let progress = (time.elapsed_secs() / STEAM_SECONDS + offset).fract();
        let sway = (progress * TAU + offset * TAU).sin() * 4.0;
        transform.translation.x = cup.translation.x + sway;
        transform.translation.y = cup.translation.y + 12.0 + progress * 34.0;
        transform.scale = Vec3::splat(0.12 + progress * 0.25);
        sprite.color.set_alpha((1.0 - progress) * 0.8);
    }
}
