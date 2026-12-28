use super::cast::Speaker::{Auntie, BigGramps, Hero, Narrator, Shogun, Suzu};
use super::cast::{Face, Speaker};
use super::i18n::{Phrase, phrase};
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
    pub words: Phrase,
    pub scene: Scene,
}

const fn prop(actor: Actor, x: f32, size: f32) -> Prop {
    Prop { actor, x, size }
}

const fn line(speaker: Speaker, words: Phrase, scene: Scene) -> Line {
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
        phrase(
            "For 400 years the village of Nabe has kept one pot of soup alive:\nthe Eternal Broth.",
            "We wsi Nabe od czterystu lat na ogniu stoi ten sam garnek.\nA w nim pyrka Wieczny Rosół.",
        ),
        FEAST,
    ),
    line(
        Narrator,
        phrase(
            "Once a year even the dead climb out of bed for a bowl.\nThen they say thank you and go back to sleep.",
            "Raz do roku nawet zmarli wstają na miseczkę.\nPotem grzecznie dziękują i wracają spać.",
        ),
        FEAST,
    ),
    line(
        Narrator,
        phrase(
            "Last night, somebody in very shiny shoes\nwalked into the kitchen...",
            "Zeszłej nocy do kuchni zakradł się ktoś\nw bardzo błyszczących butach…",
        ),
        THEFT,
    ),
    line(
        Narrator,
        phrase("...and walked out with the pot.", "…i wyszedł z garnkiem."),
        EMPTY_KITCHEN,
    ),
    line(
        Auntie,
        phrase(
            "{hero}! The dead are awake, the soup is gone,\nand they have started nibbling the neighbours!",
            "{hero}! Zmarli wstali, zupy nie ma,\na oni już podgryzają sąsiadów!",
        ),
        SHOP,
    ),
    line(Hero, phrase("Who took it?", "Kto zabrał garnek?"), SHOP),
    line(
        Auntie,
        phrase(
            "All I found was a delivery slip. \"EXPRESS\",\nstamped in gold.",
            "Został tylko kwit z pieczątką.\nZłote litery. „EKSPRES”.",
        ),
        SHOP,
    ),
    line(
        Hero,
        phrase(
            "Express. That is who Suzu left us for.\nMy own sister.",
            "Ekspres. To do nich odeszła Suzu.\nMoja własna siostra.",
        ),
        MEMORY,
    ),
    line(
        Auntie,
        phrase(
            "You lost one race to her and never ran again.\nTonight the whole village needs you to run.",
            "Jeden przegrany wyścig z Suzu i koniec biegania?\nDziś cała wioska na ciebie liczy.",
        ),
        SHOP,
    ),
    line(
        Hero,
        phrase(
            "Then I will run. Keep the noodles warm.",
            "No to biegnę. Pilnuj, żeby makaron nie wystygł.",
        ),
        ROAD_AHEAD,
    ),
];

