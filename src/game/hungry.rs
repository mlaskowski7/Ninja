use bevy::prelude::*;
use rand::Rng;

use super::body::{Body, Solid, Solids};
use super::effects::Burst;
use super::foe::{Foe, Grit};
use super::gallery::Gallery;
use super::gramps::Gramps;
use super::hero::Hero;
use super::rig::{Pose, Rig};
use super::sound::Sound;
use super::{Screen, Step};
use crate::art::Villager;

const GRAVITY: f32 = 2400.0;
const SIGHT: f32 = 420.0;
const BITE_RANGE: f32 = 105.0;
const WINDUP_SECONDS: f32 = 0.5;
const LUNGE_SECONDS: f32 = 0.34;
const RECOVER_SECONDS: f32 = 0.6;
const STAGGER_SECONDS: f32 = 0.3;
const FED_SECONDS: f32 = 0.75;
const EDGE_PROBE: f32 = 26.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Wander,
    Chase,
    Windup { left: f32 },
    Lunge { left: f32 },
    Recover { left: f32 },
    Stagger { left: f32 },
    Fed { left: f32 },
    Asleep,
    Crouch { left: f32 },
    Leap,
    Dizzy { left: f32 },
}

#[derive(Component, Debug)]
pub struct Hungry {
    villager: Villager,
    pub mood: Mood,
    pub facing: f32,
    stride: f32,
}

struct Temperament {
    health: u8,
    walk: f32,
    chase: f32,
    lunge: f32,
    size: f32,
}

fn temperament(villager: Villager) -> Temperament {
    match villager {
        Villager::Grandpa => Temperament {
            health: 3,
            walk: 38.0,
            chase: 85.0,
            lunge: 330.0,
            size: 1.0,
        },
        Villager::Granny => Temperament {
            health: 2,
            walk: 46.0,
            chase: 110.0,
            lunge: 400.0,
            size: 0.95,
        },
        Villager::Kid => Temperament {
            health: 1,
            walk: 70.0,
            chase: 190.0,
            lunge: 440.0,
            size: 0.74,
        },
        Villager::BigGramps => Temperament {
            health: 26,
            walk: 0.0,
            chase: 75.0,
            lunge: 620.0,
            size: villager.magnification(),
        },
    }
}

impl Hungry {
    pub fn new(villager: Villager) -> Self {
        Self {
            villager,
            mood: Mood::Wander,
            facing: -1.0,
            stride: 0.0,
        }
    }

    pub fn in_mood(self, mood: Mood) -> Self {
        Self { mood, ..self }
    }

    pub fn is_lunging(&self) -> bool {
        matches!(self.mood, Mood::Lunge { .. } | Mood::Leap)
    }

    fn react(&mut self, foe: &mut Foe) {
        if foe.is_fed() && !matches!(self.mood, Mood::Fed { .. }) {
            self.mood = Mood::Fed { left: FED_SECONDS };
        } else if foe.is_reeling && !foe.is_fed() {
            self.mood = Mood::Stagger {
                left: STAGGER_SECONDS,
            };
        }
        foe.is_reeling = false;
        foe.is_harmful = self.is_lunging();
    }

    fn think(&mut self, to_hero: Vec2, seconds: f32) {
        let distance = to_hero.x.abs();
        let can_see = distance < SIGHT && to_hero.y.abs() < 170.0;
        let can_bite = distance < BITE_RANGE && to_hero.y.abs() < 80.0;
        self.mood = match self.mood {
            Mood::Wander if can_see => Mood::Chase,
            Mood::Chase if can_bite => Mood::Windup {
                left: WINDUP_SECONDS,
            },
            Mood::Chase if distance > SIGHT * 1.5 => Mood::Wander,
            Mood::Windup { left } if left <= 0.0 => Mood::Lunge {
                left: LUNGE_SECONDS,
            },
            Mood::Lunge { left } if left <= 0.0 => Mood::Recover {
                left: RECOVER_SECONDS,
            },
            Mood::Recover { left } | Mood::Stagger { left } if left <= 0.0 => Mood::Chase,
            mood => mood.after(seconds),
        };
        if matches!(self.mood, Mood::Chase | Mood::Windup { .. }) && distance > 6.0 {
            self.facing = to_hero.x.signum();
        }
    }

