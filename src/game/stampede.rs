use bevy::prelude::*;

use super::body::{Body, SolidKind, Solids};
use super::combat::Bump;
use super::effects::{Burst, Shake};
use super::gallery::Gallery;
use super::hero::Hero;
use super::hungry::{self, Hungry, Mood};
use super::pickups::Journey;
use super::sound::{Sound, Tune};
use super::stage::Rewind;
use super::{Screen, Step};
use crate::art::Villager;

pub const LENGTH: f32 = 2850.0;
const HEAD_START: f32 = 1050.0;
const RUN_SPEED: f32 = 300.0;
const TOP_SPEED: f32 = 335.0;
const PACE_PER_STEP: f32 = 0.001;
const CATCH_UP_SPEED: f32 = 440.0;
const CATCH_UP_GAP: f32 = 460.0;
const RETREAT_SPEED: f32 = 420.0;
const RETREAT_SECONDS: f32 = 4.0;
const PAUSE_SECONDS: f32 = 0.6;
const STUMBLE_BACK: f32 = 230.0;
const REACH: f32 = 34.0;
const RUNNERS: usize = 11;
const RUNNER_SPACING: f32 = 43.0;
const RUMBLE_SECONDS: f32 = 0.35;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Lurking,
    Running,
    Sniffing { left: f32 },
    Retreating { left: f32 },
    Gone,
}

#[derive(Component, Debug)]
struct Stampede {
    start: f32,
    length: f32,
    front: f32,
    phase: Phase,
    rumble: f32,
}

#[derive(Component, Debug)]
struct Runner {
    behind: f32,
    beat: f32,
}

impl Stampede {
    fn at(start: f32, length: f32) -> Self {
        Self {
            start,
            length,
            front: start - HEAD_START,
            phase: Phase::Lurking,
            rumble: 0.0,
        }
    }

    fn advance(&mut self, hero_x: f32, seconds: f32) {
        let finish = self.start + self.length;
        self.phase = match self.phase {
            Phase::Lurking if hero_x > self.start => Phase::Running,
            Phase::Running if self.front >= finish => Phase::Sniffing {
                left: PAUSE_SECONDS,
            },
            Phase::Sniffing { left } if left <= 0.0 => Phase::Retreating {
                left: RETREAT_SECONDS,
            },
            Phase::Retreating { left } if left <= 0.0 => Phase::Gone,
            Phase::Sniffing { left } => Phase::Sniffing {
                left: left - seconds,
            },
            Phase::Retreating { left } => Phase::Retreating {
                left: left - seconds,
            },
            phase => phase,
        };
        self.front += self.speed(hero_x) * seconds;
        if self.phase == Phase::Running {
            self.front = self.front.min(finish);
        }
    }

    fn pace(&self) -> f32 {
        let travelled = (self.front - self.start).max(0.0);
        (RUN_SPEED + travelled * PACE_PER_STEP).min(TOP_SPEED)
    }

