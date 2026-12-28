use std::f32::consts::TAU;

use bevy::prelude::*;
use rand::seq::IndexedRandom;

use super::camera::{Gaze, VIEW_HEIGHT};
use super::controls::{Controls, Deed, Prompt};
use super::gallery::Gallery;
use super::i18n::{Language, Phrase, phrase};
use super::keycaps::{CapSize, cap};
use super::puppet::{HeroPuppet, Part};
use super::rig::{Pose, Rig};
use super::text::label;
use super::{Screen, Step, is_awake};

const SHADE_DEPTH: f32 = 8.8;
const CARD_DEPTH: f32 = 95.0;
const CROSSED_LEGS_DEPTH: f32 = 0.1;
const CUSHION_RISE: f32 = 9.0;
const CALM: f32 = 0.35;
const SIP_EVERY_SECONDS: f32 = 5.0;
const SIP_SECONDS: f32 = 1.6;
const STEAM_PUFFS: usize = 3;
const STEAM_SECONDS: f32 = 2.4;
const WISDOM: [Phrase; 5] = [
    phrase(
        "The soup can wait.\nIt has waited 400 years.",
        "Zupa poczeka.\nCzeka już czterysta lat.",
    ),
    phrase(
        "A calm ninja is only a little bit late.",
        "Spokojny ninja spóźnia się tylko troszkę.",
    ),
    phrase(
        "Breathe in. Breathe out.\nTry not to think about noodles.",
        "Wdech. Wydech.\nTylko nie myśl o makaronie.",
    ),
    phrase(
        "Be like water.\nPreferably hot, with a tea bag in it.",
        "Bądź jak woda.\nNajlepiej wrząca, z torebką herbaty.",
    ),
    phrase(
        "The dead are also taking a break.\nThey insisted.",
        "Zmarli też zrobili sobie przerwę.\nUparli się.",
    ),
];

/// Anything spoken on screen, which falls silent while Kage drinks.
#[derive(Component, Debug, Default)]
pub struct Talk;

#[derive(Component, Debug)]
struct Card;

#[derive(Component, Debug)]
struct Teacup;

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
        .add_systems(
            Update,
            (
                (meditate, lift_cup, rise_steam)
                    .chain()
                    .run_if(not(is_awake)),
                uncross_legs.run_if(is_awake),
                hush,
            )
                .in_set(Step::Show),
        );
}

pub fn pause_on_focus_loss(app: &mut App) {
    app.add_systems(
        Update,
        lose_focus
            .in_set(Step::Sense)
            .after(super::keycaps::click_caps)
            .before(toggle)
            .run_if(in_state(Screen::Playing)),
    );
}

fn lose_focus(
    mut focus: MessageReader<bevy::window::WindowFocused>,
    clock: Res<Time<Virtual>>,
    mut controls: ResMut<Controls>,
) {
    if focus.read().any(|event| !event.focused) {
        controls.pause = !clock.is_paused();
        controls.quit = false;
    }
}