pub const EPILOGUE: &[Line] = &[
    line(
        BigGramps,
        phrase(
            "Ahh. First in the queue since 1626,\nand finally a snack.",
            "Od 1626 roku pierwszy w kolejce.\nNareszcie coś na ząb!",
        ),
        AFTER_THE_QUEUE,
    ),
    line(
        Hero,
        phrase(
            "The courier with the pot. Which way?",
            "Ta kurierka z garnkiem. Dokąd pobiegła?",
        ),
        AFTER_THE_QUEUE,
    ),
    line(
        BigGramps,
        phrase(
            "Towards the lanterns. Fast as the wind.\nCried the whole way, though.",
            "Tam, gdzie lampiony. Pędziła jak wiatr.\nTylko że całą drogę płakała.",
        ),
        AFTER_THE_QUEUE,
    ),
    line(Hero, phrase("Suzu? Crying?", "Suzu? Płakała?"), MEMORY),
    line(
        BigGramps,
        phrase(
            "\"I have to,\" she said. \"If he does not get his soup,\nhe will boil the whole valley.\"",
            "Mówiła: „Muszę. Jak on nie dostanie zupy,\nto ugotuje całą dolinę”.",
        ),
        AFTER_THE_QUEUE,
    ),
    line(
        Hero,
        phrase(
            "He? So somebody is making her do this...\nHold on, Suzu. I am coming.",
            "On? Ktoś ją do tego zmusza…\nTrzymaj się, Suzu. Już biegnę!",
        ),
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
        phrase(
            "Lantern Town never sleeps. Tonight it smells of fireworks,\nburnt sugar... and very old soup.",
            "Miasto Lampionów nigdy nie śpi. Dziś pachnie tu prochem,\nprzypalonym cukrem i… bardzo starą zupą.",
        ),
        NIGHT_ARRIVAL,
    ),
    line(
        Hero,
        phrase(
            "That is our broth. She went over the roofs.\nOf course she did.",
            "Nasz rosół! Pobiegła po dachach.\nNo jasne. Bo po co ulicą?",
        ),
        NIGHT_ARRIVAL,
    ),
    line(
        Narrator,
        phrase(
            "Every summer {hero} and Suzu raced across these roofs.\nSuzu always won, and always waited at the end.",
            "Co lato na tych dachach trwał wyścig. {hero} kontra Suzu.\nSuzu zawsze wygrywała. I zawsze czekała na mecie.",
        ),
        CHILDHOOD,
    ),
    line(
        Narrator,
        phrase(
            "Then one summer she came home in shiny shoes,\nand she did not wait any more.",
            "Aż pewnego lata wróciła do domu w błyszczących butach.\nI już nie czekała.",
        ),
        CHILDHOOD,
    ),
    line(
        Hero,
        phrase(
            "I am not racing you tonight, Suzu.\nI am catching you.",
            "Dziś się z tobą nie ścigam, Suzu.\nDziś cię dogonię.",
        ),
        NIGHT_ARRIVAL,
    ),
];

pub const SISTERS_TRUTH: &[Line] = &[
    line(Suzu, phrase("You got fast.", "Ale masz tempo!"), REUNION),
    line(
        Hero,
        phrase(
            "You cried all the way from Nabe.\nThat slows people down. What is going on?",
            "A ty płaczesz od samego Nabe.\nTrudno tak biec. Co się stało?",
        ),
        REUNION,
    ),
    line(
        Suzu,
        phrase(
            "Shogun Kurogane owns the Express. He eats and eats,\nand nothing tastes of anything any more.",
            "Ekspres należy do szoguna Kurogane.\nJe i je, ale nie czuje żadnego smaku.",
        ),
        STOLEN_POT,
    ),
    line(
        Suzu,
        phrase(
            "He swore to boil our whole valley for broth unless\nI brought him the pot. I thought I was saving you.",
            "Jak nie dam mu garnka, cała dolina\npójdzie na rosół. Chciałam cię ratować.",
        ),
        STOLEN_POT,
    ),
    line(
        Hero,
        phrase(
            "You could have asked me for help.",
            "Mogłaś mnie poprosić o pomoc.",
        ),
        REUNION,
    ),
    line(
        Suzu,
        phrase(
            "You stopped running, remember?\nI thought there was nobody left to ask.",
            "Przecież już nie biegasz, pamiętasz?\nMyślałam, że nie mam kogo prosić.",
        ),
        REUNION,
    ),
    line(
        Hero,
        phrase("There is now. Where is it?", "Już masz. Gdzie jest garnek?"),
        REUNION,
    ),
    line(
        Suzu,
        phrase(
            "In the Steam Keep, already on his stove.\nHe serves it at sunrise.",
            "W Parowej Twierdzy. Już jest na ogniu.\nO świcie szogun podaje do stołu.",
        ),
        TOGETHER,
    ),
    line(
        Hero,
        phrase(
            "Then we run. Together this time.",
            "No to w drogę. Teraz biegniemy razem.",
        ),
        TOGETHER,
    ),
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
        phrase(
            "The Steam Keep. A thousand pots on the boil,\nand not one guest.",
            "Parowa Twierdza. Na ogniu tysiąc garnków.\nPrzy stole ani jednego gościa.",
        ),
        ALONE,
    ),
    line(
        Suzu,
        phrase(
            "He cooks all night and eats alone.\nThe kettles do whatever he shouts.",
            "Gotuje całą noc, a potem je sam.\nTylko krzyknie, a czajniki już słuchają.",
        ),
        TOGETHER,
    ),
    line(
        Hero,
        phrase("And you worked here?", "I ty tu pracowałaś?"),
        TOGETHER,
    ),
    line(
        Suzu,
        phrase(
            "The shoes were very shiny.",
            "No co? Te buty tak się błyszczały…",
        ),
        TOGETHER,
    ),
    line(
        Hero,
        phrase("Race you to the kitchen?", "Kto pierwszy w kuchni?"),
        TOGETHER,
    ),
    line(
        Suzu,
        phrase(
            "Fine. But this time\nI will wait for you at the end.",
            "Dobra. Tylko tym razem\npoczekam na ciebie na mecie.",
        ),
        TOGETHER,
    ),
];

