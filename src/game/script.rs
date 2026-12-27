use super::cast::Speaker;
use super::cast::Speaker::{Auntie, BigGramps, Hero, Narrator};
use crate::art::Villager;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Day,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Actor {
    Pot,
    Fed(Villager),
    Hero,
    Thief,
    Suzu,
    Auntie,
    Stand,
    BigGramps,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prop {
    pub actor: Actor,
    pub x: f32,
    pub size: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub light: Light,
    pub props: &'static [Prop],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub speaker: Speaker,
    pub words: &'static str,
    pub scene: Scene,
}

const fn prop(actor: Actor, x: f32, size: f32) -> Prop {
    Prop { actor, x, size }
}

const fn line(speaker: Speaker, words: &'static str, scene: Scene) -> Line {
    Line {
        speaker,
        words,
        scene,
    }
}

const FEAST: Scene = Scene {
    light: Light::Day,
    props: &[
        prop(Actor::Fed(Villager::Grandpa), -330.0, 1.9),
        prop(Actor::Fed(Villager::Kid), -190.0, 1.4),
        prop(Actor::Pot, 0.0, 1.5),
        prop(Actor::Fed(Villager::Granny), 230.0, -1.9),
    ],
};
const THEFT: Scene = Scene {
    light: Light::Night,
    props: &[
        prop(Actor::Pot, -60.0, 1.5),
        prop(Actor::Thief, 260.0, -2.1),
    ],
};
const EMPTY_KITCHEN: Scene = Scene {
    light: Light::Night,
    props: &[prop(Actor::Stand, -60.0, 1.7)],
};
const SHOP: Scene = Scene {
    light: Light::Day,
    props: &[
        prop(Actor::Stand, -290.0, 1.9),
        prop(Actor::Auntie, -60.0, 1.7),
        prop(Actor::Hero, 250.0, -2.1),
    ],
};
const MEMORY: Scene = Scene {
    light: Light::Night,
    props: &[
        prop(Actor::Suzu, 170.0, 2.1),
        prop(Actor::Hero, -170.0, 2.1),
    ],
};
const AFTER_THE_QUEUE: Scene = Scene {
    light: Light::Day,
    props: &[
        prop(Actor::Hero, -260.0, 2.0),
        prop(Actor::BigGramps, 210.0, -3.2),
    ],
};
const ROAD_AHEAD: Scene = Scene {
    light: Light::Night,
    props: &[prop(Actor::Hero, 0.0, 2.3)],
};

pub const PROLOGUE: &[Line] = &[
    line(
        Narrator,
        "For 400 years the village of Nabe has kept one pot of soup alive:\nthe Eternal Broth.",
        FEAST,
    ),
    line(
        Narrator,
        "Once a year even the dead climb out of bed for a bowl.\nThen they say thank you and go back to sleep.",
        FEAST,
    ),
    line(
        Narrator,
        "Last night, somebody in very shiny shoes\nwalked into the kitchen...",
        THEFT,
    ),
    line(Narrator, "...and walked out with the pot.", EMPTY_KITCHEN),
    line(
        Auntie,
        "{hero}! The dead are awake, the soup is gone,\nand they have started nibbling the neighbours!",
        SHOP,
    ),
    line(Hero, "Who took it?", SHOP),
    line(
        Auntie,
        "All I found was a delivery slip. \"EXPRESS\",\nstamped in gold.",
        SHOP,
    ),
    line(
        Hero,
        "Express. That is who Suzu left us for.\nMy own sister.",
        MEMORY,
    ),
    line(
        Auntie,
        "You lost one race to her and never ran again.\nTonight the whole village needs you to run.",
        SHOP,
    ),
    line(Hero, "Then I will run. Keep the noodles warm.", ROAD_AHEAD),
];

pub const EPILOGUE: &[Line] = &[
    line(
        BigGramps,
        "Ahh. First in the queue since 1626,\nand finally a snack.",
        AFTER_THE_QUEUE,
    ),
    line(
        Hero,
        "The courier with the pot. Which way?",
        AFTER_THE_QUEUE,
    ),
    line(
        BigGramps,
        "Towards the lanterns. Fast as the wind.\nCried the whole way, though.",
        AFTER_THE_QUEUE,
    ),
    line(Hero, "Suzu? Crying?", MEMORY),
    line(
        BigGramps,
        "\"I have to,\" she said. \"If he does not get his soup,\nhe will boil the whole valley.\"",
        AFTER_THE_QUEUE,
    ),
    line(
        Hero,
        "He? So somebody is making her do this...\nHold on, Suzu. I am coming.",
        ROAD_AHEAD,
    ),
];