    pub fn stride_along(&mut self, speed: f32, seconds: f32) {
        self.stride += speed.abs() * 0.07 * seconds / self.villager.magnification();
    }

    pub fn speed(&self) -> Option<f32> {
        let temperament = temperament(self.villager);
        match self.mood {
            Mood::Wander => Some(temperament.walk),
            Mood::Chase => Some(temperament.chase),
            Mood::Lunge { .. } => Some(temperament.lunge),
            Mood::Windup { .. }
            | Mood::Recover { .. }
            | Mood::Fed { .. }
            | Mood::Asleep
            | Mood::Crouch { .. }
            | Mood::Dizzy { .. } => Some(0.0),
            Mood::Stagger { .. } | Mood::Leap => None,
        }
    }
}

impl Mood {
    pub fn after(self, seconds: f32) -> Self {
        match self {
            Self::Wander | Self::Chase | Self::Asleep | Self::Leap => self,
            Self::Crouch { left } => Self::Crouch {
                left: left - seconds,
            },
            Self::Dizzy { left } => Self::Dizzy {
                left: left - seconds,
            },
            Self::Windup { left } => Self::Windup {
                left: left - seconds,
            },
            Self::Lunge { left } => Self::Lunge {
                left: left - seconds,
            },
            Self::Recover { left } => Self::Recover {
                left: left - seconds,
            },
            Self::Stagger { left } => Self::Stagger {
                left: left - seconds,
            },
            Self::Fed { left } => Self::Fed {
                left: left - seconds,
            },
        }
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Head,
    Jaw,
    Body,
    FrontHand,
    BackHand,
    FrontFoot,
    BackFoot,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, think.in_set(Step::Think))
        .add_systems(
            Update,
            react_to_food
                .after(super::combat::serve_foes)
                .before(super::combat::bite)
                .in_set(Step::Fight),
        )
        .add_systems(Update, shamble.in_set(Step::Move))
        .add_systems(
            Update,
            (animate, show_feelings, leave_when_fed).in_set(Step::Show),
        );
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, villager: Villager, at: Vec2) -> Entity {
    let art = gallery.hungry(villager);
    let parts = [
        (Part::BackHand, &art.hand, -0.4),
        (Part::BackFoot, &art.foot, -0.3),
        (Part::FrontFoot, &art.foot, -0.2),
        (Part::Body, &art.body, 0.0),
        (Part::Jaw, &art.jaw, 0.1),
        (Part::Head, &art.head, 0.2),
        (Part::FrontHand, &art.hand, 0.3),
    ];
    let size = temperament(villager).size;
    commands
        .spawn((
            Hungry::new(villager),
            appetite(villager),
            Body::new(38.0 * size, 96.0 * size),
            Transform::from_translation(at.extend(5.0)),
            Visibility::default(),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|hungry| {
            hungry
                .spawn((
                    Transform::from_scale(Vec3::splat(size)),
                    Visibility::default(),
                ))
                .with_children(|scaled| {
                    scaled.spawn(Rig::default()).with_children(|rig| {
                        for (part, picture, depth) in parts {
                            rig.spawn((
                                part,
                                picture.sprite_shrunk(villager.magnification()),
                                Transform::from_xyz(0.0, 40.0, depth),
                            ));
                        }
                    });
                });
        })
        .id()
}

fn appetite(villager: Villager) -> Foe {
    let grit = match villager {
        Villager::BigGramps => Grit::Steadfast,
        Villager::Grandpa | Villager::Granny | Villager::Kid => Grit::Flinches,
    };
    Foe::new(temperament(villager).health, grit)
}

fn react_to_food(mut crowd: Query<(&mut Hungry, &mut Foe)>) {
    for (mut hungry, mut foe) in &mut crowd {
        hungry.react(&mut foe);
    }
}

fn think(
    time: Res<Time>,
    hero: Single<(&Transform, &Hero)>,
    mut crowd: Query<(&mut Hungry, &Transform), (With<Body>, Without<Gramps>)>,
    mut sounds: MessageWriter<Sound>,
) {
    let (target, hero) = *hero;
    for (mut hungry, transform) in &mut crowd {
        let to_hero = (target.translation - transform.translation).truncate();
        let visible_offset = if hero.is_fainted() {
            Vec2::splat(f32::MAX)
        } else {
            to_hero
        };
        let previous = hungry.mood;
        hungry.think(visible_offset, time.delta_secs());
        let has_noticed = previous == Mood::Wander && hungry.mood == Mood::Chase;
        if has_noticed && rand::rng().random_bool(0.7) {
            sounds.write(Sound::Groan);
        }
    }
}

fn shamble(
    time: Res<Time>,
    solids: Res<Solids>,
    mut crowd: Query<(&mut Hungry, &mut Body, &mut Transform), Without<Gramps>>,
) {
    let seconds = time.delta_secs();
    for (mut hungry, mut body, mut transform) in &mut crowd {
        let feet = transform.translation.truncate();
        let toe = feet + vec2(hungry.facing * EDGE_PROBE, -8.0);
        let is_at_edge = body.is_grounded && !is_solid_at(toe, &solids.0);
        if hungry.mood == Mood::Wander && (is_at_edge || body.is_against_wall) {
            hungry.facing = -hungry.facing;
        }
        match hungry.speed() {
            Some(_) if is_at_edge => body.velocity.x = 0.0,
            Some(speed) => body.velocity.x = hungry.facing * speed,
            None => body.velocity.x.smooth_nudge(&0.0, 6.0, seconds),
        }
        body.velocity.y -= GRAVITY * seconds;
        hungry.stride_along(body.velocity.x, seconds);
        let feet = body.advance(feet, &solids.0, seconds);
        transform.translation = feet.extend(transform.translation.z);
    }
}

fn is_solid_at(point: Vec2, solids: &[Solid]) -> bool {
    solids.iter().any(|solid| solid.area.contains(point))
}

fn animate(
    time: Res<Time>,
    crowd: Query<&Hungry>,
    parents: Query<&ChildOf>,
    mut rigs: Query<(Entity, &mut Rig, &Children)>,
    mut parts: Query<(&Part, &mut Transform)>,
) {
    for (entity, mut rig, children) in &mut rigs {
        let Some(hungry) = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| crowd.get(ancestor).ok())
        else {
            continue;
        };
        rig.facing = hungry.facing;
        for child in children {
            if let Ok((part, mut transform)) = parts.get_mut(*child) {
                pose(*part, hungry, time.elapsed_secs()).settle(&mut transform, time.delta_secs());
            }
        }
    }
}

