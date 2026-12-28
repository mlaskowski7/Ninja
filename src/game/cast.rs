use bevy::prelude::*;

use super::gallery::{Gallery, NinjaPictures};
use super::i18n::{Language, phrase};
use crate::art::Villager;

const HERO_NAME: &str = "Kage";
const SHADOW_COLOR: Color = Color::srgb(0.05, 0.03, 0.12);
const HERO_PLACEHOLDER: &str = "{hero}";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Narrator,
    Hero,
    Auntie,
    BigGramps,
    Suzu,
    Shogun,
}

impl Speaker {
    pub fn name(self, language: Language) -> &'static str {
        match self {
            Self::Narrator => "",
            Self::Hero => HERO_NAME,
            Self::Auntie => language.text(phrase("Auntie Miso", "Ciocia Miso")),
            Self::BigGramps => language.text(phrase("Big Gramps", "Wielki Dziadek")),
            Self::Suzu => "Suzu",
            Self::Shogun => language.text(phrase("Shogun Kurogane", "Szogun Kurogane")),
        }
    }
}

pub fn script(words: &str) -> String {
    words.replace(HERO_PLACEHOLDER, HERO_NAME)
}

pub fn spawn_portrait(
    card: &mut ChildSpawnerCommands,
    gallery: &Gallery,
    speaker: Speaker,
    place: Transform,
) {
    let gramps = Villager::BigGramps;
    match speaker {
        Speaker::Narrator => {}
        Speaker::Hero => spawn_ninja_head(card, &gallery.hero, place),
        Speaker::Suzu => spawn_ninja_head(card, &gallery.suzu, place),
        Speaker::Auntie => {
            card.spawn((gallery.scenic.auntie.sprite(), place));
        }
        Speaker::Shogun => {
            card.spawn((place, Visibility::default()))
                .with_children(|head| spawn_shogun(head, gallery, Face::Angry, -56.0, 0.27));
        }
        Speaker::BigGramps => {
            let face = &gallery.hungry(gramps).fed_head;
            card.spawn((face.sprite_shrunk(gramps.magnification()), place));
        }
    }
}

fn spawn_ninja_head(card: &mut ChildSpawnerCommands, ninja: &NinjaPictures, place: Transform) {
    card.spawn((ninja.head.sprite(), place)).with_child((
        ninja.eyes_open.sprite(),
        Transform::from_xyz(16.0, -2.0, 0.1),
    ));
}

pub fn spawn_ninja_figure(figure: &mut ChildSpawnerCommands, ninja: &NinjaPictures) {
    for (sprite, place) in ninja_figure(ninja) {
        figure.spawn((sprite, place));
    }
}

pub fn spawn_ninja_shadow(figure: &mut ChildSpawnerCommands, ninja: &NinjaPictures) {
    for (sprite, place) in ninja_figure(ninja) {
        let color = SHADOW_COLOR;
        figure.spawn((Sprite { color, ..sprite }, place));
    }
}

fn ninja_figure(ninja: &NinjaPictures) -> [(Sprite, Transform); 7] {
    [
        (&ninja.hand, -20.0, 27.0, 0.1),
        (&ninja.foot, -9.0, 8.0, 0.2),
        (&ninja.foot, 11.0, 8.0, 0.3),
        (&ninja.body, 0.0, 27.0, 0.4),
        (&ninja.head, 3.0, 63.0, 0.5),
        (&ninja.eyes_open, 19.0, 61.0, 0.6),
        (&ninja.hand, 21.0, 27.0, 0.7),
    ]
    .map(|(picture, x, y, depth)| (picture.sprite(), Transform::from_xyz(x, y, depth)))
}

pub fn spawn_fed_villager(
    figure: &mut ChildSpawnerCommands,
    gallery: &Gallery,
    villager: Villager,
) {
    let art = gallery.hungry(villager);
    for (picture, x, y, depth) in [
        (&art.foot, -10.0, 7.0, 0.1),
        (&art.foot, 10.0, 7.0, 0.2),
        (&art.body, 0.0, 28.0, 0.3),
        (&art.jaw, 3.0, 55.0, 0.4),
        (&art.head, 0.0, 74.0, 0.5),
        (&art.hand, 20.0, 34.0, 0.6),
    ] {
        let sprite = picture.sprite_shrunk(villager.magnification());
        figure.spawn((sprite, Transform::from_xyz(x, y, depth)));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Angry,
    Tired,
    Happy,
}

pub fn spawn_shogun(
    figure: &mut ChildSpawnerCommands,
    gallery: &Gallery,
    face: Face,
    floor: f32,
    size: f32,
) {
    let art = &gallery.keep;
    let expression = match face {
        Face::Angry => &art.shogun_angry,
        Face::Tired => &art.shogun_tired,
        Face::Happy => &art.shogun_happy,
    };
    for (picture, y, depth) in [
        (&art.shogun_body, 159.0, 0.1),
        (expression, 181.0, 0.2),
        (&art.shogun_helmet, 349.0, 0.3),
    ] {
        figure.spawn((
            picture.sprite(),
            Transform::from_xyz(0.0, floor + y * size, depth).with_scale(vec3(size, size, 1.0)),
        ));
    }
}