pub const SUPPER: &[Line] = &[
    line(
        Shogun,
        phrase(
            "Take it, then. I had a whole spoonful.\nI tasted nothing. I never taste anything.",
            "Zabierzcie go. Zjadłem całą łyżkę rosołu.\nNic nie czuję. Nigdy nic nie czuję.",
        ),
        SURRENDER,
    ),
    line(
        Hero,
        phrase("Who did you eat it with?", "A z kim jadłeś?"),
        SURRENDER,
    ),
    line(Shogun, phrase("With?", "Z kim?"), SURRENDER),
    line(
        Suzu,
        phrase(
            "Oh no. Nobody ever told him.",
            "Ojej. Nikt mu nie powiedział.",
        ),
        SURRENDER,
    ),
    line(
        Hero,
        phrase(
            "Soup tastes of whoever is sitting next to you.\nGet your helmet. You are coming with us.",
            "Smak zupy zależy od tego, kto siedzi obok.\nBierz hełm. Idziesz z nami.",
        ),
        SURRENDER,
    ),
    line(
        Narrator,
        phrase(
            "So that morning the village of Nabe put out\na very, very long table.",
            "I tak tego ranka w Nabe stanął długi,\nnaprawdę bardzo długi stół.",
        ),
        LONG_TABLE,
    ),
    line(
        BigGramps,
        phrase("First in the queue. Again.", "Pierwszy w kolejce. Znowu."),
        LONG_TABLE,
    ),
    line(
        Shogun,
        phrase(
            "It tastes of ginger. And smoke. And... noise?\nIT TASTES OF NOISE!",
            "Czuję imbir. I dym. I… gwar?\nTA ZUPA SMAKUJE GWAREM!",
        ),
        LONG_TABLE,
    ),
    line(
        Auntie,
        phrase(
            "That means he likes it.\n{hero}! Seconds for the big one!",
            "Czyli mu smakuje.\n{hero}! Dolej temu dużemu!",
        ),
        LONG_TABLE,
    ),
    line(
        Narrator,
        phrase(
            "The dead said thank you and went back to bed.\nSuzu kept her job, and swapped the shoes.",
            "Zmarli podziękowali i wrócili spać.\nSuzu została w Ekspresie. Zmieniła tylko buty.",
        ),
        LONG_TABLE,
    ),
    line(
        Narrator,
        phrase(
            "And every summer two ninjas race across the rooftops.\nWhoever wins, waits at the end.",
            "A co lato na dachach znów trwa wyścig.\nKto wygra, czeka na mecie.",
        ),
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
