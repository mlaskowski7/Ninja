use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::canvas::{Canvas, Shape};
use super::palette::{WHITE, mix, rgb, rgba};

pub const SCENERY_WIDTH: f32 = 1600.0;
pub const SCENERY_HEIGHT: f32 = 760.0;
const HAZE: u32 = 0xffeec2;

#[derive(Debug)]
pub struct SceneryArt {
    pub sky: Canvas,
    pub mountains: Canvas,
    pub hills: Canvas,
    pub grove: Canvas,
    pub foreground: Canvas,
}

impl SceneryArt {
    pub fn bamboo_road() -> Self {
        Self {
            sky: morning_sky(),
            mountains: mountains(),
            hills: hills(),
            grove: grove(),
            foreground: foreground(),
        }
    }
}

pub(super) fn layer() -> Canvas {
    Canvas::top_left(SCENERY_WIDTH, SCENERY_HEIGHT)
}

pub(super) fn wrapped(canvas: &mut Canvas, x: f32, y: f32, draw: impl Fn(&mut Canvas)) {
    for lap in [-SCENERY_WIDTH, 0.0, SCENERY_WIDTH] {
        canvas.at((x + lap, y), 0.0, &draw);
    }
}

fn morning_sky() -> Canvas {
    let mut canvas = layer();
    let whole = Shape::polygon(&[
        (0.0, 0.0),
        (SCENERY_WIDTH, 0.0),
        (SCENERY_WIDTH, SCENERY_HEIGHT),
        (0.0, SCENERY_HEIGHT),
    ]);
    canvas.fill_vertical(&whole, (0.0, rgb(0x54c5ee)), (560.0, rgb(HAZE)));
    canvas.glow((1080.0, 250.0), 420.0, 0xfff6c9, 0.95);
    canvas.fill(&Shape::circle((1080.0, 250.0), 74.0), rgb(0xfffbe6));
    for (x, y, size) in [
        (180.0, 130.0, 1.2),
        (620.0, 220.0, 0.8),
        (860.0, 90.0, 1.0),
        (1390.0, 150.0, 1.3),
    ] {
        cloud(&mut canvas, (x, y), size);
    }
    canvas
}

fn cloud(canvas: &mut Canvas, (x, y): (f32, f32), size: f32) {
    let puffs = [
        (-62.0, 8.0, 26.0),
        (-28.0, -10.0, 36.0),
        (18.0, -20.0, 44.0),
        (58.0, 2.0, 30.0),
    ];
    for (tint, drop) in [(0xcfeaf5, 7.0), (WHITE, 0.0)] {
        for (dx, dy, radius) in puffs {
            canvas.fill(
                &Shape::circle((x + dx * size, y + (dy + drop) * size), radius * size),
                rgb(tint),
            );
        }
        let base = Shape::rounded_rect(
            (x, y + (22.0 + drop) * size),
            (184.0 * size, 26.0 * size),
            12.0 * size,
        );
        canvas.fill(&base, rgb(tint));
    }
}

fn mountains() -> Canvas {
    let mut canvas = layer();
    for (x, height, half_width, tint) in [
        (120.0, 250.0, 300.0, 0xa9dbe3),
        (980.0, 230.0, 320.0, 0xa9dbe3),
        (560.0, 330.0, 340.0, 0x8fcfdc),
        (1360.0, 290.0, 300.0, 0x8fcfdc),
    ] {
        wrapped(&mut canvas, x, 560.0, |canvas| {
            mountain(canvas, height, half_width, tint)
        });
    }
    fade_into_haze(&mut canvas, 380.0, 620.0);
    canvas
}

fn mountain(canvas: &mut Canvas, height: f32, half_width: f32, tint: u32) {
    let slope = |side: f32| (side * half_width * 0.36, -height * 0.55);
    let peak = Shape::blob(&[
        (-half_width, 210.0),
        (-half_width, 0.0),
        slope(-1.0),
        (-26.0, -height),
        (26.0, -height),
        slope(1.0),
        (half_width, 0.0),
        (half_width, 210.0),
    ]);
    canvas.fill(&peak, rgb(tint));
    let cap = Shape::blob(&[
        (-26.0, -height + 1.0),
        (26.0, -height + 1.0),
        (62.0, -height * 0.76),
        (34.0, -height * 0.82),
        (10.0, -height * 0.7),
        (-18.0, -height * 0.82),
        (-58.0, -height * 0.76),
    ]);
    canvas.fill(&cap, rgba(WHITE, 0.85));
}

fn fade_into_haze(canvas: &mut Canvas, top: f32, bottom: f32) {
    let mist = Shape::polygon(&[
        (0.0, top),
        (SCENERY_WIDTH, top),
        (SCENERY_WIDTH, SCENERY_HEIGHT),
        (0.0, SCENERY_HEIGHT),
    ]);
    canvas.fill_vertical(&mist, (top, rgba(HAZE, 0.0)), (bottom, rgba(HAZE, 1.0)));
}

fn hills() -> Canvas {
    let mut canvas = layer();
    for (x, y, radii, tint) in [
        (300.0, 720.0, (460.0, 250.0), 0xb5dd8f),
        (1160.0, 740.0, (520.0, 290.0), 0xb5dd8f),
        (760.0, 780.0, (430.0, 250.0), 0x9bd07f),
        (1560.0, 790.0, (400.0, 240.0), 0x9bd07f),
    ] {
        wrapped(&mut canvas, x, y, |canvas| {
            canvas.fill(&Shape::ellipse((0.0, 0.0), radii), rgb(tint))
        });
    }
    for (x, y, size) in [
        (270.0, 476.0, 0.9),
        (380.0, 484.0, 0.7),
        (1090.0, 456.0, 1.0),
        (1210.0, 458.0, 0.75),
    ] {
        canvas.at((x, y), 0.0, |canvas| cottage(canvas, size));
    }
    canvas.at((1330.0, 474.0), 0.0, pagoda);
    canvas
}

