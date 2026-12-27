use tiny_skia::Color;

pub const INK: u32 = 0x2a1b3d;
pub const WHITE: u32 = 0xffffff;
pub const SKIN: u32 = 0xffd9a8;
pub const HOOD: u32 = 0x7a4fd0;
pub const HOOD_DARK: u32 = 0x4c2f94;
pub const SCARF: u32 = 0xff4b3e;
pub const STEEL: u32 = 0xe3ecf5;
pub const GOLD: u32 = 0xffc43d;

pub fn rgb(hex: u32) -> Color {
    rgba(hex, 1.0)
}

pub fn rgba(hex: u32, alpha: f32) -> Color {
    let [_, red, green, blue] = hex.to_be_bytes();
    let mut color = Color::from_rgba8(red, green, blue, 255);
    color.set_alpha(alpha);
    color
}

pub fn mix(from: u32, to: u32, amount: f32) -> u32 {
    let blended = from
        .to_be_bytes()
        .into_iter()
        .zip(to.to_be_bytes())
        .map(|(a, b)| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8);
    blended.fold(0, |hex, channel| (hex << 8) | u32::from(channel))
}
