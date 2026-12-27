use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::canvas::{Canvas, Shape};
use super::palette::{INK, WHITE, mix, rgb, rgba};

pub const TERRAIN_MARGIN: f32 = 28.0;
const TURF_DEPTH: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainStyle {
    pub soil: u32,
    pub turf: u32,
}

impl TerrainStyle {
    pub const BAMBOO_ROAD: Self = Self {
        soil: 0xb8744f,
        turf: 0x7ccf4f,
    };
    pub const GOLDEN_AFTERNOON: Self = Self {
        soil: 0xb0694a,
        turf: 0xe2b93f,
    };
    pub const PURPLE_DUSK: Self = Self {
        soil: 0x8a5a72,
        turf: 0x5fb28d,
    };
}

pub fn paint_terrain(size: (f32, f32), style: TerrainStyle, seed: u64) -> Canvas {
    let (width, height) = size;
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut canvas = Canvas::top_left(width + TERRAIN_MARGIN * 2.0, height + TERRAIN_MARGIN * 2.0);
    canvas.at((TERRAIN_MARGIN, TERRAIN_MARGIN), 0.0, |canvas| {
        paint_soil(canvas, size, style, &mut rng);
        paint_turf(canvas, width, style, &mut rng);
        paint_tufts(canvas, width, style, &mut rng);
    });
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
