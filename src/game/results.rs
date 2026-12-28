use bevy::prelude::*;

use super::Screen;
use super::camera::Gaze;
use super::chapter::Chapter;
use super::controls::Prompt;
use super::gallery::{Gallery, Picture};
use super::pickups::Journey;
use super::save::Save;
use super::text::{ink_label, label};

const CARD_DEPTH: f32 = 82.0;
const MISSED: Color = Color::srgba(0.35, 0.3, 0.4, 0.28);

pub fn show(
    mut commands: Commands,
    chapter: Res<Chapter>,
    journey: Res<Journey>,
    save: Res<Save>,
    gallery: Res<Gallery>,
    gaze: Res<Gaze>,
) {
    commands
        .spawn((
            gallery.items.card.sprite(),
            Transform::from_translation(gaze.0.extend(CARD_DEPTH)),
            DespawnOnExit(Screen::Delivered),
        ))
        .with_children(|card| {
            for (picture, y, depth) in [
                (&gallery.hero.head, 212.0, 0.2),
                (&gallery.hero.eyes_open, 208.0, 0.3),
            ] {
                let x = if depth > 0.2 { 24.0 } else { 0.0 };
                card.spawn((
                    picture.sprite(),
                    Transform::from_xyz(x, y, depth).with_scale(vec3(1.5, 1.5, 1.0)),
                ));
            }
            match *chapter {
                Chapter::EndlessDelivery => fill_run(card, &journey, &save),
                Chapter::BambooRoad | Chapter::LanternNight | Chapter::SteamKeep => {
                    fill_delivery(card, &gallery, &journey, *chapter);
                }
            }
        });
}

fn fill_delivery(
    card: &mut ChildSpawnerCommands,
    gallery: &Gallery,
    journey: &Journey,
    chapter: Chapter,
) {
    let medals = journey.medals();
    card.spawn(ink_label("Delivered!", 58.0, vec3(0.0, 105.0, 0.2)));
    let earned = [
        (&gallery.items.fish_cake, "Soup saved", true),
        (&gallery.items.fish_cake, "Cake lover", medals.is_full),
        (&gallery.items.onigiri, "No faints", medals.is_unhurt),
    ];
    for (index, (picture, words, is_earned)) in earned.into_iter().enumerate() {
        let x = (index as f32 - 1.0) * 190.0;
        pin_medal(card, picture, words, x, is_earned);
    }
    let (minutes, seconds) = journey.clock();
    let summary = format!(
        "Fish cakes {}/{}     Time {minutes}:{seconds:02}     Faints {}",
        journey.fish_cake, journey.fish_cake_total, journey.faints
    );
    card.spawn(ink_label(summary, 26.0, vec3(0.0, -105.0, 0.2)));
    let prompt = if chapter.sequel().is_some() {
        Prompt(
            "Space or click for next chapter     Backspace for title",
            "Bottom button for next chapter     Select for title",
        )
    } else {
        Prompt(
            "The End!   Space or click for title",
            "The End!   Bottom button for title",
        )
    };
    card.spawn((prompt, label("", 23.0, vec3(0.0, -215.0, 0.2))));
    card.spawn((
        Prompt(
            "J to retry this chapter",
            "Left button to retry this chapter",
        ),
        label("", 22.0, vec3(0.0, -255.0, 0.2)),
    ));
}

fn pin_medal(
    card: &mut ChildSpawnerCommands,
    picture: &Picture,
    words: &str,
    x: f32,
    is_earned: bool,
) {
    let mut sprite = picture.sprite();
    if !is_earned {
        sprite.color = MISSED;
    }
    card.spawn((
        sprite,
        Transform::from_xyz(x, 18.0, 0.2).with_scale(vec3(1.9, 1.9, 1.0)),
    ));
    card.spawn(ink_label(words, 22.0, vec3(x, -42.0, 0.2)));
}

fn fill_run(card: &mut ChildSpawnerCommands, journey: &Journey, save: &Save) {
    let score = journey.score();
    let headline = if score > save.best_run {
        "New record!"
    } else {
        "They got you!"
    };
    card.spawn(ink_label(headline, 54.0, vec3(0.0, 105.0, 0.2)));
    card.spawn(ink_label(
        format!("{score} points"),
        48.0,
        vec3(0.0, 30.0, 0.2),
    ));
    let summary = format!(
        "{} m     Fish cakes {}     Guests fed {}",
        journey.metres(),
        journey.fish_cake,
        journey.fed
    );
    card.spawn(ink_label(summary, 26.0, vec3(0.0, -40.0, 0.2)));
    card.spawn(ink_label(
        format!("Best {} points", score.max(save.best_run)),
        26.0,
        vec3(0.0, -95.0, 0.2),
    ));
    card.spawn((
        Prompt(
            "Space for a new route     Backspace for title",
            "Bottom button for a new route     Select for title",
        ),
        label("", 23.0, vec3(0.0, -215.0, 0.2)),
    ));
    card.spawn((
        Prompt("J to retry this route", "Left button to retry this route"),
        label("", 22.0, vec3(0.0, -255.0, 0.2)),
    ));
}
