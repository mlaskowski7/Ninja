use super::cast::Speaker::{Hero, Suzu};
use super::course::{Course, Thing};
use super::i18n::phrase;

const WITH_YOU: f32 = 130.0;
const AGAINST_YOU: f32 = -150.0;

pub fn steam_keep() -> Course {
    let course = back_door(Course::default());
    let course = kettle_hall(course);
    let course = steam_works(course);
    let course = hanging_shelves(course);
    let course = conveyor_kitchen(course);
    head_table(course)
}

fn back_door(course: Course) -> Course {
    course
        .ground(1500.0)
        .with(Thing::NoodleStand, 170.0)
        .with(
            Thing::Friend(phrase(
                "Back door is this way!\nMind the kettles. They bite. Well, they spit.",
                "Tędy! Wejdziemy od tyłu.\nUwaga, czajniki gryzą. Znaczy… plują.",
            )),
            560.0,
        )
        .fish_cake_row(420.0, 40.0, 4)
        .with(Thing::ChopstickBundle, 700.0)
        .with(Thing::Kettlebot, 1200.0)
        .fish_cake_row(1290.0, 40.0, 4)
        .gap(210.0)
        .climb(60.0)
        .ground(900.0)
        .fish_cake_arc(-210.0, 130.0, 5)
        .with(Thing::Sawhorse, 330.0)
        .with(Thing::Kettlebot, 740.0)
}

fn kettle_hall(course: Course) -> Course {
    course
        .gap(200.0)
        .climb(-40.0)
        .ground(1800.0)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Chat(
                Hero,
                phrase(
                    "The floor is moving.\nWhy would anybody want a moving floor?",
                    "Podłoga jedzie.\nPo co komu jeżdżąca podłoga?",
                ),
            ),
            260.0,
        )
        .with(
            Thing::Belt {
                tiles: 5,
                speed: WITH_YOU,
            },
            380.0,
        )
        .fish_cake_row(460.0, 40.0, 6)
        .with(
            Thing::Belt {
                tiles: 5,
                speed: AGAINST_YOU,
            },
            960.0,
        )
        .with(Thing::HangingLog, 1220.0)
        .fish_cake_row(1150.0, 24.0, 4)
        .with(Thing::Kettlebot, 1580.0)
        .with(Thing::Onigiri, 1700.0)
}

fn steam_works(course: Course) -> Course {
    course
        .gap(220.0)
        .climb(70.0)
        .ground(1700.0)
        .fish_cake_arc(-210.0, 130.0, 5)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Sign(phrase(
                "Hot steam!\nWait for it...",
                "Gorąca para!\nPoczekaj…",
            )),
            380.0,
        )
        .with(Thing::SteamVent, 600.0)
        .fish_cake_row(670.0, 40.0, 3)
        .with(Thing::SteamVent, 880.0)
        .with(
            Thing::Belt {
                tiles: 4,
                speed: AGAINST_YOU,
            },
            960.0,
        )
        .fish_cake_row(1000.0, 40.0, 5)
        .with(Thing::Courier, 1500.0)
        .gap(230.0)
        .ground(900.0)
        .fish_cake_arc(-220.0, 130.0, 5)
        .with(Thing::Drum, 160.0)
        .fish_cake_arc(80.0, 290.0, 5)
        .with(Thing::SteamVent, 420.0)
        .with(Thing::Kettlebot, 740.0)
}

fn hanging_shelves(course: Course) -> Course {
    course
        .gap(950.0)
        .climb(60.0)
        .ground(1000.0)
        .ledge(-850.0, 0.0, 180.0)
        .fish_cake_row(-830.0, 40.0, 3)
        .ledge(-560.0, 90.0, 180.0)
        .fish_cake_row(-540.0, 130.0, 3)
        .ledge(-270.0, 40.0, 180.0)
        .fish_cake_row(-250.0, 80.0, 3)
        .with(Thing::NoodleStand, 170.0)
        .with(
            Thing::Friend(phrase(
                "That smell! It is the broth!\nHe is already warming it up. Hurry!",
                "Czujesz? To nasz rosół!\nJuż go podgrzewa. Szybko!",
            )),
            520.0,
        )
        .with(Thing::Onigiri, 700.0)
        .with(Thing::Kettlebot, 860.0)
}

fn conveyor_kitchen(course: Course) -> Course {
    course
        .gap(220.0)
        .climb(-50.0)
        .ground(2100.0)
        .fish_cake_arc(-210.0, 130.0, 5)
        .with(
            Thing::Belt {
                tiles: 7,
                speed: AGAINST_YOU,
            },
            200.0,
        )
        .with(Thing::SwingingLog, 520.0)
        .fish_cake_row(450.0, 24.0, 4)
        .with(Thing::Kettlebot, 1050.0)
        .with(Thing::SteamVent, 1240.0)
        .ledge(1320.0, 130.0, 260.0)
        .fish_cake_row(1360.0, 170.0, 4)
        .with(Thing::Courier, 1650.0)
        .with(Thing::Kettlebot, 1950.0)
        .gap(230.0)
        .climb(80.0)
        .ground(900.0)
        .fish_cake_arc(-220.0, 130.0, 5)
        .with(Thing::SteamVent, 300.0)
        .with(Thing::SteamVent, 520.0)
        .fish_cake_row(600.0, 40.0, 5)
}

fn head_table(course: Course) -> Course {
    course
        .gap(200.0)
        .ground(1900.0)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Chat(
                Suzu,
                phrase("His armour is too thick! Wait until he overheats,\nor give him his own rice back!", "Za gruby pancerz! Odbijaj ryż!\nGdy szogun się przegrzeje, tnij!"),
            ),
            230.0,
        )
        .with(Thing::ShogunFight, 1250.0)
        .with(Thing::Finish, 1720.0)
}