    fn speed(&self, hero_x: f32) -> f32 {
        match self.phase {
            Phase::Running if hero_x - self.front > CATCH_UP_GAP => CATCH_UP_SPEED,
            Phase::Running => self.pace(),
            Phase::Retreating { .. } => -RETREAT_SPEED,
            Phase::Lurking | Phase::Sniffing { .. } | Phase::Gone => 0.0,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (charge, run_along).chain().in_set(Step::Move))
        .add_systems(
            Update,
            (trample.before(super::combat::bump_hero), start_over).in_set(Step::Fight),
        );
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2, length: f32) {
    let stampede = Stampede::at(at.x, length);
    for index in 0..RUNNERS {
        let villager = [Villager::Kid, Villager::Grandpa, Villager::Granny][index % 3];
        let behind = index as f32 * RUNNER_SPACING;
        let runner = hungry::spawn(
            commands,
            gallery,
            villager,
            vec2(stampede.front - behind, at.y),
        );
        commands.entity(runner).remove::<Body>().insert((
            Runner {
                behind,
                beat: index as f32 * 1.9,
            },
            Hungry::new(villager).in_mood(Mood::Chase),
            Transform::from_xyz(
                stampede.front - behind,
                at.y,
                4.0 + (index * 3 % 5) as f32 * 1.1,
            ),
        ));
    }
    commands.spawn((stampede, DespawnOnExit(Screen::Playing)));
}

fn charge(
    time: Res<Time>,
    hero: Single<&Transform, With<Hero>>,
    mut stampede: Single<&mut Stampede>,
    mut shake: ResMut<Shake>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
    mut tunes: MessageWriter<Tune>,
) {
    let before = stampede.phase;
    stampede.advance(hero.translation.x, time.delta_secs());
    match (before, stampede.phase) {
        (Phase::Lurking, Phase::Running) => {
            sounds.write(Sound::Alert);
            tunes.write(Tune::Stampede);
        }
        (Phase::Running, Phase::Sniffing { .. }) => {
            tunes.write(Tune::Level);
        }
        _ => {}
    }
    if stampede.phase != Phase::Running {
        return;
    }
    stampede.rumble -= time.delta_secs();
    if stampede.rumble <= 0.0 {
        stampede.rumble = RUMBLE_SECONDS;
        shake.jolt(0.22);
        bursts.write(Burst::Dust(vec2(
            stampede.front - 40.0,
            hero.translation.y.min(80.0),
        )));
    }
}

fn run_along(
    mut commands: Commands,
    time: Res<Time>,
    solids: Res<Solids>,
    stampede: Single<&Stampede>,
    mut runners: Query<(
        Entity,
        &Runner,
        &mut Hungry,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let seconds = time.delta_secs();
    for (entity, runner, mut hungry, mut transform, mut visibility) in &mut runners {
        *visibility = if stampede.phase == Phase::Lurking {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        hungry.mood = match stampede.phase {
            Phase::Gone => {
                commands.entity(entity).despawn();
                continue;
            }
            Phase::Sniffing { .. } => Mood::Recover { left: 1.0 },
            Phase::Lurking | Phase::Running | Phase::Retreating { .. } => Mood::Chase,
        };
        hungry.facing = match stampede.phase {
            Phase::Retreating { .. } => -1.0,
            _ => 1.0,
        };
        let x = stampede.front - runner.behind;
        let speed = (x - transform.translation.x) / seconds.max(0.001);
        hungry.stride_along(speed.clamp(-RETREAT_SPEED, RETREAT_SPEED), seconds);
        let hop = (time.elapsed_secs() * 13.0 + runner.beat).sin().max(0.0) * 14.0;
        let floor = floor_under(x, &solids).unwrap_or(transform.translation.y);
        transform.translation.x = x;
        transform
            .translation
            .y
            .smooth_nudge(&(floor + hop), 18.0, seconds);
    }
}

fn floor_under(x: f32, solids: &Solids) -> Option<f32> {
    solids
        .0
        .iter()
        .filter(|solid| solid.kind == SolidKind::Block)
        .find(|solid| (solid.area.min.x..solid.area.max.x).contains(&x))
        .map(|solid| solid.area.max.y)
}

fn trample(
    hero: Single<(&Hero, &Transform)>,
    mut stampede: Single<&mut Stampede>,
    mut bumps: MessageWriter<Bump>,
) {
    let (hero, transform) = *hero;
    let is_caught = transform.translation.x < stampede.front + REACH;
    if stampede.phase == Phase::Running && is_caught && hero.is_vulnerable() {
        bumps.write(Bump {
            from: vec2(transform.translation.x - 1.0, transform.translation.y),
        });
        stampede.front = transform.translation.x - STUMBLE_BACK;
    }
}

fn start_over(
    mut rewinds: MessageReader<Rewind>,
    journey: Res<Journey>,
    mut stampede: Single<&mut Stampede>,
    mut tunes: MessageWriter<Tune>,
) {
    if rewinds.read().count() == 0 || stampede.phase != Phase::Running {
        return;
    }
    if stampede.length.is_infinite() {
        stampede.front = journey.checkpoint.x - HEAD_START;
        return;
    }
    **stampede = Stampede::at(stampede.start, stampede.length);
    tunes.write(Tune::Level);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    #[test]
    fn stampede_waits_for_hero() {
        let mut stampede = Stampede::at(1000.0, LENGTH);
        stampede.advance(900.0, FRAME);
        assert_eq!(stampede.phase, Phase::Lurking);
        stampede.advance(1001.0, FRAME);
        assert_eq!(stampede.phase, Phase::Running);
    }

    #[test]
    fn stampede_gives_up_at_the_free_samples() {
        let mut stampede = Stampede::at(0.0, LENGTH);
        for _ in 0..1800 {
            stampede.advance(LENGTH + 300.0, FRAME);
            assert!(stampede.front <= LENGTH);
        }
        assert_eq!(stampede.phase, Phase::Gone);
    }

    #[test]
    fn endless_chase_never_outruns_the_hero() {
        let mut stampede = Stampede::at(0.0, f32::INFINITY);
        for frame in 0..20_000 {
            stampede.advance(500.0 + frame as f32 * 345.0 * FRAME, FRAME);
        }
        assert_eq!(stampede.phase, Phase::Running);
        assert!(stampede.pace() <= TOP_SPEED);
    }
}
