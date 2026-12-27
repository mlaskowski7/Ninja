use std::f32::consts::TAU;

use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, INK, SCARF, WHITE, rgb, rgba};

const TIMBER: u32 = 0x6b4a6e;
const FUR: u32 = 0x3a3157;
const CARDBOARD: u32 = 0xd9a066;
const GLOW: u32 = 0xffc46b;

#[derive(Debug)]
pub struct TownArt {
    pub lamp: Canvas,
    pub cat: Canvas,
    pub chimney: Canvas,
    pub laundry: Canvas,
    pub parcel: Canvas,
    pub mortar: Canvas,
    pub fountain: Canvas,
}

impl TownArt {
    pub fn paint() -> Self {
        Self {
            lamp: lamp(),
            cat: cat(),
            chimney: chimney(),
            laundry: laundry(),
            parcel: parcel(),
            mortar: mortar(),
            fountain: fountain(),
        }
    }
}

fn lamp() -> Canvas {
    let mut canvas = Canvas::centered(180.0, 220.0);
    canvas.glow((22.0, -30.0), 86.0, GLOW, 0.6);
    canvas.toon(
        &Shape::rounded_rect((-20.0, 10.0), (11.0, 190.0), 4.0),
        TIMBER,
    );
    canvas.toon(&Shape::rounded_rect((2.0, -78.0), (66.0, 9.0), 4.0), TIMBER);
    paper_lantern(&mut canvas, (22.0, -32.0), SCARF);
    canvas
}

pub fn paper_lantern(canvas: &mut Canvas, (x, y): (f32, f32), paper: u32) {
    canvas.toon_with(&Shape::ellipse((x, y), (25.0, 30.0)), paper, |clip| {
        clip.fill(
            &Shape::ellipse((x, y + 4.0), (15.0, 20.0)),
            rgba(GOLD, 0.65),
        );
        for rib in [-14.0, 0.0, 14.0] {
            let line =
                Shape::curve(&[(x - 28.0, y + rib), (x, y + rib + 4.0), (x + 28.0, y + rib)]);
            clip.stroke(&line, rgba(INK, 0.3), 2.0);
        }
    });
    for side in [-29.0, 29.0] {
        canvas.toon(&Shape::rounded_rect((x, y + side), (24.0, 8.0), 3.0), INK);
    }
}

fn cat() -> Canvas {
    let mut canvas = Canvas::centered(110.0, 100.0);
    let tail = Shape::curve(&[(20.0, 38.0), (44.0, 34.0), (42.0, 8.0), (32.0, -4.0)]);
    canvas.stroke(&tail, rgb(INK), 15.0);
    canvas.stroke(&tail, rgb(FUR), 9.0);
    let body = Shape::blob(&[
        (-20.0, 42.0),
        (-20.0, 12.0),
        (0.0, -4.0),
        (22.0, 14.0),
        (25.0, 42.0),
    ]);
    canvas.toon(&body, FUR);
    for side in [-1.0, 1.0] {
        let ear = Shape::polygon(&[
            (-3.0 + side * 25.0, -20.0),
            (-3.0 + side * 22.0, -44.0),
            (-3.0 + side * 5.0, -32.0),
        ]);
        canvas.toon(&ear, FUR);
    }
    canvas.toon(&Shape::ellipse((-3.0, -16.0), (28.0, 22.0)), FUR);
    for x in [-15.0, 9.0] {
        canvas.fill(&Shape::ellipse((x, -17.0), (8.0, 9.0)), rgb(0xffe27a));
        canvas.fill(&Shape::ellipse((x + 1.0, -17.0), (2.6, 7.0)), rgb(INK));
    }
    canvas.fill(&Shape::ellipse((-3.0, -7.0), (3.0, 2.2)), rgb(0xff8fb0));
    canvas
}

fn chimney() -> Canvas {
    let mut canvas = Canvas::centered(90.0, 100.0);
    canvas.toon_with(
        &Shape::rounded_rect((0.0, 10.0), (46.0, 72.0), 4.0),
        0x9a5f72,
        |clip| {
            for (x, y) in [(-12.0, -8.0), (12.0, 8.0), (-10.0, 26.0)] {
                clip.fill(
                    &Shape::rounded_rect((x, y), (18.0, 9.0), 2.0),
                    rgba(WHITE, 0.16),
                );
            }
        },
    );
    canvas.toon(
        &Shape::rounded_rect((0.0, -28.0), (62.0, 15.0), 4.0),
        0x7c4a63,
    );
    canvas
}

