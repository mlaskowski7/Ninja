use super::cast::Speaker::Hero;
use super::course::{Course, Thing};
use super::i18n::phrase;
use crate::art::Villager::{Grandpa, Granny, Kid};

pub fn bamboo_road() -> Course {
    let course = stroll_out_of_the_village(Course::default());
    let course = first_leaps(course);
    let course = chopstick_grove(course);
    let course = high_ledges(course);
    let course = crowded_road(course);
    let course = stampede(course);
    head_of_the_queue(course)
}

fn stroll_out_of_the_village(course: Course) -> Course {
    course
        .ground(1500.0)
        .with(Thing::NoodleStand, 170.0)
        .with(
            Thing::Lesson(
                phrase(
                    "Arrows or A D to run\nSpace to jump",
                    "Bieg: ← → lub A/D\nSpacja: skok",
                ),
                phrase(
                    "Stick or D-pad to run\nBottom to jump",
                    "Bieg: gałka lub krzyżak\nDolny: skok",
                ),
            ),
            440.0,
        )
        .with(
            Thing::Chat(
                Hero,
                phrase(
                    "Drops of soup on the road. Still warm.\nThe thief is not far ahead.",
                    "Krople rosołu na drodze. Jeszcze ciepłe.\nKtoś tu był przed chwilą.",
                ),
            ),
            260.0,
        )
        .fish_cake_row(560.0, 40.0, 5)
        .with(Thing::Sawhorse, 900.0)
        .fish_cake_arc(810.0, 110.0, 5)
        .with(
            Thing::Lesson(
                phrase("J or X to slash", "J lub X: cięcie"),
                phrase("Left button to slash", "Lewy: cięcie"),
            ),
            1100.0,
        )
        .with(Thing::Hungry(Grandpa), 1340.0)
}

fn first_leaps(course: Course) -> Course {
    course
        .gap(150.0)
        .ground(620.0)
        .with(Thing::Hungry(Granny), 420.0)
        .with(
            Thing::Chat(
                Hero,
                phrase("They only want dinner. One good dumpling\nto the face and they go back to bed.", "Chcą tylko kolacji. Wystarczy trafić\npierożkiem w buzię i wracają spać."),
            ),
            40.0,
        )
        .with(Thing::Drum, 110.0)
        .with(Thing::Sign(phrase("Boing!", "Hop!")), 250.0)
        .fish_cake_arc(70.0, 290.0, 5)
        .gap(170.0)
        .climb(60.0)
        .ground(760.0)
        .with(
            Thing::Lesson(phrase("Down or S to slide", "Dół lub S: wślizg"), phrase("Right button to slide", "Prawy: wślizg")),
            150.0,
        )
        .with(Thing::HangingLog, 430.0)
        .fish_cake_row(360.0, 24.0, 4)
        .with(Thing::Hungry(Kid), 690.0)
        .gap(270.0)
        .ground(520.0)
        .with(Thing::Sign(phrase("Jump again in the air", "W powietrzu\nskocz jeszcze raz")), -370.0)
        .fish_cake_arc(-250.0, 150.0, 6)
        .with(Thing::Sign(phrase("Sticky rice!\nJump it or slash it", "Kleisty ryż!\nPrzeskocz lub tnij")), 170.0)
        .with(Thing::StickyBush, 330.0)
        .with(Thing::Onigiri, 440.0)
}

fn chopstick_grove(course: Course) -> Course {
    course
        .climb(-60.0)
        .gap(160.0)
        .ground(1700.0)
        .with(Thing::NoodleStand, 200.0)
        .with(Thing::ChopstickBundle, 480.0)
        .with(
            Thing::Chat(
                Hero,
                phrase(
                    "Shoe prints. Very shiny ones.\nPlease let me be wrong about this.",
                    "Ślady butów. Aż się błyszczą.\nOby to nie było to, co myślę.",
                ),
            ),
            260.0,
        )
        .with(
            Thing::Lesson(
                phrase("K or C to throw\nchopsticks", "K lub C:\nrzut pałeczką"),
                phrase(
                    "Top button to throw\nchopsticks",
                    "Górny przycisk:\nrzut pałeczką",
                ),
            ),
            640.0,
        )
        .with(Thing::Hungry(Grandpa), 860.0)
        .with(Thing::Hungry(Granny), 960.0)
        .ledge(1060.0, 130.0, 260.0)
        .fish_cake_row(1100.0, 170.0, 4)
        .with(Thing::SwingingLog, 1430.0)
        .with(Thing::Hungry(Kid), 1580.0)
        .with(Thing::Hungry(Kid), 1640.0)
}

