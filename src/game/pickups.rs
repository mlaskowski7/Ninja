use bevy::prelude::*;

use super::body::Body;
use super::chapter::Chapter;
use super::combat::Bump;
use super::effects::Burst;
use super::hero::{Hero, MAX_ONIGIRI};
use super::i18n::{Phrase, phrase};
use super::sound::Sound;
use super::story::Tale;
use super::whispers::Whisper;
use super::{Screen, Step};

const STICKY_SECONDS: f32 = 1.6;
const PICKUP_SIZE: Vec2 = vec2(38.0, 38.0);
const STAND_SIZE: Vec2 = vec2(150.0, 160.0);
const BOB_HEIGHT: f32 = 5.0;
const STEPS_PER_METRE: f32 = 40.0;
const FISH_CAKE_POINTS: u32 = 5;
const GUEST_POINTS: u32 = 10;
const CAKE_LOVER_PERCENT: u32 = 80;

#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct Journey {
    pub fish_cake: u32,
    pub fish_cake_total: u32,
    pub checkpoint: Vec2,
    pub seconds: f32,
    pub faints: u32,
    pub fed: u32,
    pub distance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Medals {
    pub is_full: bool,
    pub is_unhurt: bool,
}

impl Medals {
    pub fn len_earned(self) -> u8 {
        1 + u8::from(self.is_full) + u8::from(self.is_unhurt)
    }
}

impl Journey {
    pub fn metres(&self) -> u32 {
        (self.distance / STEPS_PER_METRE) as u32
    }

    pub fn score(&self) -> u32 {
        self.metres() + self.fish_cake * FISH_CAKE_POINTS + self.fed * GUEST_POINTS
    }

    pub fn medals(&self) -> Medals {
        Medals {
            is_full: self.fish_cake >= self.cake_goal(),
            is_unhurt: self.faints == 0,
        }
    }

    pub fn cake_goal(&self) -> u32 {
        (self.fish_cake_total * CAKE_LOVER_PERCENT).div_ceil(100)
    }

    pub fn hundredths(&self) -> u32 {
        (self.seconds * 100.0).round() as u32
    }

