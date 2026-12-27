use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

const CARTOON_FONTS: &str = "'Chalkboard SE', 'Marker Felt', 'Comic Sans MS', sans-serif";
const SHARPNESS: f32 = 2.0;
const INK: Color = Color::srgb(0.165, 0.106, 0.239);

pub fn label(words: impl Into<String>, size: f32, position: Vec3) -> impl Bundle {
    (
        Text2d::new(words),
        TextFont {
            font: FontSource::families(CARTOON_FONTS),
            font_size: FontSize::Px(size * SHARPNESS),
            weight: FontWeight::BOLD,
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::justify(Justify::Center),
        Text2dShadow {
            offset: vec2(size * 0.09, -size * 0.09) * SHARPNESS,
            color: INK,
        },
        Transform::from_translation(position).with_scale(Vec3::splat(1.0 / SHARPNESS)),
    )
}

pub fn handwriting(words: impl Into<String>, size: f32, position: Vec3) -> impl Bundle {
    (
        Text2d::new(words),
        TextFont {
            font: FontSource::families(CARTOON_FONTS),
            font_size: FontSize::Px(size * SHARPNESS),
            weight: FontWeight::BOLD,
            ..default()
        },
        TextColor(INK),
        TextLayout::justify(Justify::Left),
        Anchor::TOP_LEFT,
        Transform::from_translation(position).with_scale(Vec3::splat(1.0 / SHARPNESS)),
    )
}

pub fn ink_label(words: impl Into<String>, size: f32, position: Vec3) -> impl Bundle {
    (
        Text2d::new(words),
        TextFont {
            font: FontSource::families(CARTOON_FONTS),
            font_size: FontSize::Px(size * SHARPNESS),
            weight: FontWeight::BOLD,
            ..default()
        },
        TextColor(INK),
        TextLayout::justify(Justify::Center),
        Transform::from_translation(position).with_scale(Vec3::splat(1.0 / SHARPNESS)),
    )
}