fn pose(part: Part, hungry: &Hungry, now: f32) -> Pose {
    match hungry.mood {
        Mood::Wander | Mood::Chase => shambling(part, hungry, now),
        Mood::Windup { .. } => gaping(part, now),
        Mood::Lunge { .. } => lunging(part),
        Mood::Recover { .. } | Mood::Dizzy { .. } => puzzled(part, now),
        Mood::Asleep => dozing(part, now),
        Mood::Crouch { .. } => crouching(part, now),
        Mood::Leap => flopping(part),
        Mood::Stagger { .. } => staggered(part),
        Mood::Fed { .. } => blissful(part, now),
    }
}

fn shambling(part: Part, hungry: &Hungry, now: f32) -> Pose {
    let sway = hungry.stride.sin();
    let foot = |phase: f32| {
        let (sin, cos) = (hungry.stride + phase).sin_cos();
        Pose::at(cos * 13.0, 7.0 + sin.max(0.0) * 9.0)
    };
    match part {
        Part::Head => Pose::at(sway * 3.0, 73.0 + sway.abs() * 3.0).turned(sway * 7.0),
        Part::Jaw => {
            Pose::at(3.0 + sway * 3.0, 51.0 + (now * 5.0).sin() * 2.0).turned(-5.0 + sway * 5.0)
        }
        Part::Body => Pose::at(0.0, 28.0).turned(sway * 4.0),
        Part::FrontHand => Pose::at(33.0, 44.0 + (now * 4.0).sin() * 4.0).turned(8.0),
        Part::BackHand => Pose::at(27.0, 36.0 + (now * 4.0 + 1.5).sin() * 4.0).turned(-6.0),
        Part::FrontFoot => foot(0.0),
        Part::BackFoot => foot(std::f32::consts::PI),
    }
}

