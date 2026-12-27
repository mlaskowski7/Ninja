use super::cast::Speaker::Hero;
use super::course::{Course, Thing};
use crate::art::Villager::{Grandpa, Granny, Kid};

pub fn lantern_night() -> Course {
    let course = onto_the_roofs(Course::default());
    let course = special_delivery(course);
    let course = firework_alley(course);
    let course = washing_day(course);
    let course = festival_square(course);
    top_of_the_town(course)
}

fn onto_the_roofs(course: Course) -> Course {
    course
        .ground(1050.0)
        .with(Thing::NoodleStand, 170.0)
        .with(
            Thing::Chat(
                Hero,
                "Lantern Town. Everybody is at the festival,\nso nobody is on the roofs. Almost nobody.",
            ),
            240.0,
        )
        .fish_cake_row(430.0, 40.0, 5)
        .with(Thing::Hungry(Granny), 820.0)
        .gap(190.0)
        .climb(50.0)
        .ground(560.0)
        .fish_cake_arc(-190.0, 130.0, 5)
        .with(Thing::Hungry(Kid), 300.0)
        .with(Thing::Hungry(Kid), 400.0)
        .gap(210.0)
        .climb(60.0)
        .ground(620.0)
        .with(Thing::Drum, 440.0)
        .fish_cake_arc(360.0, 290.0, 5)
}

fn special_delivery(course: Course) -> Course {
    course
        .gap(180.0)
        .climb(-40.0)
        .ground(1500.0)
        .with(Thing::NoodleStand, 170.0)
        .with(Thing::ChopstickBundle, 330.0)
        .with(Thing::Sign("Slash a parcel:\nreturn to sender!"), 560.0)
        .with(
            Thing::Chat(
                Hero,
                "Express couriers! Their parcels have spikes.\nWho puts spikes on a parcel?",
            ),
            420.0,
        )
        .with(Thing::Courier, 1000.0)
        .fish_cake_row(1080.0, 40.0, 4)
        .with(Thing::Hungry(Grandpa), 1330.0)
        .gap(230.0)
        .climb(80.0)
        .ground(700.0)
        .fish_cake_arc(-220.0, 130.0, 5)
        .with(Thing::Courier, 520.0)
        .with(Thing::Onigiri, 620.0)
}

fn firework_alley(course: Course) -> Course {
    course
        .gap(200.0)
        .climb(-30.0)
        .ground(1500.0)
        .with(Thing::NoodleStand, 160.0)
        .with(Thing::Sign("Festival fireworks!\nWait for it..."), 380.0)
        .with(Thing::Firework, 620.0)
        .fish_cake_row(690.0, 40.0, 3)
        .with(Thing::Firework, 900.0)
        .fish_cake_row(970.0, 40.0, 3)
        .with(Thing::Firework, 1180.0)
        .with(Thing::Hungry(Grandpa), 1380.0)
        .gap(220.0)
        .ground(900.0)
        .fish_cake_arc(-210.0, 130.0, 5)
        .with(Thing::HangingLog, 260.0)
        .fish_cake_row(190.0, 24.0, 4)
        .with(Thing::Firework, 520.0)
        .with(Thing::Courier, 780.0)
}

fn washing_day(course: Course) -> Course {
    course
        .gap(900.0)
        .climb(40.0)
        .ground(1100.0)
        .ledge(-800.0, 40.0, 190.0)
        .fish_cake_row(-770.0, 80.0, 3)
        .ledge(-510.0, 130.0, 190.0)
        .fish_cake_row(-480.0, 170.0, 3)
        .ledge(-220.0, 60.0, 170.0)
        .with(
            Thing::Suzu("{hero}, go home! He is watching.\nI cannot lose this parcel."),
            560.0,
        )
        .with(Thing::Onigiri, 160.0)
        .with(Thing::Drum, 300.0)
        .fish_cake_arc(230.0, 290.0, 5)
        .with(Thing::Hungry(Granny), 820.0)
        .with(Thing::Hungry(Kid), 920.0)
}

fn festival_square(course: Course) -> Course {
    course
        .gap(210.0)
        .ground(1900.0)
        .with(Thing::NoodleStand, 170.0)
        .with(
            Thing::Chat(
                Hero,
                "\"He.\" Always \"he\". When I find out\nwho \"he\" is, he gets a dumpling too.",
            ),
            230.0,
        )
        .with(Thing::SwingingLog, 520.0)
        .fish_cake_row(450.0, 24.0, 4)
        .with(Thing::Courier, 900.0)
        .with(Thing::Firework, 1080.0)
        .ledge(1160.0, 130.0, 260.0)
        .fish_cake_row(1200.0, 170.0, 4)
        .with(Thing::Hungry(Grandpa), 1300.0)
        .with(Thing::Courier, 1640.0)
        .with(Thing::Onigiri, 1760.0)
        .gap(230.0)
        .climb(80.0)
        .ground(800.0)
        .fish_cake_arc(-220.0, 130.0, 5)
        .with(Thing::Firework, 260.0)
        .with(Thing::Firework, 460.0)
        .fish_cake_row(560.0, 40.0, 4)
}

fn top_of_the_town(course: Course) -> Course {
    course
        .gap(200.0)
        .climb(60.0)
        .ground(1900.0)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Chat(Hero, "She stopped running.\nSuzu never stops running."),
            230.0,
        )
        .with(Thing::SuzuFight, 1250.0)
        .with(Thing::Finish, 1720.0)
}
