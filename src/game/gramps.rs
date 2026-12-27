use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::body::{Body, Solid, SolidKind, Solids};
use super::camera::Gaze;
use super::effects::{Burst, HitStop, Shake};
use super::gallery::Gallery;
use super::hungry::{self, Hungry, Mood};
use super::mochi::Mochi;
use super::pickups::Hazard;
use super::sound::{Sound, Tune};
use super::stage::Rewind;
use super::text::label;
use super::{Screen, Step};
use crate::art::Villager;

const GRAVITY: f32 = 2400.0;
const WAKE_DISTANCE: f32 = 620.0;
const ARENA_LEFT: f32 = 760.0;
const ARENA_RIGHT: f32 = 260.0;
const WALL_THICKNESS: f32 = 60.0;
const WALL_HEIGHT: f32 = 2000.0;

const PATIENCE_SECONDS: f32 = 1.0;
const WINDUP_SECONDS: f32 = 0.75;
const CHARGE_SECONDS: f32 = 0.9;
const CROUCH_SECONDS: f32 = 0.6;
const DIZZY_SECONDS: f32 = 1.7;
const RECOVER_SECONDS: f32 = 0.9;
const ENRAGED_TEMPO: f32 = 0.7;
const LEAP_SPEED: f32 = 1050.0;
const LEAP_REACH: f32 = 620.0;

const WAVE_SPEED: f32 = 400.0;
const WAVE_SECONDS: f32 = 1.3;
const WAVE_SIZE: Vec2 = vec2(34.0, 34.0);
const GRANDKID_CALLS: [f32; 2] = [0.66, 0.33];

const BAR_SIZE: Vec2 = vec2(520.0, 18.0);
const BAR_RISE: f32 = 292.0;

#[derive(Component, Debug)]
pub struct Gramps {
    home: Vec2,
    patience: f32,
    turn: usize,
    calls: usize,
    is_beaten: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cue {
    WakeUp,
    Charge,
    Jump,
    Land,
}

#[derive(Component, Debug)]
struct Shockwave {
    direction: f32,
    left: f32,
}

#[derive(Component, Debug)]
struct Grandkid;

#[derive(Component, Debug)]
struct Bar;

#[derive(Component, Debug)]
struct BarFill;

#[derive(Component, Debug)]
struct Speech {
    left: f32,
}

impl Gramps {
    fn at(home: Vec2) -> Self {
        Self {
            home,
            patience: PATIENCE_SECONDS,
            turn: 0,
            calls: 0,
            is_beaten: false,
        }
    }

    fn walls(&self) -> [Solid; 2] {
        [
            self.home.x - ARENA_LEFT - WALL_THICKNESS,
            self.home.x + ARENA_RIGHT,
        ]
        .map(|left| Solid {
            area: Rect::new(
                left,
                self.home.y,
                left + WALL_THICKNESS,
                self.home.y + WALL_HEIGHT,
            ),
            kind: SolidKind::Block,
        })
    }

    fn decide(
        &mut self,
        hungry: &mut Hungry,
        body: &Body,
        to_mochi: Vec2,
        seconds: f32,
    ) -> Option<Cue> {
        let tempo = if hungry.hunger() <= 0.5 {
            ENRAGED_TEMPO
        } else {
            1.0
        };
        let (mood, cue) = match hungry.mood {
            Mood::Asleep if to_mochi.x.abs() < WAKE_DISTANCE => (Mood::Chase, Some(Cue::WakeUp)),
            Mood::Chase => (self.lose_patience(tempo, seconds), None),
            Mood::Windup { left } if left <= 0.0 => (
                Mood::Lunge {
                    left: CHARGE_SECONDS,
                },
                Some(Cue::Charge),
            ),
            Mood::Lunge { left } if left <= 0.0 || body.is_against_wall => (
                Mood::Dizzy {
                    left: DIZZY_SECONDS * tempo,
                },
                None,
            ),
            Mood::Crouch { left } if left <= 0.0 => (Mood::Leap, Some(Cue::Jump)),
            Mood::Leap if body.is_grounded => (
                Mood::Recover {
                    left: RECOVER_SECONDS * tempo,
                },
                Some(Cue::Land),
            ),
            Mood::Dizzy { left } | Mood::Recover { left } if left <= 0.0 => {
                self.patience = PATIENCE_SECONDS * tempo;
                (Mood::Chase, None)
            }
            mood => (mood.after(seconds), None),
        };
        hungry.mood = mood;
        cue
    }