fn high_ledges(course: Course) -> Course {
    course
        .gap(640.0)
        .ground(900.0)
        .ledge(-540.0, 60.0, 170.0)
        .fish_cake_row(-520.0, 100.0, 3)
        .ledge(-260.0, 120.0, 170.0)
        .fish_cake_row(-240.0, 160.0, 3)
        .with(Thing::Drum, 130.0)
        .fish_cake_row(90.0, 300.0, 4)
        .with(Thing::StickyBush, 290.0)
        .with(
            Thing::Suzu(phrase(
                "Turn around, {hero}. Please.\nYou never could catch me anyway.",
                "{hero}, zawróć. Proszę.\nPrzecież i tak mnie nie dogonisz.",
            )),
            520.0,
        )
        .with(Thing::Hungry(Granny), 400.0)
        .with(Thing::Sawhorse, 600.0)
        .with(Thing::Hungry(Grandpa), 780.0)
        .with(Thing::Onigiri, 700.0)
}

fn crowded_road(course: Course) -> Course {
    course
        .gap(180.0)
        .climb(70.0)
        .ground(1650.0)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Chat(
                Hero,
                phrase(
                    "It really is her. And she looked scared.\nSuzu is never scared.",
                    "To naprawdę ona. I chyba się boi.\nA Suzu nigdy się nie boi.",
                ),
            ),
            200.0,
        )
        .with(Thing::Hungry(Kid), 520.0)
        .with(Thing::Hungry(Kid), 620.0)
        .with(Thing::SwingingLog, 800.0)
        .fish_cake_row(730.0, 24.0, 4)
        .with(Thing::Drum, 380.0)
        .fish_cake_arc(330.0, 280.0, 6)
        .with(Thing::Hungry(Grandpa), 1080.0)
        .with(Thing::Hungry(Granny), 1160.0)
        .with(Thing::Hungry(Grandpa), 1240.0)
        .with(Thing::Drum, 1420.0)
        .fish_cake_arc(1330.0, 290.0, 6)
}

fn stampede(course: Course) -> Course {
    course
        .gap(170.0)
        .ground(2100.0)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Sign(phrase(
                "Is the ground\nshaking?",
                "Czy ta ziemia\nsię trzęsie?",
            )),
            420.0,
        )
        .with(Thing::Stampede, 640.0)
        .fish_cake_row(800.0, 40.0, 5)
        .with(Thing::Sawhorse, 1200.0)
        .fish_cake_arc(1110.0, 110.0, 5)
        .with(Thing::HangingLog, 1640.0)
        .fish_cake_row(1560.0, 24.0, 4)
        .gap(160.0)
        .ground(1600.0)
        .with(Thing::Drum, 200.0)
        .fish_cake_row(220.0, 290.0, 5)
        .with(Thing::Sawhorse, 420.0)
        .with(Thing::Sawhorse, 780.0)
        .fish_cake_row(880.0, 40.0, 5)
        .with(
            Thing::Sign(phrase(
                "Free samples\n<- that way",
                "Darmowe próbki\n← tędy",
            )),
            1270.0,
        )
}

fn head_of_the_queue(course: Course) -> Course {
    course
        .gap(160.0)
        .ground(1900.0)
        .with(Thing::NoodleStand, 160.0)
        .with(
            Thing::Sign(phrase("Please queue here", "Tu jest kolejka")),
            380.0,
        )
        .with(
            Thing::Chat(
                Hero,
                phrase(
                    "That is not thunder.\nThat is somebody snoring.",
                    "To nie grzmot.\nKtoś tu chrapie.",
                ),
            ),
            210.0,
        )
        .with(Thing::BigGramps, 1250.0)
        .with(Thing::Finish, 1720.0)
}
