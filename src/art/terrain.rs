use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::canvas::{Canvas, Shape};
use super::palette::{INK, WHITE, mix, rgb, rgba};

pub const TERRAIN_MARGIN: f32 = 28.0;
const TURF_DEPTH: f32 = 20.0;
const BEAM_SPACING: f32 = 150.0;
const PLATE_WIDTH: f32 = 170.0;
const PLATE_HEIGHT: f32 = 120.0;
const TILE_WIDTH: f32 = 30.0;
const WINDOW: u32 = 0xffd873;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Meadow,
    Rooftop,
    Iron,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainStyle {
    pub surface: Surface,
    pub soil: u32,
    pub turf: u32,
}

impl TerrainStyle {
    pub const BAMBOO_ROAD: Self = Self {
        surface: Surface::Meadow,
        soil: 0xb8744f,
        turf: 0x7ccf4f,
    };
    pub const GOLDEN_AFTERNOON: Self = Self {
        surface: Surface::Meadow,
        soil: 0xb0694a,
        turf: 0xe2b93f,
    };
    pub const PURPLE_DUSK: Self = Self {
        surface: Surface::Meadow,
        soil: 0x8a5a72,
        turf: 0x5fb28d,
    };
    pub const LANTERN_ROOFS: Self = Self {
        surface: Surface::Rooftop,
        soil: 0x6d5fa8,
        turf: 0x3f6fb5,
    };
    pub const KITCHEN_IRON: Self = Self {
        surface: Surface::Iron,
        soil: 0x6b4a6a,
        turf: 0xe08a4e,
    };
    pub const THRONE_IRON: Self = Self {
        surface: Surface::Iron,
        soil: 0x5b3a58,
        turf: 0xffc43d,
    };
    pub const FESTIVAL_ROOFS: Self = Self {
        surface: Surface::Rooftop,
        soil: 0x7d5a94,
        turf: 0xc9506a,
    };
}

pub fn paint_terrain(size: (f32, f32), style: TerrainStyle, seed: u64) -> Canvas {
    let (width, height) = size;
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut canvas = Canvas::top_left(width + TERRAIN_MARGIN * 2.0, height + TERRAIN_MARGIN * 2.0);
    canvas.at(
        (TERRAIN_MARGIN, TERRAIN_MARGIN),
        0.0,
        |canvas| match style.surface {
            Surface::Rooftop => paint_house(canvas, size, style, &mut rng),
            Surface::Iron => paint_iron(canvas, size, style),
            Surface::Meadow => {
                paint_soil(canvas, size, style, &mut rng);
                paint_turf(canvas, width, style, &mut rng);
                paint_tufts(canvas, width, style, &mut rng);
            }
        },
    );
    canvas
}

fn paint_soil(
    canvas: &mut Canvas,
    (width, height): (f32, f32),
    style: TerrainStyle,
    rng: &mut SmallRng,
) {
    let slab = Shape::rounded_rect(
        (width / 2.0, height / 2.0),
        (width, height),
        14.0_f32.min(height / 2.0),
    );
    let buried_things = (width * height / 9000.0) as usize;
    canvas.toon_with(&slab, style.soil, |clip| {
        let stratum = Shape::curve(&wavy_line(width, height * 0.55, 10.0, rng));
        clip.stroke(&stratum, rgb(mix(style.soil, WHITE, 0.12)), 26.0);
        for _ in 0..buried_things {
            let center = (
                rng.random_range(16.0..width - 16.0),
                rng.random_range(40.0_f32.min(height * 0.7)..height),
            );
            let radii = (rng.random_range(5.0..15.0), rng.random_range(4.0..9.0));
            clip.fill(
                &Shape::ellipse(center, radii),
                rgb(mix(style.soil, INK, 0.2)),
            );
            clip.fill(
                &Shape::ellipse(
                    (center.0 - 1.5, center.1 - 2.0),
                    (radii.0 * 0.8, radii.1 * 0.7),
                ),
                rgb(mix(style.soil, WHITE, 0.25)),
            );
        }
    });
}

fn wavy_line(width: f32, y: f32, swing: f32, rng: &mut SmallRng) -> Vec<(f32, f32)> {
    let steps = (width / 90.0).ceil() as usize + 1;
    (0..=steps)
        .map(|step| {
            (
                step as f32 * 90.0 - 20.0,
                y + rng.random_range(-swing..swing),
            )
        })
        .collect()
}

fn paint_turf(canvas: &mut Canvas, width: f32, style: TerrainStyle, rng: &mut SmallRng) {
    let drips = (width / 26.0).round().max(2.0) as usize;
    let crest_steps = (width / 40.0).ceil().max(2.0) as usize;
    let mut edge = vec![(-6.0, 8.0)];
    edge.extend((0..=crest_steps).map(|step| (width * step as f32 / crest_steps as f32, -2.5)));
    edge.push((width + 6.0, 8.0));
    for drip in (0..drips).rev() {
        let left = width * drip as f32 / drips as f32;
        let depth = TURF_DEPTH + rng.random_range(-6.0..8.0);
        edge.push((left + width / drips as f32 * 0.75, depth));
        edge.push((left + width / drips as f32 * 0.25, depth));
        edge.push((left, 9.0));
    }
    let turf = Shape::blob(&edge);
    canvas.toon_with(&turf, style.turf, |clip| {
        let highlight = Shape::curve(&[(4.0, 1.5), (width / 2.0, 1.5), (width - 4.0, 1.5)]);
        clip.stroke(&highlight, rgba(WHITE, 0.45), 4.0);
    });
}