    fn lose_patience(&mut self, tempo: f32, seconds: f32) -> Mood {
        self.patience -= seconds;
        if self.patience > 0.0 {
            return Mood::Chase;
        }
        self.turn += 1;
        if self.turn % 3 == 1 {
            Mood::Windup {
                left: WINDUP_SECONDS * tempo,
            }
        } else {
            Mood::Crouch {
                left: CROUCH_SECONDS * tempo,
            }
        }
    }

    fn wants_grandkids(&self, hunger: f32) -> bool {
        GRANDKID_CALLS
            .get(self.calls)
            .is_some_and(|threshold| hunger <= *threshold)
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, scheme.in_set(Step::Think))
        .add_systems(Update, (stomp, roll_waves).in_set(Step::Move))
        .add_systems(
            Update,
            (call_grandkids, celebrate, start_over)
                .chain()
                .after(super::combat::serve_villagers)
                .in_set(Step::Fight),
        )
        .add_systems(Update, (pin_bar, finish_speech).in_set(Step::Show));
}

pub fn spawn(commands: &mut Commands, gallery: &Gallery, at: Vec2) {
    let entity = hungry::spawn(commands, gallery, Villager::BigGramps, at);
    commands
        .entity(entity)
        .insert((Gramps::at(at), sleeping_gramps()));
}

fn sleeping_gramps() -> Hungry {
    Hungry::new(Villager::BigGramps).in_mood(Mood::Asleep)
}

fn scheme(
    mut commands: Commands,
    time: Res<Time>,
    gallery: Res<Gallery>,
    mochi: Single<(&Transform, &Mochi)>,
    boss: Single<(&mut Gramps, &mut Hungry, &mut Body, &Transform), Without<Mochi>>,
    mut solids: ResMut<Solids>,
    mut shake: ResMut<Shake>,
    mut sounds: MessageWriter<Sound>,
    mut tunes: MessageWriter<Tune>,
) {
    let (target, mochi) = *mochi;
    if mochi.is_fainted() {
        return;
    }
    let (mut gramps, mut hungry, mut body, transform) = boss.into_inner();
    let feet = transform.translation.truncate();
    let to_mochi = target.translation.truncate() - feet;
    let cue = gramps.decide(&mut hungry, &body, to_mochi, time.delta_secs());
    if matches!(
        hungry.mood,
        Mood::Chase | Mood::Windup { .. } | Mood::Crouch { .. }
    ) {
        hungry.facing = to_mochi.x.signum();
    }
    match cue {
        Some(Cue::WakeUp) => {
            solids.0.extend(gramps.walls());
            spawn_bar(&mut commands);
            shout(&mut commands, feet);
            sounds.write(Sound::Alert);
            tunes.write(Tune::Boss);
        }
        Some(Cue::Charge) => {
            sounds.write(Sound::Dash);
        }
        Some(Cue::Jump) => {
            let airtime = 2.0 * LEAP_SPEED / GRAVITY;
            let across = to_mochi.x.clamp(-LEAP_REACH, LEAP_REACH) / airtime;
            body.velocity = vec2(across, LEAP_SPEED);
            sounds.write(Sound::Jump);
        }
        Some(Cue::Land) => {
            shake.jolt(0.8);
            sounds.write(Sound::Slam);
            spawn_waves(&mut commands, &gallery, feet);
        }
        None => {}
    }
}

fn stomp(
    time: Res<Time>,
    solids: Res<Solids>,
    boss: Single<(&mut Hungry, &mut Body, &mut Transform), With<Gramps>>,
) {
    let (mut hungry, mut body, mut transform) = boss.into_inner();
    let seconds = time.delta_secs().min(1.0 / 30.0);
    if let Some(speed) = hungry.speed() {
        body.velocity.x = hungry.facing * speed;
    }
    body.velocity.y -= GRAVITY * seconds;
    hungry.stride_along(body.velocity.x, seconds);
    let feet = body.advance(transform.translation.truncate(), &solids.0, seconds);
    transform.translation = feet.extend(transform.translation.z);
}

fn spawn_waves(commands: &mut Commands, gallery: &Gallery, feet: Vec2) {
    for direction in [-1.0, 1.0] {
        commands.spawn((
            Shockwave {
                direction,
                left: WAVE_SECONDS,
            },
            Hazard { size: WAVE_SIZE },
            gallery.items.shockwave.sprite(),
            Transform::from_translation((feet + vec2(direction * 60.0, 30.0)).extend(6.0))
                .with_scale(vec3(direction, 1.0, 1.0)),
            DespawnOnExit(Screen::Playing),
        ));
    }
}

fn roll_waves(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: Query<(Entity, &mut Shockwave, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut wave, mut transform, mut sprite) in &mut waves {
        wave.left -= time.delta_secs();
        if wave.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.x += wave.direction * WAVE_SPEED * time.delta_secs();
        transform.scale.y = 1.0 + (wave.left * 24.0).sin() * 0.12;
        sprite.color.set_alpha((wave.left * 5.0).min(1.0));
    }
}

fn call_grandkids(
    mut commands: Commands,
    gallery: Res<Gallery>,
    boss: Single<(&mut Gramps, &Hungry)>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut gramps, hungry) = boss.into_inner();
    if hungry.is_fed() || !gramps.wants_grandkids(hungry.hunger()) {
        return;
    }
    gramps.calls += 1;
    sounds.write(Sound::Groan);
    for offset in [90.0 - ARENA_LEFT, ARENA_RIGHT - 90.0] {
        let at = gramps.home + vec2(offset, 4.0);
        let kid = hungry::spawn(&mut commands, &gallery, Villager::Kid, at);
        commands.entity(kid).insert(Grandkid);
        bursts.write(Burst::Steam(at + Vec2::Y * 40.0));
    }
}