fn gaping(part: Part, now: f32) -> Pose {
    let tremble = (now * 60.0).sin() * 1.6;
    match part {
        Part::Head => Pose::at(-13.0 + tremble, 82.0).turned(27.0),
        Part::Jaw => Pose::at(-2.0 + tremble, 45.0)
            .turned(-17.0)
            .scaled(vec2(1.05, 1.25)),
        Part::Body => Pose::at(-5.0, 28.0).turned(12.0),
        Part::FrontHand => Pose::at(12.0, 72.0).turned(65.0),
        Part::BackHand => Pose::at(-26.0, 70.0).turned(95.0),
        Part::FrontFoot => Pose::at(12.0, 7.0),
        Part::BackFoot => Pose::at(-13.0, 7.0),
    }
}

fn lunging(part: Part) -> Pose {
    match part {
        Part::Head => Pose::at(20.0, 60.0).turned(-12.0),
        Part::Jaw => Pose::at(18.0, 40.0).turned(-10.0),
        Part::Body => Pose::at(4.0, 26.0).turned(-26.0),
        Part::FrontHand => Pose::at(47.0, 47.0),
        Part::BackHand => Pose::at(44.0, 33.0),
        Part::FrontFoot => Pose::at(12.0, 8.0),
        Part::BackFoot => Pose::at(-26.0, 14.0).turned(-34.0),
    }
}

fn puzzled(part: Part, now: f32) -> Pose {
    match part {
        Part::Head => Pose::at(3.0, 68.0).turned((now * 7.0).sin() * 9.0),
        Part::Jaw => Pose::at(6.0, 47.0 + (now * 16.0).sin() * 3.0),
        Part::Body => Pose::at(0.0, 27.0),
        Part::FrontHand => Pose::at(22.0, 22.0).turned(-60.0),
        Part::BackHand => Pose::at(-18.0, 22.0).turned(-70.0),
        Part::FrontFoot => Pose::at(10.0, 7.0),
        Part::BackFoot => Pose::at(-10.0, 7.0),
    }
}

fn dozing(part: Part, now: f32) -> Pose {
    let breath = (now * 2.0).sin();
    match part {
        Part::Head => Pose::at(9.0, 62.0 + breath * 2.0).turned(-20.0),
        Part::Jaw => Pose::at(14.0, 41.0 + breath * 1.5).turned(-18.0),
        Part::Body => Pose::at(0.0, 27.0).scaled(vec2(1.0 + breath * 0.04, 1.0 + breath * 0.05)),
        Part::FrontHand => Pose::at(15.0, 24.0 + breath).turned(-70.0),
        Part::BackHand => Pose::at(-14.0, 24.0 + breath).turned(-80.0),
        Part::FrontFoot => Pose::at(11.0, 7.0),
        Part::BackFoot => Pose::at(-10.0, 7.0),
    }
}

fn crouching(part: Part, now: f32) -> Pose {
    let tremble = (now * 50.0).sin();
    match part {
        Part::Head => Pose::at(5.0 + tremble, 50.0).turned(-8.0),
        Part::Jaw => Pose::at(8.0 + tremble, 32.0),
        Part::Body => Pose::at(0.0, 19.0).scaled(vec2(1.2, 0.72)),
        Part::FrontHand => Pose::at(-20.0, 18.0).turned(-150.0),
        Part::BackHand => Pose::at(-32.0, 22.0).turned(-160.0),
        Part::FrontFoot => Pose::at(15.0, 7.0),
        Part::BackFoot => Pose::at(-15.0, 7.0),
    }
}

fn flopping(part: Part) -> Pose {
    match part {
        Part::Head => Pose::at(6.0, 76.0).turned(10.0),
        Part::Jaw => Pose::at(8.0, 48.0).turned(-14.0),
        Part::Body => Pose::at(0.0, 32.0).scaled(vec2(1.1, 1.0)),
        Part::FrontHand => Pose::at(38.0, 74.0).turned(60.0),
        Part::BackHand => Pose::at(-36.0, 74.0).turned(120.0),
        Part::FrontFoot => Pose::at(20.0, 12.0).turned(30.0),
        Part::BackFoot => Pose::at(-20.0, 12.0).turned(-30.0),
    }
}

