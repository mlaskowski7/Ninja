use super::cast::Speaker::Hero;
use super::course::{Course, Thing};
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
        .with(Thing::Sign("Arrows or A D to run\nSpace to jump"), 440.0)
        .with(
            Thing::Chat(
                Hero,
                "Drops of soup on the road. Still warm.\nThe thief is not far ahead.",
            ),
            260.0,
        )
        .fish_cake_row(560.0, 40.0, 5)
        .with(Thing::Sawhorse, 900.0)
        .fish_cake_arc(810.0, 110.0, 5)
        .with(Thing::Sign("J or X to slash"), 1100.0)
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
                "They only want dinner. One good dumpling\nto the face and they go back to bed.",
            ),
            40.0,
        )
        .with(Thing::Drum, 110.0)
        .with(Thing::Sign("Boing!"), 250.0)
        .fish_cake_arc(70.0, 290.0, 5)
        .gap(170.0)
        .climb(60.0)
        .ground(760.0)
        .with(Thing::Sign("Down or S to slide"), 150.0)
        .with(Thing::HangingLog, 430.0)
        .fish_cake_row(360.0, 24.0, 4)
        .with(Thing::Hungry(Kid), 690.0)
        .gap(270.0)
        .ground(520.0)
        .with(Thing::Sign("Jump again in the air"), -370.0)
        .fish_cake_arc(-250.0, 150.0, 6)
        .with(Thing::Sign("Sticky rice!\nJump it or slash it"), 170.0)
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
                "Shoe prints. Very shiny ones.\nPlease let me be wrong about this.",
            ),
            260.0,
        )
        .with(Thing::Sign("K or C to throw\nchopsticks"), 640.0)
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
            Thing::Suzu("Turn around, {hero}. Please.\nYou never could catch me anyway."),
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
                "It really is her. And she looked scared.\nSuzu is never scared.",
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
        .with(Thing::Sign("Is the ground\nshaking?"), 420.0)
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
        .with(Thing::Sign("Free samples\n<- that way"), 1270.0)
}

fn head_of_the_queue(course: Course) -> Course {
    course
        .gap(160.0)
        .ground(1900.0)
        .with(Thing::NoodleStand, 160.0)
        .with(Thing::Sign("Please queue here"), 380.0)
        .with(
            Thing::Chat(Hero, "That is not thunder.\nThat is somebody snoring."),
            210.0,
        )
        .with(Thing::BigGramps, 1250.0)
        .with(Thing::Finish, 1720.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::body::SolidKind;
    use crate::game::hero::{DOUBLE_JUMP_HEIGHT, DOUBLE_JUMP_REACH};

    #[test]
    fn every_solid_can_be_reached_from_an_earlier_one() {
        let course = bamboo_road();
        for solid in course.solids.iter().filter(|solid| solid.area.min.x > 0.0) {
            let is_reachable = course.solids.iter().any(|from| {
                let gap = solid.area.min.x - from.area.max.x;
                let climb = solid.area.max.y - from.area.max.y;
                from.area.min.x < solid.area.min.x
                    && gap <= DOUBLE_JUMP_REACH
                    && climb <= DOUBLE_JUMP_HEIGHT
            });
            assert!(is_reachable, "nothing leads to {:?}", solid.area);
        }
    }

    #[test]
    fn walkers_and_stands_rest_on_solid_ground() {
        let course = bamboo_road();
        let grounded = course.placements.iter().filter(|placement| {
            matches!(
                placement.thing,
                Thing::Hungry(_)
                    | Thing::BigGramps
                    | Thing::NoodleStand
                    | Thing::Sawhorse
                    | Thing::Finish
            )
        });
        for placement in grounded {
            let has_floor = course.solids.iter().any(|solid| {
                solid.kind == SolidKind::Block
                    && solid.area.max.y == placement.at.y
                    && (solid.area.min.x + 40.0..solid.area.max.x - 40.0).contains(&placement.at.x)
            });
            assert!(has_floor, "{placement:?} floats");
        }
    }
}