fn celebrate(
    mut commands: Commands,
    boss: Single<(&mut Gramps, &Hungry, &Transform)>,
    mut grandkids: Query<&mut Hungry, (With<Grandkid>, Without<Gramps>)>,
    leftovers: Query<Entity, Or<(With<Bar>, With<Shockwave>)>>,
    mut solids: ResMut<Solids>,
    mut stop: ResMut<HitStop>,
    mut shake: ResMut<Shake>,
    mut bursts: MessageWriter<Burst>,
    mut tunes: MessageWriter<Tune>,
) {
    let (mut gramps, hungry, transform) = boss.into_inner();
    if !hungry.is_fed() || gramps.is_beaten {
        return;
    }
    gramps.is_beaten = true;
    remove_walls(&mut solids, &gramps);
    for entity in &leftovers {
        commands.entity(entity).despawn();
    }
    for mut kid in &mut grandkids {
        kid.feed(u8::MAX);
    }
    let feet = transform.translation.truncate();
    for (x, y) in [(-70.0, 60.0), (70.0, 90.0), (0.0, 190.0)] {
        bursts.write(Burst::Steam(feet + vec2(x, y)));
        bursts.write(Burst::Leaves(feet + vec2(x, y)));
    }
    stop.freeze(0.35);
    shake.jolt(1.0);
    tunes.write(Tune::Forest);
}

fn remove_walls(solids: &mut Solids, gramps: &Gramps) {
    let walls = gramps.walls();
    solids.0.retain(|solid| !walls.contains(solid));
}

fn start_over(
    mut commands: Commands,
    mut rewinds: MessageReader<Rewind>,
    boss: Single<(&mut Gramps, &mut Hungry, &mut Body, &mut Transform)>,
    leftovers: Query<Entity, Or<(With<Bar>, With<Shockwave>, With<Grandkid>, With<Speech>)>>,
    mut solids: ResMut<Solids>,
    mut tunes: MessageWriter<Tune>,
) {
    let (mut gramps, mut hungry, mut body, mut transform) = boss.into_inner();
    if rewinds.read().count() == 0 || hungry.mood == Mood::Asleep || gramps.is_beaten {
        return;
    }
    remove_walls(&mut solids, &gramps);
    for entity in &leftovers {
        commands.entity(entity).despawn();
    }
    *gramps = Gramps::at(gramps.home);
    *hungry = sleeping_gramps();
    body.velocity = Vec2::ZERO;
    transform.translation = gramps.home.extend(transform.translation.z);
    tunes.write(Tune::Forest);
}

