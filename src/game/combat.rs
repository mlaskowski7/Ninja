use bevy::prelude::*;

use super::Step;
use super::body::Body;
use super::effects::{Burst, HitStop, Shake};
use super::foe::Foe;
use super::gallery::Gallery;
use super::hero::{Action, Hero, SLASH_SECONDS};
use super::pickups::{Breakable, Journey};
use super::sound::Sound;

const SLASH_REACH: Vec2 = vec2(112.0, 104.0);
const SLASH_ACTIVE_FROM: f32 = 0.03;
const SLASH_ACTIVE_UNTIL: f32 = 0.17;
const CRESCENT_SECONDS: f32 = 0.16;
const FINISHER: u8 = 2;

#[derive(Message, Debug, Clone, Copy)]
pub struct Serve {
    pub foe: Entity,
    pub portion: u8,
    pub push: Vec2,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct Bump {
    pub from: Vec2,
}

#[derive(Component, Debug)]
struct Crescent {
    left: f32,
}

#[derive(Resource, Debug, Default)]
struct Swing {
    already_struck: Vec<Entity>,
    previous_elapsed: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Swing>()
        .add_message::<Serve>()
        .add_message::<Bump>()
        .add_systems(
            Update,
            (draw_crescent, slash, serve_foes, bite, bump_hero)
                .chain()
                .in_set(Step::Fight),
        )
        .add_systems(Update, fade_crescents.in_set(Step::Show));
}

fn draw_crescent(
    mut commands: Commands,
    gallery: Res<Gallery>,
    player: Single<(Entity, &Hero)>,
    mut swing: ResMut<Swing>,
) {
    let (entity, hero) = *player;
    let Action::Slashing {
        elapsed,
        swing: index,
    } = hero.action
    else {
        swing.previous_elapsed = f32::MAX;
        return;
    };
    let has_just_started = elapsed < swing.previous_elapsed;
    swing.previous_elapsed = elapsed;
    if !has_just_started {
        return;
    }
    swing.already_struck.clear();
    let tilt = [-14.0, 16.0, -4.0][usize::from(index % 3)];
    let size = if index == FINISHER { 1.25 } else { 1.0 };
    let direction = if index == 1 { -1.0 } else { 1.0 };
    commands.entity(entity).with_child((
        Crescent {
            left: CRESCENT_SECONDS,
        },
        gallery.items.slash.sprite(),
        Transform::from_xyz(hero.facing * 34.0, 40.0, 2.0)
            .with_rotation(Quat::from_rotation_z(f32::to_radians(tilt * hero.facing)))
            .with_scale(vec3(hero.facing * size, direction * size, 1.0)),
    ));
}

fn slash(
    player: Single<(&Hero, &Transform)>,
    crowd: Query<(Entity, &Foe, &Body, &Transform)>,
    breakables: Query<(Entity, &Breakable, &Transform)>,
    mut swing: ResMut<Swing>,
    mut servings: MessageWriter<Serve>,
    mut commands: Commands,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    let (hero, transform) = *player;
    let Action::Slashing {
        elapsed,
        swing: index,
    } = hero.action
    else {
        return;
    };
    if !(SLASH_ACTIVE_FROM..SLASH_ACTIVE_UNTIL.min(SLASH_SECONDS)).contains(&elapsed) {
        return;
    }
    let reach = slash_area(transform.translation.truncate(), hero.facing);
    for (entity, foe, body, place) in &crowd {
        let is_touched = !reach
            .intersect(body.area(place.translation.truncate()))
            .is_empty();
        if is_touched && !foe.is_fed() && !swing.already_struck.contains(&entity) {
            swing.already_struck.push(entity);
            let strength = if index == FINISHER { 1.7 } else { 1.0 };
            servings.write(Serve {
                foe: entity,
                portion: 1,
                push: vec2(hero.facing * 260.0, 150.0) * strength,
            });
        }
    }
    for (entity, breakable, place) in &breakables {
        let spot = place.translation.truncate();
        if !reach.intersect(breakable.area(spot)).is_empty() {
            commands.entity(entity).despawn();
            bursts.write(Burst::Leaves(spot));
            sounds.write(Sound::Hit);
        }
    }
}

pub fn slash_area(feet: Vec2, facing: f32) -> Rect {
    Rect::from_center_size(
        feet + vec2(facing * SLASH_REACH.x * 0.45, 44.0),
        SLASH_REACH,
    )
}

pub fn bite(
    player: Single<(&Hero, &Body, &Transform)>,
    crowd: Query<(&Foe, &Body, &Transform), Without<Hero>>,
    mut bumps: MessageWriter<Bump>,
) {
    let (hero, body, transform) = *player;
    if !hero.is_vulnerable() {
        return;
    }
    let target = body.area(transform.translation.truncate());
    let biter = crowd.iter().find(|(foe, teeth, place)| {
        !foe.is_fed()
            && foe.is_harmful
            && !target
                .intersect(teeth.area(place.translation.truncate()))
                .is_empty()
    });
    if let Some((_, _, place)) = biter {
        bumps.write(Bump {
            from: place.translation.truncate(),
        });
    }
}

pub fn serve_foes(
    mut servings: MessageReader<Serve>,
    mut crowd: Query<(&mut Foe, &mut Body, &Transform)>,
    mut journey: ResMut<Journey>,
    mut stop: ResMut<HitStop>,
    mut shake: ResMut<Shake>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
) {
    for serving in servings.read() {
        let Ok((mut foe, mut body, transform)) = crowd.get_mut(serving.foe) else {
            continue;
        };
        if foe.is_fed() {
            continue;
        }
        if foe.blocks(serving.portion) {
            bursts.write(Burst::Dust(
                transform.translation.truncate() + Vec2::Y * 50.0,
            ));
            sounds.write(Sound::Return);
            continue;
        }
        foe.feed(serving.portion);
        if !foe.is_steadfast() {
            body.velocity = serving.push;
        }
        bursts.write(Burst::Sparks(
            transform.translation.truncate() + Vec2::Y * 50.0,
        ));
        journey.fed += u32::from(foe.is_fed());
        sounds.write(if foe.is_fed() { Sound::Fed } else { Sound::Hit });
        stop.freeze(if foe.is_fed() { 0.1 } else { 0.055 });
        shake.jolt(if foe.is_fed() { 0.5 } else { 0.32 });
    }
}

pub(super) fn bump_hero(
    mut bumps: MessageReader<Bump>,
    player: Single<(&mut Hero, &mut Body, &Transform)>,
    mut stop: ResMut<HitStop>,
    mut shake: ResMut<Shake>,
    mut sounds: MessageWriter<Sound>,
) {
    let (mut hero, mut body, transform) = player.into_inner();
    for bump in bumps.read() {
        if !hero.is_vulnerable() {
            continue;
        }
        let away = (transform.translation.x - bump.from.x).signum();
        hero.take_hit();
        body.velocity = vec2(away * 330.0, 370.0);
        body.is_grounded = false;
        stop.freeze(0.12);
        shake.jolt(0.75);
        sounds.write(if hero.is_fainted() {
            Sound::Fail
        } else {
            Sound::Hurt
        });
    }
}

fn fade_crescents(
    mut commands: Commands,
    time: Res<Time>,
    mut crescents: Query<(Entity, &mut Crescent, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut crescent, mut sprite, mut transform) in &mut crescents {
        crescent.left -= time.delta_secs();
        if crescent.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        sprite.color.set_alpha(crescent.left / CRESCENT_SECONDS);
        transform.scale *= 1.0 + 1.4 * time.delta_secs();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::foe::Grit;

    #[test]
    fn two_hits_in_one_frame_feed_only_one_guest() {
        let mut app = App::new();
        app.add_message::<Serve>()
            .add_message::<Burst>()
            .add_message::<Sound>()
            .init_resource::<Journey>()
            .init_resource::<HitStop>()
            .init_resource::<Shake>()
            .add_systems(Update, serve_foes);
        let foe = app
            .world_mut()
            .spawn((
                Foe::new(1, Grit::Flinches),
                Body::new(30.0, 80.0),
                Transform::default(),
            ))
            .id();
        for portion in [1, 2] {
            app.world_mut().write_message(Serve {
                foe,
                portion,
                push: Vec2::ZERO,
            });
        }
        app.update();
        assert_eq!(app.world().resource::<Journey>().fed, 1);
    }
}