fn cottage(canvas: &mut Canvas, size: f32) {
    let wall = Shape::rounded_rect((0.0, -12.0 * size), (52.0 * size, 34.0 * size), 3.0);
    canvas.fill(&wall, rgb(0xfff1d6));
    canvas.fill(
        &Shape::rounded_rect((4.0 * size, -8.0 * size), (12.0 * size, 22.0 * size), 2.0),
        rgb(0xd9a574),
    );
    roof(canvas, (0.0, -28.0 * size), 40.0 * size);
}

fn roof(canvas: &mut Canvas, (x, y): (f32, f32), half_width: f32) {
    let tiles = Shape::blob(&[
        (x - half_width, y + 4.0),
        (x - half_width * 0.45, y - half_width * 0.3),
        (x, y - half_width * 0.62),
        (x + half_width * 0.45, y - half_width * 0.3),
        (x + half_width, y + 4.0),
        (x, y + 7.0),
    ]);
    canvas.fill(&tiles, rgb(0xe88a6a));
}

fn pagoda(canvas: &mut Canvas) {
    for storey in 0..4 {
        let y = -(storey as f32) * 36.0;
        let half_width = 44.0 - storey as f32 * 7.0;
        canvas.fill(
            &Shape::rounded_rect((0.0, y - 10.0), (half_width * 1.1, 34.0), 2.0),
            rgb(0xfff1d6),
        );
        roof(canvas, (0.0, y - 26.0), half_width);
    }
}

fn grove() -> Canvas {
    let mut canvas = layer();
    let mut rng = SmallRng::seed_from_u64(11);
    for row in 0..2 {
        let tint = mix(0x6fbf5f, 0xe4f2c4, 0.66 - row as f32 * 0.26);
        for stalk in 0..11 {
            let x = stalk as f32 * SCENERY_WIDTH / 11.0 + rng.random_range(-46.0..46.0);
            let lean = rng.random_range(-24.0..24.0);
            let seed = rng.random();
            wrapped(&mut canvas, x, 0.0, |canvas| {
                bamboo(canvas, lean, tint, seed)
            });
        }
    }
    canvas
}

fn bamboo(canvas: &mut Canvas, lean: f32, tint: u32, seed: u64) {
    let mut rng = SmallRng::seed_from_u64(seed);
    let width = rng.random_range(11.0..19.0);
    let joint_gap = rng.random_range(78.0..104.0);
    let x_at = |y: f32| lean * (1.0 - y / SCENERY_HEIGHT).powi(2);
    let mut y = SCENERY_HEIGHT;
    while y > -joint_gap {
        let (low, high) = (x_at(y), x_at(y - joint_gap));
        let segment = Shape::polygon(&[
            (low - width / 2.0, y),
            (high - width / 2.0, y - joint_gap + 4.0),
            (high + width / 2.0, y - joint_gap + 4.0),
            (low + width / 2.0, y),
        ]);
        canvas.fill(&segment, rgb(tint));
        let sheen = Shape::curve(&[
            (low - width * 0.2, y - 4.0),
            (high - width * 0.2, y - joint_gap + 10.0),
        ]);
        canvas.stroke(&sheen, rgba(WHITE, 0.3), width * 0.2);
        if y < 470.0 && rng.random_bool(0.6) {
            let side = if rng.random_bool(0.5) { 1.0 } else { -1.0 };
            leaf_spray(canvas, (low, y), side, tint);
        }
        y -= joint_gap;
    }
}

fn leaf_spray(canvas: &mut Canvas, base: (f32, f32), side: f32, tint: u32) {
    for (degrees, length) in [(-28.0, 58.0), (4.0, 70.0), (34.0, 54.0)] {
        canvas.at(base, degrees * side, |canvas| {
            let blade = Shape::blob(&[
                (0.0, 0.0),
                (side * length * 0.4, -6.0),
                (side * length, 2.0),
                (side * length * 0.4, 5.0),
            ]);
            canvas.fill(&blade, rgb(mix(tint, 0x4aa04a, 0.1)));
        });
    }
}

fn foreground() -> Canvas {
    let mut canvas = layer();
    let mut rng = SmallRng::seed_from_u64(5);
    for clump in 0..3 {
        let x = clump as f32 * SCENERY_WIDTH / 3.0 + rng.random_range(-70.0..70.0);
        wrapped(&mut canvas, x, SCENERY_HEIGHT, |canvas| {
            for (degrees, length) in [
                (-62.0, 50.0),
                (-34.0, 68.0),
                (-6.0, 80.0),
                (24.0, 64.0),
                (55.0, 48.0),
            ] {
                canvas.at((0.0, 0.0), degrees, |canvas| {
                    let blade = Shape::blob(&[
                        (-9.0, 10.0),
                        (-7.0, -length * 0.5),
                        (0.0, -length),
                        (7.0, -length * 0.5),
                        (9.0, 10.0),
                    ]);
                    canvas.fill(&blade, rgb(0x2f6b57));
                });
            }
        });
    }
    canvas
}