fn shout(commands: &mut Commands, feet: Vec2) {
    commands.spawn((
        Speech { left: 2.2 },
        label(
            "NO CUTTING IN LINE!",
            40.0,
            (feet + vec2(-60.0, 300.0)).extend(50.0),
        ),
        DespawnOnExit(Screen::Playing),
    ));
}

fn finish_speech(
    mut commands: Commands,
    time: Res<Time>,
    mut speeches: Query<(Entity, &mut Speech)>,
) {
    for (entity, mut speech) in &mut speeches {
        speech.left -= time.delta_secs();
        if speech.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_bar(commands: &mut Commands) {
    let ink = Color::srgb(0.165, 0.106, 0.239);
    commands
        .spawn((
            Bar,
            Sprite::from_color(ink, BAR_SIZE + Vec2::splat(8.0)),
            Transform::from_xyz(0.0, 0.0, 90.0),
            DespawnOnExit(Screen::Playing),
        ))
        .with_children(|bar| {
            bar.spawn((
                BarFill,
                Sprite::from_color(Color::srgb(1.0, 0.45, 0.24), BAR_SIZE),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-BAR_SIZE.x / 2.0, 0.0, 0.1),
            ));
            bar.spawn(label(
                "Big Gramps, first in the queue since 1626",
                22.0,
                vec3(0.0, 28.0, 0.2),
            ));
        });
}

fn pin_bar(
    gaze: Res<Gaze>,
    boss: Single<&Hungry, With<Gramps>>,
    mut bar: Single<&mut Transform, With<Bar>>,
    mut fill: Single<&mut Sprite, With<BarFill>>,
) {
    bar.translation = (gaze.0 + Vec2::Y * BAR_RISE).extend(bar.translation.z);
    fill.custom_size = Some(vec2(BAR_SIZE.x * boss.hunger(), BAR_SIZE.y));
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn grounded_body() -> Body {
        Body {
            is_grounded: true,
            ..Body::new(90.0, 230.0)
        }
    }

    #[test]
    fn gramps_sleeps_until_mochi_comes_close() {
        let mut gramps = Gramps::at(Vec2::ZERO);
        let mut hungry = sleeping_gramps();
        let far = vec2(-WAKE_DISTANCE - 1.0, 0.0);
        let body = grounded_body();
        assert_eq!(gramps.decide(&mut hungry, &body, far, FRAME), None);
        let near = vec2(-WAKE_DISTANCE + 1.0, 0.0);
        let cue = gramps.decide(&mut hungry, &body, near, FRAME);
        assert_eq!(cue, Some(Cue::WakeUp));
    }

    #[test]
    fn every_attack_is_telegraphed_and_leaves_an_opening() {
        let mut gramps = Gramps::at(Vec2::ZERO);
        let mut hungry = sleeping_gramps();
        let mut previous = hungry.mood;
        for _ in 0..1200 {
            gramps.decide(&mut hungry, &grounded_body(), vec2(-200.0, 0.0), FRAME);
            match hungry.mood {
                Mood::Lunge { .. } => {
                    assert!(matches!(previous, Mood::Windup { .. } | Mood::Lunge { .. }));
                }
                Mood::Leap => assert!(matches!(previous, Mood::Crouch { .. })),
                Mood::Chase if previous != Mood::Chase => assert!(matches!(
                    previous,
                    Mood::Asleep | Mood::Dizzy { .. } | Mood::Recover { .. }
                )),
                _ => {}
            }
            previous = hungry.mood;
        }
        assert!(gramps.turn >= 3);
    }

    #[test]
    fn slashes_never_interrupt_gramps() {
        let mut hungry = sleeping_gramps();
        hungry.mood = Mood::Leap;
        hungry.feed(1);
        assert_eq!(hungry.mood, Mood::Leap);
    }
}