fn laundry() -> Canvas {
    let mut canvas = Canvas::centered(320.0, 190.0);
    for x in [-145.0, 145.0] {
        canvas.toon(&Shape::rounded_rect((x, 12.0), (10.0, 160.0), 4.0), TIMBER);
    }
    let rope = Shape::curve(&[(-145.0, -58.0), (0.0, -44.0), (145.0, -58.0)]);
    canvas.stroke(&rope, rgb(INK), 3.0);
    for (x, cloth) in [(-80.0, 0x7fc8e8), (0.0, 0xffb3c7), (80.0, 0xfff1a8)] {
        canvas.at((x, -26.0), x * 0.04, |canvas| shirt(canvas, cloth));
    }
    canvas
}

fn shirt(canvas: &mut Canvas, cloth: u32) {
    let shape = Shape::polygon(&[
        (-15.0, -20.0),
        (15.0, -20.0),
        (32.0, -4.0),
        (23.0, 8.0),
        (16.0, 2.0),
        (16.0, 34.0),
        (-16.0, 34.0),
        (-16.0, 2.0),
        (-23.0, 8.0),
        (-32.0, -4.0),
    ]);
    canvas.toon(&shape, cloth);
}

fn parcel() -> Canvas {
    let mut canvas = Canvas::centered(66.0, 60.0);
    for step in 0..8 {
        canvas.at((0.0, 0.0), step as f32 * 45.0, |canvas| {
            let thorn = Shape::polygon(&[(-6.0, -18.0), (0.0, -29.0), (6.0, -18.0)]);
            canvas.toon(&thorn, WHITE);
        });
    }
    let carton = Shape::rounded_rect((0.0, 0.0), (42.0, 38.0), 5.0);
    canvas.toon_with(&carton, CARDBOARD, |clip| {
        clip.stroke(&Shape::curve(&[(0.0, -30.0), (0.0, 30.0)]), rgb(SCARF), 6.0);
        clip.stroke(&Shape::curve(&[(-30.0, 0.0), (30.0, 0.0)]), rgb(SCARF), 6.0);
    });
    canvas.toon(&Shape::circle((0.0, 0.0), 8.0), GOLD);
    canvas
}

fn mortar() -> Canvas {
    let mut canvas = Canvas::centered(90.0, 70.0);
    let tube = Shape::polygon(&[(-22.0, -24.0), (22.0, -24.0), (28.0, 28.0), (-28.0, 28.0)]);
    canvas.toon_with(&tube, SCARF, |clip| {
        for y in [-10.0, 14.0] {
            clip.stroke(&Shape::curve(&[(-34.0, y), (34.0, y)]), rgb(GOLD), 7.0);
        }
    });
    canvas.toon(&Shape::ellipse((0.0, -25.0), (24.0, 7.0)), INK);
    canvas
}

fn fountain() -> Canvas {
    let mut canvas = Canvas::centered(170.0, 260.0);
    canvas.glow((0.0, 0.0), 84.0, GLOW, 0.5);
    for (reach, tint) in [(1.0, SCARF), (0.72, GOLD), (0.42, WHITE)] {
        let flame = Shape::blob(&[
            (-14.0 * reach, 124.0),
            (-34.0 * reach, 20.0),
            (-22.0 * reach, -50.0),
            (0.0, -118.0 * reach),
            (22.0 * reach, -50.0),
            (34.0 * reach, 20.0),
            (14.0 * reach, 124.0),
        ]);
        canvas.fill(&flame, rgba(tint, 0.9));
    }
    for step in 0..14 {
        let angle = step as f32 / 14.0 * TAU;
        let reach = if step % 2 == 0 { 62.0 } else { 46.0 };
        let spot = (angle.cos() * reach, -44.0 + angle.sin() * reach);
        let tint = if step % 3 == 0 { WHITE } else { GOLD };
        canvas.fill(&Shape::circle(spot, 5.0), rgb(tint));
    }
    canvas
}
