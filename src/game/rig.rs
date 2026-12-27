use bevy::prelude::*;

use super::Step;

const SQUASH_RECOVERY: f32 = 11.0;
const POSE_SHARPNESS: f32 = 26.0;

#[derive(Component, Debug)]
#[require(Transform, Visibility)]
pub struct Rig {
    pub facing: f32,
    pub squash: Vec2,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            facing: 1.0,
            squash: Vec2::ONE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub offset: Vec2,
    pub degrees: f32,
    pub scale: Vec2,
}

impl Pose {
    pub fn at(x: f32, y: f32) -> Self {
        Self {
            offset: vec2(x, y),
            degrees: 0.0,
            scale: Vec2::ONE,
        }
    }

    pub fn turned(self, degrees: f32) -> Self {
        Self { degrees, ..self }
    }

    pub fn scaled(self, scale: Vec2) -> Self {
        Self { scale, ..self }
    }

    pub fn settle(self, transform: &mut Transform, seconds: f32) {
        let blend = 1.0 - (-POSE_SHARPNESS * seconds).exp();
        let target = Transform {
            translation: self.offset.extend(transform.translation.z),
            rotation: Quat::from_rotation_z(self.degrees.to_radians()),
            scale: self.scale.extend(1.0),
        };
        transform.translation = transform.translation.lerp(target.translation, blend);
        transform.rotation = transform.rotation.slerp(target.rotation, blend);
        transform.scale = transform.scale.lerp(target.scale, blend);
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, stretch_rigs.in_set(Step::Show));
}

fn stretch_rigs(time: Res<Time>, mut rigs: Query<(&mut Rig, &mut Transform)>) {
    for (mut rig, mut transform) in &mut rigs {
        rig.squash
            .smooth_nudge(&Vec2::ONE, SQUASH_RECOVERY, time.delta_secs());
        transform.scale = vec3(rig.facing * rig.squash.x, rig.squash.y, 1.0);
    }
}
