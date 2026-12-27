use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, INK, SCARF, mix, rgb, rgba};
use super::scenery::{SCENERY_HEIGHT, SCENERY_WIDTH, SceneryArt, layer, wrapped};
use super::town::paper_lantern;

const WINDOW: u32 = 0xffd873;

impl SceneryArt {
    pub fn lantern_night() -> Self {
        Self {
            sky: night_sky(),
            mountains: far_castle(),
            hills: rooftops(&FAR_TOWN),
            grove: near_town(),
            foreground: eaves(),
        }
    }
}

struct Town {
    seed: u64,
    ground: f32,
    houses: usize,
    size: f32,
    wall: u32,
    roof: u32,
}

const FAR_TOWN: Town = Town {
    seed: 21,
    ground: 540.0,
    houses: 13,
    size: 0.8,
    wall: 0x5d4f9c,
    roof: 0x4b3f86,
};
const NEAR_TOWN: Town = Town {
    seed: 34,
    ground: 650.0,
    houses: 9,
    size: 1.25,
    wall: 0x443a7d,
    roof: 0x352c68,
};

fn night_sky() -> Canvas {
    let mut canvas = layer();
    let whole = Shape::polygon(&[
        (0.0, 0.0),
        (SCENERY_WIDTH, 0.0),
        (SCENERY_WIDTH, SCENERY_HEIGHT),
        (0.0, SCENERY_HEIGHT),
    ]);
    canvas.fill_vertical(&whole, (0.0, rgb(0x232463)), (620.0, rgb(0xb56aa8)));
    let mut rng = SmallRng::seed_from_u64(8);
    for _ in 0..90 {
        let spot = (
            rng.random_range(0.0..SCENERY_WIDTH),
            rng.random_range(0.0..400.0),
        );
        let star = Shape::circle(spot, rng.random_range(1.0..3.2));
        canvas.fill(&star, rgba(0xfff6d8, rng.random_range(0.4..1.0)));
    }
    canvas.glow((1090.0, 210.0), 330.0, 0xffe9b0, 0.75);
    canvas.fill(&Shape::circle((1090.0, 210.0), 92.0), rgb(0xfff2c9));
    for (x, y, radius) in [
        (1060.0, 180.0, 17.0),
        (1122.0, 232.0, 24.0),
        (1080.0, 252.0, 10.0),
    ] {
        canvas.fill(&Shape::circle((x, y), radius), rgb(0xf6dfa4));
    }
    for (x, y, width) in [
        (250.0, 190.0, 260.0),
        (700.0, 110.0, 190.0),
        (1210.0, 268.0, 300.0),
    ] {
        for (shift, lift, size) in [(0.0, 0.0, 1.0), (60.0, 16.0, 0.7)] {
            let wisp = Shape::rounded_rect((x + shift, y + lift), (width * size, 20.0), 10.0);
            canvas.fill(&wisp, rgba(0x8f7fd0, 0.55));
        }
    }
    canvas
}

fn far_castle() -> Canvas {
    let mut canvas = layer();
    for (x, height, half_width) in [
        (200.0, 170.0, 420.0),
        (900.0, 220.0, 460.0),
        (1450.0, 150.0, 330.0),
    ] {
        wrapped(&mut canvas, x, 600.0, |canvas| {
            let ridge = Shape::blob(&[
                (-half_width, 200.0),
                (-half_width, 0.0),
                (-half_width * 0.4, -height * 0.7),
                (0.0, -height),
                (half_width * 0.4, -height * 0.7),
                (half_width, 0.0),
                (half_width, 200.0),
            ]);
            canvas.fill(&ridge, rgb(0x7a5bb0));
        });
    }
    canvas.at((900.0, 385.0), 0.0, castle);
    canvas
}