fn paint_tufts(canvas: &mut Canvas, width: f32, style: TerrainStyle, rng: &mut SmallRng) {
    for _ in 0..(width / 110.0) as usize {
        let x = rng.random_range(16.0..width - 16.0);
        let tall = rng.random_range(9.0..17.0);
        let tuft = Shape::polygon(&[
            (x - 9.0, 0.0),
            (x - 10.0, -tall * 0.7),
            (x - 3.5, -4.0),
            (x, -tall),
            (x + 3.5, -4.0),
            (x + 11.0, -tall * 0.6),
            (x + 9.0, 0.0),
        ]);
        canvas.outline(&tuft);
        canvas.fill(&tuft, rgb(style.turf));
    }
}

fn paint_house(
    canvas: &mut Canvas,
    (width, height): (f32, f32),
    style: TerrainStyle,
    rng: &mut SmallRng,
) {
    let wall = Shape::rounded_rect((width / 2.0, height / 2.0), (width - 16.0, height), 4.0);
    let timber = rgb(mix(style.soil, INK, 0.45));
    let bays = (width / BEAM_SPACING).round().max(1.0) as usize;
    let bay = width / bays as f32;
    canvas.toon_with(&wall, style.soil, |clip| {
        for post in 0..=bays {
            let x = post as f32 * bay;
            clip.stroke(&Shape::curve(&[(x, 0.0), (x, height)]), timber, 13.0);
        }
        for y in [58.0, 210.0, 362.0] {
            clip.stroke(&Shape::curve(&[(0.0, y), (width, y)]), timber, 11.0);
        }
    });
    if height > 100.0 {
        for index in 0..bays {
            let x = (index as f32 + 0.5) * bay;
            for y in [134.0, 286.0] {
                if rng.random_bool(0.55) {
                    paint_window(canvas, (x, y), timber);
                }
            }
        }
    }
    paint_tiles(canvas, width, style);
}

fn paint_window(canvas: &mut Canvas, (x, y): (f32, f32), timber: tiny_skia::Color) {
    canvas.glow((x, y), 84.0, WINDOW, 0.35);
    let pane = Shape::rounded_rect((x, y), (62.0, 76.0), 4.0);
    canvas.toon_with(&pane, WINDOW, |clip| {
        for offset in [-14.0, 14.0] {
            clip.stroke(
                &Shape::curve(&[(x + offset, y - 40.0), (x + offset, y + 40.0)]),
                timber,
                3.0,
            );
        }
        clip.stroke(&Shape::curve(&[(x - 34.0, y), (x + 34.0, y)]), timber, 3.0);
    });
}

fn paint_tiles(canvas: &mut Canvas, width: f32, style: TerrainStyle) {
    let count = ((width + 20.0) / TILE_WIDTH).round() as usize;
    let tile_width = (width + 20.0) / count as f32;
    for index in 0..count {
        let x = -10.0 + (index as f32 + 0.5) * tile_width;
        let tint = if index % 2 == 0 {
            style.turf
        } else {
            mix(style.turf, WHITE, 0.12)
        };
        let tile = Shape::rounded_rect((x, 14.0), (tile_width, 28.0), 10.0);
        canvas.toon(&tile, tint);
    }
    let ridge = Shape::rounded_rect((width / 2.0, 4.0), (width + 24.0, 12.0), 6.0);
    canvas.toon(&ridge, mix(style.turf, WHITE, 0.3));
}

fn paint_iron(canvas: &mut Canvas, (width, height): (f32, f32), style: TerrainStyle) {
    let slab = Shape::rounded_rect((width / 2.0, height / 2.0), (width, height), 6.0);
    let seam = rgb(mix(style.soil, INK, 0.4));
    let columns = (width / PLATE_WIDTH).round().max(1.0) as usize;
    let plate = width / columns as f32;
    canvas.toon_with(&slab, style.soil, |clip| {
        for column in 1..columns {
            let x = column as f32 * plate;
            clip.stroke(&Shape::curve(&[(x, 0.0), (x, height)]), seam, 6.0);
        }
        for row in 1..=(height / PLATE_HEIGHT) as usize {
            let y = 24.0 + row as f32 * PLATE_HEIGHT;
            clip.stroke(&Shape::curve(&[(0.0, y), (width, y)]), seam, 6.0);
        }
        for column in 0..columns {
            for row in 0..=(height / PLATE_HEIGHT) as usize {
                let (left, top) = (column as f32 * plate, 24.0 + row as f32 * PLATE_HEIGHT);
                for x in [left + 16.0, left + plate - 16.0] {
                    clip.fill(&Shape::circle((x, top + 18.0), 5.0), seam);
                }
            }
        }
    });
    let rim = Shape::rounded_rect((width / 2.0, 9.0), (width + 14.0, 22.0), 9.0);
    canvas.toon_with(&rim, style.turf, |clip| {
        let shine = Shape::curve(&[(6.0, 3.0), (width - 6.0, 3.0)]);
        clip.stroke(&shine, rgba(WHITE, 0.45), 4.0);
    });
}
