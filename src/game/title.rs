use bevy::prelude::*;

use super::camera::Gaze;
use super::controls::Controls;
use super::gallery::Gallery;
use super::pickups::Journey;
use super::sound::Sound;
use super::text::label;
use super::{Screen, Step};
use crate::art::Villager;

const CARD_DEPTH: f32 = 60.0;

#[derive(Component, Debug)]
struct Floating {
    rest: f32,
    phase: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Title), show_title)
        .add_systems(OnEnter(Screen::Delivered), show_results)
        .add_systems(
            Update,
            (
                go_to(Screen::Story).run_if(in_state(Screen::Title)),
                go_to(Screen::Title).run_if(in_state(Screen::Delivered)),
                float,
            )
                .in_set(Step::Show),
        );
}

fn show_title(mut commands: Commands, gallery: Res<Gallery>) {
    let scoped = DespawnOnExit(Screen::Title);
    for (index, letter) in ["N", "I", "N", "J", "A"].into_iter().enumerate() {
        let offset = index as f32 - 2.0;
        commands.spawn((
            Floating {
                rest: 345.0,
                phase: index as f32 * 0.6,
            },
            label(letter, 170.0, vec3(offset * 118.0, 345.0, CARD_DEPTH)),
            scoped.clone(),
        ));
    }
    commands.spawn((
        label(
            "The Case of the Stolen Soup",
            34.0,
            vec3(0.0, 212.0, CARD_DEPTH),
        ),
        scoped.clone(),
    ));
    commands.spawn((
        Floating {
            rest: -65.0,
            phase: 0.0,
        },
        label(
            "Press Space or click to start",
            30.0,
            vec3(0.0, -65.0, CARD_DEPTH),
        ),
        scoped.clone(),
    ));
    let heads = [
        (gallery.mochi.head.sprite(), 0.0, 1.9),
        (
            gallery.hungry(Villager::Grandpa).head.sprite(),
            -300.0,
            1.25,
        ),
        (gallery.hungry(Villager::Granny).head.sprite(), 300.0, 1.25),
    ];
    for (index, (mut sprite, x, size)) in heads.into_iter().enumerate() {
        sprite.flip_x = x > 0.0;
        let mut head = commands.spawn((
            Floating {
                rest: 75.0,
                phase: index as f32 * 1.7,
            },
            sprite,
            Transform::from_xyz(x, 75.0, CARD_DEPTH).with_scale(Vec3::splat(size)),
            scoped.clone(),
        ));
        if index == 0 {
            head.with_child((
                gallery.mochi.eyes_open.sprite(),
                Transform::from_xyz(16.0, -2.0, 0.1),
            ));
        }
    }
}

fn show_results(mut commands: Commands, journey: Res<Journey>, gaze: Res<Gaze>) {
    let minutes = (journey.seconds / 60.0) as u32;
    let seconds = journey.seconds as u32 % 60;
    let summary = format!(
        "Delivered!\n\nFish cakes  {} / {}\nTime  {minutes}:{seconds:02}\nFaints  {}\n\nPress Space or click",
        journey.fish_cake, journey.fish_cake_total, journey.faints
    );
    commands.spawn((
        label(summary, 44.0, gaze.0.extend(CARD_DEPTH)),
        DespawnOnExit(Screen::Delivered),
    ));
}

fn go_to(
    next: Screen,
) -> impl FnMut(Res<Controls>, ResMut<NextState<Screen>>, MessageWriter<Sound>) {
    move |controls, mut screen, mut sounds| {
        if controls.confirm {
            sounds.write(Sound::Confirm);
            screen.set(next);
        }
    }
}

fn float(time: Res<Time>, mut cards: Query<(&Floating, &mut Transform)>) {
    for (floating, mut transform) in &mut cards {
        transform.translation.y =
            floating.rest + (time.elapsed_secs() * 2.2 + floating.phase).sin() * 7.0;
    }
}