fn staggered(part: Part) -> Pose {
    match part {
        Part::Head => Pose::at(-16.0, 73.0).turned(28.0),
        Part::Jaw => Pose::at(2.0, 46.0).turned(-10.0),
        Part::Body => Pose::at(-3.0, 28.0).turned(18.0),
        Part::FrontHand => Pose::at(26.0, 62.0).turned(50.0),
        Part::BackHand => Pose::at(-30.0, 60.0).turned(120.0),
        Part::FrontFoot => Pose::at(18.0, 14.0).turned(22.0),
        Part::BackFoot => Pose::at(-8.0, 7.0),
    }
}

fn blissful(part: Part, now: f32) -> Pose {
    let hover = (now * 6.0).sin() * 3.0;
    match part {
        Part::Head => Pose::at(0.0, 80.0 + hover).turned((now * 5.0).sin() * 6.0),
        Part::Jaw => Pose::at(3.0, 60.0 + hover),
        Part::Body => Pose::at(0.0, 33.0 + hover).scaled(vec2(1.18, 1.05)),
        Part::FrontHand => Pose::at(14.0, 34.0 + hover).turned(150.0),
        Part::BackHand => Pose::at(-6.0, 34.0 + hover).turned(30.0),
        Part::FrontFoot => Pose::at(10.0, 9.0 + hover).turned(-14.0),
        Part::BackFoot => Pose::at(-10.0, 9.0 + hover).turned(-14.0),
    }
}

fn show_feelings(
    gallery: Res<Gallery>,
    crowd: Query<(&Hungry, &Foe)>,
    parents: Query<&ChildOf>,
    mut parts: Query<(Entity, &Part, &mut Sprite)>,
) {
    for (entity, part, mut sprite) in &mut parts {
        let Some((hungry, foe)) = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| crowd.get(ancestor).ok())
        else {
            continue;
        };
        sprite.color = match hungry.mood {
            _ if foe.is_flashing() => Color::srgb(4.0, 4.0, 4.0),
            Mood::Windup { .. } | Mood::Crouch { .. } => Color::srgb(1.25, 0.82, 0.72),
            Mood::Fed { left } => {
                Color::WHITE.with_alpha((left / FED_SECONDS * 2.0).clamp(0.0, 1.0))
            }
            _ => Color::WHITE,
        };
        if foe.is_fed() && *part == Part::Head {
            sprite.image = gallery.hungry(hungry.villager).fed_head.image().clone();
        }
    }
}

fn leave_when_fed(
    mut commands: Commands,
    crowd: Query<(Entity, &Hungry, &Transform)>,
    mut bursts: MessageWriter<Burst>,
) {
    for (entity, hungry, transform) in &crowd {
        let is_gone = matches!(hungry.mood, Mood::Fed { left } if left <= 0.0);
        let has_fallen = transform.translation.y < -600.0;
        if is_gone || has_fallen {
            bursts.write(Burst::Steam(
                transform.translation.truncate() + Vec2::Y * 50.0,
            ));
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn villager_always_telegraphs_before_lunging() {
        let mut hungry = Hungry::new(Villager::Grandpa);
        let nearby = vec2(50.0, 0.0);
        hungry.think(nearby, 0.016);
        assert_eq!(hungry.mood, Mood::Chase);
        hungry.think(nearby, 0.016);
        assert!(matches!(hungry.mood, Mood::Windup { .. }));
        assert!(!hungry.is_lunging());
        for _ in 0..40 {
            hungry.think(nearby, 0.016);
        }
        assert!(hungry.is_lunging());
    }

    #[test]
    fn grandpa_staggers_until_his_third_portion() {
        let mut hungry = Hungry::new(Villager::Grandpa);
        let mut foe = appetite(Villager::Grandpa);
        for _ in 0..2 {
            foe.feed(1);
            hungry.react(&mut foe);
            assert!(matches!(hungry.mood, Mood::Stagger { .. }));
        }
        foe.feed(1);
        hungry.react(&mut foe);
        assert!(matches!(hungry.mood, Mood::Fed { .. }));
    }
}
