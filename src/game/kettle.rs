use bevy::prelude::*;

use super::Step;
use super::foe::Foe;
use super::gallery::Gallery;
use super::rig::{Pose, Rig};
use super::thrower::{Mien, Thrower};

const FLASH_COLOR: Color = Color::srgb(4.0, 4.0, 4.0);

#[derive(Component, Debug)]
struct KettleRig;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Belly,
    Lid,
    BackFoot,
    FrontFoot,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, animate.in_set(Step::Show));
}

pub fn spawn_rig(parent: &mut ChildSpawnerCommands, gallery: &Gallery) {
    let art = &gallery.keep;
    parent
        .spawn((KettleRig, Rig::default()))
        .with_children(|rig| {
            for (part, picture, depth) in [
                (Part::BackFoot, &art.kettle_foot, -0.2),
                (Part::FrontFoot, &art.kettle_foot, -0.1),
                (Part::Belly, &art.kettle, 0.0),
                (Part::Lid, &art.kettle_lid, 0.1),
            ] {
                rig.spawn((
                    part,
                    picture.sprite(),
                    Transform::from_xyz(0.0, 40.0, depth),
                ));
            }
        });
}

fn animate(
    time: Res<Time>,
    kettles: Query<(&Thrower, &Foe)>,
    mut rigs: Query<(&ChildOf, &mut Rig, &Children), With<KettleRig>>,
    mut parts: Query<(&Part, &mut Transform, &mut Sprite)>,
) {
    let now = time.elapsed_secs();
    for (owner, mut rig, children) in &mut rigs {
        let Ok((kettle, foe)) = kettles.get(owner.parent()) else {
            continue;
        };
        rig.facing = kettle.facing;
        for child in children {
            let Ok((part, mut transform, mut sprite)) = parts.get_mut(*child) else {
                continue;
            };
            pose(*part, kettle.mien(), now).settle(&mut transform, time.delta_secs());
            sprite.color = if foe.is_flashing() {
                FLASH_COLOR
            } else {
                Color::WHITE
            };
        }
    }
}

fn pose(part: Part, mien: Mien, now: f32) -> Pose {
    let bob = (now * 4.0).sin() * 1.6;
    let rattle = (now * 55.0).sin();
    match (part, mien) {
        (Part::BackFoot, _) => Pose::at(-15.0, 7.0),
        (Part::FrontFoot, _) => Pose::at(15.0, 7.0),
        (Part::Belly, Mien::Aiming) => Pose::at(-4.0 + rattle * 1.5, 46.0).scaled(vec2(1.1, 0.92)),
        (Part::Lid, Mien::Aiming) => Pose::at(-4.0, 90.0 + rattle * 5.0).turned(rattle * 9.0),
        (Part::Belly, Mien::Thrown) => Pose::at(6.0, 52.0).turned(-10.0),
        (Part::Lid, Mien::Thrown) => Pose::at(8.0, 98.0).turned(-16.0),
        (Part::Belly, Mien::Dazed) => Pose::at(-4.0, 48.0).turned(14.0),
        (Part::Lid, Mien::Dazed) => Pose::at(-22.0, 102.0).turned(40.0),
        (Part::Belly, Mien::Calm) => Pose::at(0.0, 48.0 + bob),
        (Part::Lid, Mien::Calm) => Pose::at(0.0, 87.0 + bob * 1.4),
    }
}
