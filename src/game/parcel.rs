use bevy::prelude::*;

use super::body::{Body, Solids};
use super::combat::{Serve, slash_area};
use super::effects::{Burst, HitStop};
use super::foe::Foe;
use super::gallery::Picture;
use super::hero::{Action, Hero};
use super::i18n::phrase;
use super::pickups::Hazard;
use super::projectiles::hits_wall;
use super::sound::Sound;
use super::whispers::Whisper;
use super::{Screen, Step};

pub const LOB_WEIGHT: f32 = 900.0;
const RETURN_SPEED: f32 = 900.0;
const RETURN_REACH: f32 = 900.0;
const FLIGHT_SECONDS: f32 = 2.6;
const SIZE: Vec2 = vec2(36.0, 34.0);
const RETURNED_PORTION: u8 = 2;
const SLASH_WINDOW: f32 = 0.2;

#[derive(Component, Debug)]
pub struct Parcel {
    velocity: Vec2,
    weight: f32,
    left: f32,
    is_returned: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, fly.in_set(Step::Move)).add_systems(
        Update,
        (return_to_sender, deliver)
            .chain()
            .before(super::combat::serve_foes)
            .in_set(Step::Fight),
    );
}

pub fn lob(from: Vec2, target: Vec2, airtime: f32) -> Vec2 {
    let across = (target - from) / airtime;
    across + Vec2::Y * LOB_WEIGHT * airtime / 2.0
}

pub fn throw(
    commands: &mut Commands,
    picture: &Picture,
    from: Vec2,
    velocity: Vec2,
    weight: f32,
) -> Entity {
    commands
        .spawn((
            Parcel {
                velocity,
                weight,
                left: FLIGHT_SECONDS,
                is_returned: false,
            },
            Hazard { size: SIZE },
            picture.sprite(),
            Transform::from_translation(from.extend(12.0)),
            DespawnOnExit(Screen::Playing),
        ))
        .id()
}

fn fly(
    mut commands: Commands,
    time: Res<Time>,
    solids: Res<Solids>,
    mut parcels: Query<(Entity, &mut Parcel, &mut Transform)>,
    mut bursts: MessageWriter<Burst>,
) {
    for (entity, mut parcel, mut transform) in &mut parcels {
        parcel.left -= time.delta_secs();
        parcel.velocity.y -= parcel.weight * time.delta_secs();
        transform.translation += (parcel.velocity * time.delta_secs()).extend(0.0);
        transform.rotate_z(-parcel.velocity.x.signum() * 7.0 * time.delta_secs());
        let spot = transform.translation.truncate();
        if parcel.left <= 0.0 || hits_wall(Rect::from_center_size(spot, SIZE * 0.6), &solids) {
            bursts.write(Burst::Dust(spot));
            commands.entity(entity).despawn();
        }
    }
}

fn return_to_sender(
    mut commands: Commands,
    player: Single<(&Hero, &Transform)>,
    mut parcels: Query<(Entity, &mut Parcel, &Transform)>,
    crowd: Query<(&Foe, &Body, &Transform)>,
    mut stop: ResMut<HitStop>,
    mut bursts: MessageWriter<Burst>,
    mut sounds: MessageWriter<Sound>,
    mut whispers: MessageWriter<Whisper>,
) {
    let (hero, transform) = *player;
    if !matches!(hero.action, Action::Slashing { elapsed, .. } if elapsed < SLASH_WINDOW) {
        return;
    }
    let reach = slash_area(transform.translation.truncate(), hero.facing);
    for (entity, mut parcel, place) in &mut parcels {
        let spot = place.translation.truncate();
        let is_struck = !reach
            .intersect(Rect::from_center_size(spot, SIZE))
            .is_empty();
        if parcel.is_returned || !is_struck {
            continue;
        }
        parcel.is_returned = true;
        let way_back = nearest_foe(spot, &crowd).map_or(-parcel.velocity, |foe| foe - spot);
        parcel.velocity = way_back.normalize_or(Vec2::X * hero.facing) * RETURN_SPEED;
        parcel.weight = 0.0;
        parcel.left = FLIGHT_SECONDS;
        commands.entity(entity).remove::<Hazard>();
        stop.freeze(0.06);
        bursts.write(Burst::Sparks(spot));
        sounds.write(Sound::Return);
        whispers.write(Whisper {
            words: phrase("Return to sender!", "Zwrot do nadawcy!"),
            at: spot + Vec2::Y * 50.0,
            seconds: 0.9,
        });
    }
}

fn nearest_foe(spot: Vec2, crowd: &Query<(&Foe, &Body, &Transform)>) -> Option<Vec2> {
    crowd
        .iter()
        .filter(|(foe, ..)| !foe.is_fed())
        .map(|(_, body, place)| body.area(place.translation.truncate()).center())
        .filter(|middle| middle.distance(spot) < RETURN_REACH)
        .min_by(|one, other| one.distance(spot).total_cmp(&other.distance(spot)))
}

fn deliver(
    mut commands: Commands,
    parcels: Query<(Entity, &Parcel, &Transform)>,
    crowd: Query<(Entity, &Foe, &Body, &Transform)>,
    mut servings: MessageWriter<Serve>,
) {
    for (entity, parcel, place) in parcels.iter().filter(|(_, parcel, _)| parcel.is_returned) {
        let area = Rect::from_center_size(place.translation.truncate(), SIZE);
        let receiver = crowd.iter().find(|(_, foe, body, stand)| {
            !foe.is_fed()
                && !area
                    .intersect(body.area(stand.translation.truncate()))
                    .is_empty()
        });
        if let Some((foe, ..)) = receiver {
            servings.write(Serve {
                foe,
                portion: RETURNED_PORTION,
                push: vec2(parcel.velocity.x.signum() * 240.0, 160.0),
            });
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lobbed_parcel_lands_on_its_target() {
        let (from, target) = (vec2(0.0, 300.0), vec2(-400.0, 40.0));
        let mut velocity = lob(from, target, 1.0);
        let mut spot = from;
        for _ in 0..1000 {
            velocity.y -= LOB_WEIGHT * 0.001;
            spot += velocity * 0.001;
        }
        assert!(spot.distance(target) < 2.0);
    }

    #[test]
    fn point_blank_parry_prevents_contact_damage_in_the_same_frame() {
        let mut app = App::new();
        app.init_resource::<HitStop>()
            .add_message::<Burst>()
            .add_message::<Sound>()
            .add_message::<Whisper>()
            .add_message::<super::super::combat::Bump>()
            .add_systems(
                Update,
                (return_to_sender, super::super::pickups::stumble).chain(),
            );
        let mut hero = Hero::default();
        hero.action = Action::Slashing {
            elapsed: 0.05,
            swing: 0,
        };
        app.world_mut()
            .spawn((hero, Hero::body(), Transform::default()));
        let parcel = app
            .world_mut()
            .spawn((
                Parcel {
                    velocity: Vec2::NEG_X,
                    left: 1.0,
                    weight: 0.0,
                    is_returned: false,
                },
                Hazard { size: SIZE },
                Transform::from_xyz(10.0, 40.0, 0.0),
            ))
            .id();
        app.update();
        assert!(app.world().get::<Hazard>(parcel).is_none());
        assert!(
            app.world()
                .resource::<Messages<super::super::combat::Bump>>()
                .is_empty()
        );
    }
}