fn toggle(
    language: Res<Language>,
    mut commands: Commands,
    controls: Res<Controls>,
    gaze: Res<Gaze>,
    gallery: Res<Gallery>,
    mut clock: ResMut<Time<Virtual>>,
    table: Query<Entity, With<Card>>,
    hero: Single<Entity, With<HeroPuppet>>,
) {
    if !controls.pause {
        return;
    }
    if clock.is_paused() {
        clock.unpause();
        for entity in &table {
            commands.entity(entity).despawn();
        }
    } else {
        clock.pause();
        set_table(&mut commands, &gallery, gaze.0, *language);
        commands
            .entity(*hero)
            .with_children(|seat| serve_tea(seat, &gallery));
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

fn set_table(commands: &mut Commands, gallery: &Gallery, center: Vec2, language: Language) {
    let wisdom = language.text(
        *WISDOM
            .choose(&mut rand::rng())
            .expect("tea sayings are available"),
    );
    commands.spawn((
        Card,
        Sprite::from_color(
            Color::srgba(0.16, 0.1, 0.24, 0.62),
            vec2(4000.0, VIEW_HEIGHT * 1.5),
        ),
        Transform::from_translation(center.extend(SHADE_DEPTH)),
        DespawnOnExit(Screen::Playing),
    ));
    commands
        .spawn((
            Card,
            Transform::from_translation(center.extend(CARD_DEPTH)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|card| {
            card.spawn(label(
                language.text(phrase("Tea break", "Czas na herbatę")),
                58.0,
                vec3(0.0, 270.0, 1.0),
            ));
            card.spawn(label(wisdom, 26.0, vec3(0.0, 192.0, 1.0)));
            super::settings::place(card, gallery, language);
            card.spawn((
                cap(
                    gallery,
                    Deed::Pause,
                    CapSize::Wide,
                    language.text(phrase("Carry on", "Wznów")),
                ),
                Transform::from_xyz(-100.0, -265.0, 1.0).with_scale(Vec3::splat(1.3)),
            ));
            card.spawn((
                cap(
                    gallery,
                    Deed::Quit,
                    CapSize::Wide,
                    language.text(phrase("Give up", "Do menu")),
                ),
                Transform::from_xyz(100.0, -265.0, 1.0).with_scale(Vec3::splat(1.3)),
            ));
            card.spawn((
                Prompt::keys("Esc", "Start"),
                label("", 18.0, vec3(-100.0, -312.0, 1.0)),
            ));
            card.spawn((
                Prompt::keys("Backspace", "Select"),
                label("", 18.0, vec3(100.0, -312.0, 1.0)),
            ));
        });
}

fn serve_tea(seat: &mut ChildSpawnerCommands, gallery: &Gallery) {
    seat.spawn((
        Card,
        gallery.scenic.cushion.sprite(),
        Transform::from_xyz(0.0, CUSHION_RISE, -0.7),
    ));
    let cup = cup_spot(0.0);
    seat.spawn((
        Card,
        Teacup,
        gallery.scenic.teacup.sprite(),
        Transform::from_translation(cup.offset.extend(0.45)),
    ));
    for index in 0..STEAM_PUFFS {
        seat.spawn((
            Card,
            Steam(index),
            gallery.items.steam.sprite(),
            Transform::from_translation(cup.offset.extend(0.6)).with_scale(Vec3::ZERO),
        ));
    }
}

fn is_sipping(now: f32) -> bool {
    now % SIP_EVERY_SECONDS > SIP_EVERY_SECONDS - SIP_SECONDS
}

fn hover(now: f32) -> f32 {
    CUSHION_RISE + 12.0 + (now * 1.6).sin() * 3.0
}

fn cup_spot(now: f32) -> Pose {
    if is_sipping(now) {
        Pose::at(27.0, hover(now) + 49.0).turned(22.0)
    } else {
        Pose::at(27.0, hover(now) + 23.0)
    }
}

fn seated(part: Part, now: f32) -> Pose {
    let breath = (now * 1.6).sin();
    let hover = hover(now);
    let cup = cup_spot(now).offset;
    let nod = if is_sipping(now) { 7.0 } else { breath * 1.5 };
    match part {
        Part::Body => Pose::at(0.0, hover + 18.0).scaled(vec2(1.0 + breath * 0.02, 1.0)),
        Part::Head => Pose::at(3.0, hover + 53.0 + breath).turned(nod),
        Part::Eyes => Pose::at(19.0, hover + 51.0 + breath).turned(nod),
        Part::FrontFoot => Pose::at(13.0, hover + 2.0).turned(172.0),
        Part::BackFoot => Pose::at(-11.0, hover + 2.0).turned(8.0),
        Part::BackHand => Pose::at(-22.0, hover + 12.0),
        Part::FrontHand => Pose::at(cup.x + 6.0, cup.y - 5.0),
        Part::Sword => Pose::at(-17.0, hover + 30.0).turned(-146.0),
    }
}

fn meditate(
    time: Res<Time<Real>>,
    gallery: Res<Gallery>,
    hero: Single<(&Children, &mut Visibility, &mut Rig), With<HeroPuppet>>,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite)>,
) {
    let (children, mut visibility, mut rig) = hero.into_inner();
    *visibility = Visibility::Inherited;
    rig.squash = Vec2::ONE;
    for child in children {
        let Ok((part, mut transform, mut sprite)) = parts.get_mut(*child) else {
            continue;
        };
        seated(*part, time.elapsed_secs()).settle(&mut transform, time.delta_secs() * CALM);
        match part {
            Part::FrontFoot | Part::BackFoot => transform.translation.z = CROSSED_LEGS_DEPTH,
            Part::Eyes => sprite.image = gallery.hero.eyes_blink.image().clone(),
            _ => {}
        }
    }
}

fn hush(clock: Res<Time<Virtual>>, mut talk: Query<&mut Visibility, With<Talk>>) {
    let wanted = if clock.is_paused() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut visibility in &mut talk {
        visibility.set_if_neq(wanted);
    }
}

fn uncross_legs(
    hero: Single<&Children, With<HeroPuppet>>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    for child in *hero {
        if let Ok((part @ (Part::FrontFoot | Part::BackFoot), mut transform)) =
            parts.get_mut(*child)
        {
            transform.translation.z = part.depth();
        }
    }
}

fn lift_cup(time: Res<Time<Real>>, mut cup: Single<&mut Transform, With<Teacup>>) {
    cup_spot(time.elapsed_secs()).settle(&mut cup, time.delta_secs() * CALM);
}

fn rise_steam(
    time: Res<Time<Real>>,
    mut puffs: Query<(&Steam, &mut Transform, &mut Sprite), Without<Teacup>>,
    cup: Single<&Transform, With<Teacup>>,
) {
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
