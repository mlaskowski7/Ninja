use super::cast::Speaker::{Auntie, BigGramps, Hero, Narrator, Shogun, Suzu};
use super::cast::{Face, Speaker};
use crate::art::Villager;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Clear,
    Night,
    Home,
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
    Shogun(Face),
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
    light: Light::Clear,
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
    light: Light::Clear,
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
    light: Light::Clear,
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

const NIGHT_ARRIVAL: Scene = Scene {
    light: Light::Clear,
    props: &[prop(Actor::Hero, -200.0, 2.2)],
};
const CHILDHOOD: Scene = Scene {
    light: Light::Clear,
    props: &[
        prop(Actor::Hero, -190.0, 1.4),
        prop(Actor::Suzu, 120.0, 1.5),
    ],
};
const REUNION: Scene = Scene {
    light: Light::Clear,
    props: &[
        prop(Actor::Hero, -190.0, 2.1),
        prop(Actor::Suzu, 190.0, -2.1),
    ],
};
const STOLEN_POT: Scene = Scene {
    light: Light::Night,
    props: &[prop(Actor::Pot, 0.0, 1.8)],
};
const TOGETHER: Scene = Scene {
    light: Light::Clear,
    props: &[
        prop(Actor::Hero, -110.0, 2.2),
        prop(Actor::Suzu, 130.0, 2.2),
    ],
};

pub const INTO_TOWN: &[Line] = &[
    line(
        Narrator,
        "Lantern Town never sleeps. Tonight it smells of fireworks,\nburnt sugar... and very old soup.",
        NIGHT_ARRIVAL,
    ),
    line(
        Hero,
        "That is our broth. She went over the roofs.\nOf course she did.",
        NIGHT_ARRIVAL,
    ),
    line(
        Narrator,
        "Every summer {hero} and Suzu raced across these roofs.\nSuzu always won, and always waited at the end.",
        CHILDHOOD,
    ),
    line(
        Narrator,
        "Then one summer she came home in shiny shoes,\nand she did not wait any more.",
        CHILDHOOD,
    ),
    line(
        Hero,
        "I am not racing you tonight, Suzu.\nI am catching you.",
        NIGHT_ARRIVAL,
    ),
];

pub const SISTERS_TRUTH: &[Line] = &[
    line(Suzu, "You got fast.", REUNION),
    line(
        Hero,
        "You cried all the way from Nabe.\nThat slows people down. What is going on?",
        REUNION,
    ),
    line(
        Suzu,
        "Shogun Kurogane owns the Express. He eats and eats,\nand nothing tastes of anything any more.",
        STOLEN_POT,
    ),
    line(
        Suzu,
        "He swore to boil our whole valley for broth unless\nI brought him the pot. I thought I was saving you.",
        STOLEN_POT,
    ),
    line(Hero, "You could have asked me for help.", REUNION),
    line(
        Suzu,
        "You stopped running, remember?\nI thought there was nobody left to ask.",
        REUNION,
    ),
    line(Hero, "There is now. Where is it?", REUNION),
    line(
        Suzu,
        "In the Steam Keep, already on his stove.\nHe serves it at sunrise.",
        TOGETHER,
    ),
    line(Hero, "Then we run. Together this time.", TOGETHER),
];

const ALONE: Scene = Scene {
    light: Light::Night,
    props: &[prop(Actor::Shogun(Face::Angry), 0.0, 0.8)],
};
const SURRENDER: Scene = Scene {
    light: Light::Clear,
    props: &[
        prop(Actor::Hero, -330.0, 1.8),
        prop(Actor::Suzu, -160.0, 1.8),
        prop(Actor::Shogun(Face::Tired), 230.0, 0.8),
    ],
};
const LONG_TABLE: Scene = Scene {
    light: Light::Home,
    props: &[
        prop(Actor::BigGramps, -440.0, 2.4),
        prop(Actor::Fed(Villager::Granny), -290.0, 1.6),
        prop(Actor::Hero, -170.0, 1.6),
        prop(Actor::Pot, 0.0, 1.2),
        prop(Actor::Suzu, 160.0, -1.6),
        prop(Actor::Fed(Villager::Kid), 250.0, -1.4),
        prop(Actor::Shogun(Face::Happy), 430.0, 0.65),
    ],
};

pub const INTO_THE_KEEP: &[Line] = &[
    line(
        Narrator,
        "The Steam Keep. A thousand pots on the boil,\nand not one guest.",
        ALONE,
    ),
    line(
        Suzu,
        "He cooks all night and eats alone.\nThe kettles do whatever he shouts.",
        TOGETHER,
    ),
    line(Hero, "And you worked here?", TOGETHER),
    line(Suzu, "The shoes were very shiny.", TOGETHER),
    line(Hero, "Race you to the kitchen?", TOGETHER),
    line(
        Suzu,
        "Fine. But this time\nI will wait for you at the end.",
        TOGETHER,
    ),
];

pub const SUPPER: &[Line] = &[
    line(
        Shogun,
        "Take it, then. I had a whole spoonful.\nI tasted nothing. I never taste anything.",
        SURRENDER,
    ),
    line(Hero, "Who did you eat it with?", SURRENDER),
    line(Shogun, "With?", SURRENDER),
    line(Suzu, "Oh no. Nobody ever told him.", SURRENDER),
    line(
        Hero,
        "Soup tastes of whoever is sitting next to you.\nGet your helmet. You are coming with us.",
        SURRENDER,
    ),
    line(
        Narrator,
        "So that morning the village of Nabe put out\na very, very long table.",
        LONG_TABLE,
    ),
    line(BigGramps, "First in the queue. Again.", LONG_TABLE),
    line(
        Shogun,
        "It tastes of ginger. And smoke. And... noise?\nIT TASTES OF NOISE!",
        LONG_TABLE,
    ),
    line(
        Auntie,
        "That means he likes it.\n{hero}! Seconds for the big one!",
        LONG_TABLE,
    ),
    line(
        Narrator,
        "The dead said thank you and went back to bed.\nSuzu kept her job, and swapped the shoes.",
        LONG_TABLE,
    ),
    line(
        Narrator,
        "And every summer two ninjas race across the rooftops.\nWhoever wins, waits at the end.",
        CHILDHOOD_AGAIN,
    ),
];

const CHILDHOOD_AGAIN: Scene = Scene {
    light: Light::Home,
    props: &[
        prop(Actor::Hero, -170.0, 2.2),
        prop(Actor::Suzu, 150.0, 2.2),
    ],
};