fn castle(canvas: &mut Canvas) {
    let stone = 0x654a9e;
    for storey in 0..4 {
        let y = -(storey as f32) * 52.0;
        let half_width = 96.0 - storey as f32 * 20.0;
        let wall = Shape::rounded_rect((0.0, y - 14.0), (half_width * 1.4, 46.0), 2.0);
        canvas.fill(&wall, rgb(stone));
        for side in [-0.35, 0.35] {
            let window = Shape::rounded_rect((side * half_width, y - 10.0), (9.0, 14.0), 2.0);
            canvas.fill(&window, rgb(WINDOW));
        }
        gable(canvas, (0.0, y - 34.0), half_width, mix(stone, INK, 0.25));
    }
}

fn gable(canvas: &mut Canvas, (x, y): (f32, f32), half_width: f32, tint: u32) {
    let tiles = Shape::blob(&[
        (x - half_width, y),
        (x - half_width * 0.5, y - half_width * 0.24),
        (x, y - half_width * 0.52),
        (x + half_width * 0.5, y - half_width * 0.24),
        (x + half_width, y),
        (x, y + 6.0),
    ]);
    canvas.fill(&tiles, rgb(tint));
}

fn rooftops(town: &Town) -> Canvas {
    let mut canvas = layer();
    let mut rng = SmallRng::seed_from_u64(town.seed);
    let street = Shape::polygon(&[
        (0.0, town.ground),
        (SCENERY_WIDTH, town.ground),
        (SCENERY_WIDTH, SCENERY_HEIGHT),
        (0.0, SCENERY_HEIGHT),
    ]);
    canvas.fill(&street, rgb(town.wall));
    for house in 0..town.houses {
        let x = (house as f32 + 0.5) * SCENERY_WIDTH / town.houses as f32;
        let height = rng.random_range(60.0..150.0) * town.size;
        let half_width = rng.random_range(66.0..84.0) * town.size;
        let lights = rng.random_range(1..4);
        wrapped(&mut canvas, x, town.ground, |canvas| {
            let wall = Shape::rounded_rect((0.0, 0.0), (half_width * 1.6, height * 2.0), 2.0);
            canvas.fill(&wall, rgb(town.wall));
            for light in 0..lights {
                let spot = ((light as f32 - 1.0) * half_width * 0.45, -height * 0.55);
                canvas.glow(spot, 30.0 * town.size, WINDOW, 0.4);
                let pane = Shape::rounded_rect(spot, (17.0 * town.size, 22.0 * town.size), 2.0);
                canvas.fill(&pane, rgb(WINDOW));
            }
            gable(canvas, (0.0, -height), half_width * 1.2, town.roof);
        });
    }
    canvas
}

fn near_town() -> Canvas {
    let mut canvas = rooftops(&NEAR_TOWN);
    for swag in 0..4 {
        let left = swag as f32 * SCENERY_WIDTH / 4.0;
        let right = left + SCENERY_WIDTH / 4.0;
        let middle = (left + right) / 2.0;
        let string = Shape::curve(&[(left, 170.0), (middle, 250.0), (right, 170.0)]);
        canvas.stroke(&string, rgb(INK), 3.0);
        for (along, drop, paper) in [
            (0.18, 236.0, SCARF),
            (0.5, 284.0, GOLD),
            (0.82, 236.0, SCARF),
        ] {
            let spot = (left + (right - left) * along, drop);
            canvas.glow(spot, 74.0, 0xffb35c, 0.5);
            paper_lantern(&mut canvas, spot, paper);
        }
    }
    canvas
}

fn eaves() -> Canvas {
    let mut canvas = layer();
    for x in [260.0, 1130.0] {
        wrapped(&mut canvas, x, SCENERY_HEIGHT + 6.0, |canvas| {
            gable(canvas, (0.0, 0.0), 120.0, 0x1f1a45);
            let finial = Shape::circle((0.0, -62.0), 9.0);
            canvas.fill(&finial, rgb(0x1f1a45));
        });
    }
    canvas
}