    pub fn clock(&self) -> (u32, u32) {
        let seconds = self.seconds as u32;
        (seconds / 60, seconds % 60)
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pickup {
    FishCake,
    Onigiri,
    Chopsticks,
}

#[derive(Component, Debug)]
pub struct Bobbing {
    pub rest: f32,
}

#[derive(Component, Debug)]
pub struct Hazard {
    pub size: Vec2,
}

#[derive(Component, Debug)]
pub struct Breakable {
    pub size: Vec2,
}

impl Breakable {
    pub fn area(&self, center: Vec2) -> Rect {
        Rect::from_center_size(center, self.size)
    }
}

#[derive(Component, Debug)]
pub struct StickyBush;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoodleStand {
    Cold,
    Steaming,
}

#[derive(Component, Debug)]
pub struct Finish;

pub fn plugin(app: &mut App) {
    app.init_resource::<Journey>()
        .add_systems(
            Update,
            (collect, stumble, stick, warm_stand, arrive)
                .after(super::combat::serve_foes)
                .before(super::combat::bump_hero)
                .in_set(Step::Fight),
        )
        .add_systems(Update, bob.in_set(Step::Show));
}

fn whisper(words: Phrase, spot: Vec2) -> Whisper {
    Whisper {
        words,
        at: spot + Vec2::Y * 95.0,
        seconds: 1.8,
    }
}

fn collect(
    mut commands: Commands,
    mut journey: ResMut<Journey>,
    player: Single<(&mut Hero, &Body, &Transform)>,
    pickups: Query<(Entity, &Pickup, &Transform)>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
    mut whispers: MessageWriter<Whisper>,
) {
    let (mut hero, body, transform) = player.into_inner();
    let reach = body.area(transform.translation.truncate());
    if hero.is_fainted() {
        return;
    }
    for (entity, pickup, place) in &pickups {
        let spot = place.translation.truncate();
        if Rect::from_center_size(spot, PICKUP_SIZE)
            .intersect(reach)
            .is_empty()
        {
            continue;
        }
        match pickup {
            Pickup::FishCake => {
                journey.fish_cake += 1;
                if journey.fish_cake == 1 {
                    whispers.write(whisper(
                        phrase(
                            "Fish cake! Collect them all",
                            "Rybne spiralki! Zbierz je wszystkie!",
                        ),
                        spot,
                    ));
                }
                sounds.write(Sound::FishCake);
            }
            Pickup::Onigiri if hero.onigiri >= MAX_ONIGIRI => continue,
            Pickup::Onigiri => {
                hero.onigiri += 1;
                whispers.write(whisper(
                    phrase("Rice ball! +1 health", "Onigiri! +1 do zdrowia"),
                    spot,
                ));
                sounds.write(Sound::Unlock);
            }
            Pickup::Chopsticks => {
                hero.has_chopsticks = true;
                whispers.write(whisper(
                    phrase("Throwing chopsticks!", "Pałeczki do rzucania!"),
                    spot,
                ));
                sounds.write(Sound::Unlock);
            }
        }
        bursts.write(Burst::Sparks(spot));
        commands.entity(entity).despawn();
    }
}

pub(super) fn stumble(
    player: Single<(&Hero, &Body, &Transform)>,
    hazards: Query<(&Hazard, &Transform)>,
    mut bumps: MessageWriter<Bump>,
) {
    let (hero, body, transform) = *player;
    if !hero.is_vulnerable() {
        return;
    }
    let reach = body.area(transform.translation.truncate());
    for (hazard, place) in &hazards {
        let spot = place.translation.truncate();
        if !Rect::from_center_size(spot, hazard.size)
            .intersect(reach)
            .is_empty()
        {
            bumps.write(Bump { from: spot });
        }
    }
}

fn stick(
    mut commands: Commands,
    player: Single<(&mut Hero, &Body, &Transform)>,
    bushes: Query<(Entity, &Breakable, &Transform), With<StickyBush>>,
    mut bursts: MessageWriter<Burst>,
    mut whispers: MessageWriter<Whisper>,
) {
    let (mut hero, body, transform) = player.into_inner();
    let reach = body.area(transform.translation.truncate());
    for (entity, bush, place) in &bushes {
        let spot = place.translation.truncate();
        if !bush.area(spot).intersect(reach).is_empty() {
            hero.sticky = STICKY_SECONDS;
            whispers.write(whisper(phrase("So... sticky...", "Ale się klei…"), spot));
            bursts.write(Burst::Steam(spot));
            commands.entity(entity).despawn();
        }
    }
}

fn warm_stand(
    mut journey: ResMut<Journey>,
    player: Single<(&mut Hero, &Transform)>,
    mut stands: Query<(&mut NoodleStand, &Transform), Without<Hero>>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
    mut whispers: MessageWriter<Whisper>,
) {
    let (mut hero, transform) = player.into_inner();
    let chest = transform.translation.truncate() + Vec2::Y * 40.0;
    for (mut stand, place) in &mut stands {
        let spot = place.translation.truncate();
        let is_visiting = Rect::from_center_size(spot, STAND_SIZE).contains(chest);
        if is_visiting && !hero.is_fainted() && *stand == NoodleStand::Cold {
            *stand = NoodleStand::Steaming;
            journey.checkpoint = vec2(spot.x, spot.y - STAND_SIZE.y / 2.0);
            hero.onigiri = MAX_ONIGIRI;
            bursts.write(Burst::Steam(spot));
            sounds.write(Sound::Checkpoint);
            whispers.write(whisper(
                phrase(
                    "Hot noodles!\nCheckpoint",
                    "Gorący makaron!\nPunkt kontrolny",
                ),
                spot,
            ));
        }
    }
}

fn arrive(
    time: Res<Time>,
    mut journey: ResMut<Journey>,
    hero: Single<&Transform, With<Hero>>,
    finish: Query<&Transform, With<Finish>>,
    chapter: Res<Chapter>,
    mut tale: ResMut<Tale>,
    mut screen: ResMut<NextState<Screen>>,
) {
    journey.seconds += time.delta_secs();
    if finish
        .iter()
        .any(|gate| hero.translation.x >= gate.translation.x)
    {
        *tale = Tale::ending(*chapter);
        screen.set(Screen::Story);
    }
}

fn bob(time: Res<Time>, mut floating: Query<(&Bobbing, &mut Transform)>) {
    for (bobbing, mut transform) in &mut floating {
        let phase = time.elapsed_secs() * 3.4 + transform.translation.x * 0.012;
        transform.translation.y = bobbing.rest + phase.sin() * BOB_HEIGHT;
        transform.rotation = Quat::from_rotation_z((phase * 0.7).sin() * 0.16);
    }
}
