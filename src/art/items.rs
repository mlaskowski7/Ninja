use std::f32::consts::TAU;

use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, INK, SCARF, STEEL, WHITE, rgb, rgba};

const WOOD: u32 = 0xc98350;
const RICE: u32 = 0xfffaf0;
const SEAWEED: u32 = 0x2f5d50;
const PINK: u32 = 0xff7fa5;

#[derive(Debug)]
pub struct ItemArt {
    pub chopsticks: Canvas,
    pub fish_cake: Canvas,
    pub onigiri: Canvas,
    pub onigiri_eaten: Canvas,
    pub noodle_stand: Canvas,
    pub lantern_glow: Canvas,
    pub sticky_bush: Canvas,
    pub sawhorse: Canvas,
    pub log: Canvas,
    pub slash: Canvas,
    pub spark: Canvas,
    pub steam: Canvas,
    pub leaf: Canvas,
    pub gate: Canvas,
    pub sign: Canvas,
    pub panel: Canvas,
    pub card: Canvas,
    pub shockwave: Canvas,
    pub shadow: Canvas,
    pub warning: Canvas,
    pub hud: Canvas,
}

impl ItemArt {
    pub fn paint() -> Self {
        Self {
            chopsticks: chopsticks(),
            fish_cake: fish_cake(),
            onigiri: onigiri(),
            onigiri_eaten: onigiri_eaten(),
            noodle_stand: noodle_stand(),
            lantern_glow: lantern_glow(),
            sticky_bush: sticky_bush(),
            sawhorse: sawhorse(),
            log: log(),
            slash: slash(),
            spark: spark(),
            steam: steam(),
            leaf: leaf(),
            gate: gate(),
            sign: sign(),
            panel: panel(1020.0, 190.0),
            card: panel(660.0, 330.0),
            shockwave: shockwave(),
            shadow: shadow(),
            warning: warning(),
            hud: hud(),
        }
    }
}

fn chopsticks() -> Canvas {
    let mut canvas = Canvas::centered(52.0, 22.0);
    for (y, degrees) in [(-3.5, 5.0), (3.5, -5.0)] {
        canvas.at((0.0, y), degrees, |canvas| {
            let stick = Shape::polygon(&[(-21.0, -2.8), (21.0, -1.2), (21.0, 1.2), (-21.0, 2.8)]);
            canvas.toon_with(&stick, SCARF, |clip| {
                clip.stroke(
                    &Shape::curve(&[(-15.0, -5.0), (-15.0, 5.0)]),
                    rgb(GOLD),
                    4.0,
                );
            });
        });
    }
    canvas
}

fn fish_cake() -> Canvas {
    let mut canvas = Canvas::centered(44.0, 44.0);
    let scallops = 10;
    let edge: Vec<_> = (0..scallops * 2)
        .map(|index| {
            let radius = if index % 2 == 0 { 17.0 } else { 14.0 };
            polar(index as f32 / (scallops * 2) as f32, radius)
        })
        .collect();
    canvas.toon(&Shape::blob(&edge), WHITE);
    let swirl: Vec<_> = (0..16)
        .map(|step| polar(step as f32 / 9.0, 1.5 + step as f32 * 0.6))
        .collect();
    canvas.stroke(&Shape::curve(&swirl), rgb(PINK), 3.6);
    canvas
}

fn polar(turns: f32, radius: f32) -> (f32, f32) {
    let (sin, cos) = (turns * TAU).sin_cos();
    (cos * radius, sin * radius)
}

fn rice_ball() -> Shape {
    Shape::blob(&[
        (0.0, -16.0),
        (10.0, -5.0),
        (17.0, 9.0),
        (8.0, 15.0),
        (-8.0, 15.0),
        (-17.0, 9.0),
        (-10.0, -5.0),
    ])
}

fn onigiri() -> Canvas {
    let mut canvas = Canvas::centered(44.0, 42.0);
    canvas.toon_with(&rice_ball(), RICE, |clip| {
        clip.fill(
            &Shape::rounded_rect((0.0, 13.0), (14.0, 15.0), 2.0),
            rgb(SEAWEED),
        );
    });
    for x in [-5.0, 5.0] {
        canvas.fill(&Shape::ellipse((x, -1.0), (1.8, 2.8)), rgb(INK));
        canvas.fill(&Shape::ellipse((x * 1.9, 3.0), (2.6, 1.6)), rgba(PINK, 0.8));
    }
    canvas
}

fn onigiri_eaten() -> Canvas {
    let mut canvas = Canvas::centered(44.0, 42.0);
    canvas.fill(&rice_ball(), rgba(INK, 0.35));
    canvas.stroke(&rice_ball(), rgba(INK, 0.6), 2.5);
    canvas
}

fn noodle_stand() -> Canvas {
    let mut canvas = Canvas::centered(190.0, 180.0);
    for x in [-62.0, 62.0] {
        canvas.toon(&Shape::rounded_rect((x, 10.0), (9.0, 150.0), 3.0), WOOD);
    }
    canvas.toon(&Shape::rounded_rect((0.0, 58.0), (152.0, 54.0), 5.0), WOOD);
    canvas.toon(
        &Shape::rounded_rect((0.0, 32.0), (164.0, 11.0), 4.0),
        0xe7a86b,
    );
    stand_pot(&mut canvas);
    stand_awning(&mut canvas);
    canvas
}

fn stand_pot(canvas: &mut Canvas) {
    let pot = Shape::blob(&[
        (-22.0, 4.0),
        (22.0, 4.0),
        (24.0, 18.0),
        (14.0, 27.0),
        (-14.0, 27.0),
        (-24.0, 18.0),
    ]);
    canvas.toon(&pot, 0x5b5570);
    canvas.toon(&Shape::rounded_rect((0.0, 3.0), (54.0, 8.0), 4.0), 0x7d7697);
}

fn stand_awning(canvas: &mut Canvas) {
    let stripes = 6;
    let width = 172.0 / stripes as f32;
    for index in 0..stripes {
        let left = -86.0 + index as f32 * width;
        let middle = left + width / 2.0;
        let hex = if index % 2 == 0 { SCARF } else { RICE };
        let flap = Shape::blob(&[
            (left + 2.0, -70.0),
            (left + width - 2.0, -70.0),
            (left + width, -44.0),
            (middle, -34.0),
            (left, -44.0),
        ]);
        canvas.toon(&flap, hex);
    }
    canvas.toon(&Shape::rounded_rect((0.0, -72.0), (180.0, 14.0), 6.0), WOOD);
}

fn lantern_glow() -> Canvas {
    let mut canvas = Canvas::centered(160.0, 160.0);
    canvas.glow((0.0, 0.0), 79.0, 0xffd27a, 0.8);
    canvas
}

fn sticky_bush() -> Canvas {
    let mut canvas = Canvas::centered(104.0, 76.0);
    for (center, radius) in [
        ((-26.0, 12.0), 17.0),
        ((26.0, 12.0), 17.0),
        ((0.0, -4.0), 24.0),
    ] {
        canvas.toon_with(&Shape::circle(center, radius), RICE, |clip| {
            for grain in 0..7 {
                let (x, y) = polar(grain as f32 * 0.38, radius * (0.3 + grain as f32 * 0.09));
                clip.fill(
                    &Shape::ellipse((center.0 + x, center.1 + y), (3.0, 1.8)),
                    rgb(0xe3d6c4),
                );
            }
        });
    }
    let base = Shape::blob(&[
        (-46.0, 20.0),
        (0.0, 14.0),
        (46.0, 20.0),
        (42.0, 33.0),
        (-42.0, 33.0),
    ]);
    canvas.toon(&base, SEAWEED);
    canvas
}

fn sawhorse() -> Canvas {
    let mut canvas = Canvas::centered(92.0, 96.0);
    for x in [-27.0, -9.0, 9.0, 27.0] {
        spike(&mut canvas, (x, -16.0), 0.0);
    }
    for (x, lean) in [(-24.0, 12.0), (24.0, -12.0)] {
        canvas.at((x, 8.0), lean, |canvas| {
            canvas.toon(&Shape::rounded_rect((0.0, 0.0), (9.0, 50.0), 3.0), WOOD);
        });
    }
    let plank = Shape::rounded_rect((0.0, -10.0), (76.0, 20.0), 4.0);
    canvas.toon_with(&plank, GOLD, |clip| {
        for x in [-30.0, -8.0, 14.0, 36.0] {
            let stripe = Shape::polygon(&[
                (x, -22.0),
                (x + 10.0, -22.0),
                (x - 6.0, 2.0),
                (x - 16.0, 2.0),
            ]);
            clip.fill(&stripe, rgb(SCARF));
        }
    });
    canvas
}

fn spike(canvas: &mut Canvas, root: (f32, f32), degrees: f32) {
    canvas.at(root, degrees, |canvas| {
        let cone = Shape::polygon(&[(-8.0, 3.0), (0.0, -21.0), (8.0, 3.0)]);
        canvas.toon_with(&cone, STEEL, |clip| {
            let tip = Shape::polygon(&[(-4.0, -10.0), (0.0, -24.0), (4.0, -10.0)]);
            clip.fill(&tip, rgb(SCARF));
        });
    });
}

fn log() -> Canvas {
    let mut canvas = Canvas::centered(150.0, 92.0);
    for x in [-40.0, -14.0, 12.0] {
        spike(&mut canvas, (x, -14.0), 0.0);
        spike(&mut canvas, (x, 14.0), 180.0);
    }
    spike(&mut canvas, (-54.0, 0.0), -90.0);
    spike(&mut canvas, (56.0, 0.0), 90.0);
    canvas.toon(&Shape::rounded_rect((0.0, 0.0), (118.0, 36.0), 15.0), WOOD);
    canvas.toon(&Shape::ellipse((50.0, 0.0), (11.0, 18.0)), 0xf0c48c);
    canvas.stroke(&Shape::ellipse((50.0, 0.0), (5.0, 9.0)), rgb(WOOD), 2.4);
    canvas
}

fn slash() -> Canvas {
    let mut canvas = Canvas::centered(150.0, 130.0);
    let crescent = |thickness: f32| {
        Shape::blob(&[
            (-34.0, -56.0),
            (26.0, -48.0),
            (62.0, 0.0),
            (26.0, 48.0),
            (-34.0, 56.0),
            (16.0, 40.0 - thickness),
            (62.0 - thickness, 0.0),
            (16.0, -40.0 + thickness),
        ])
    };
    canvas.fill(&crescent(34.0), rgba(0x9fe8ff, 0.55));
    canvas.fill(&crescent(18.0), rgba(WHITE, 0.95));
    canvas
}

fn spark() -> Canvas {
    let mut canvas = Canvas::centered(52.0, 52.0);
    let star: Vec<_> = (0..16)
        .map(|index| {
            let radius = [24.0, 7.0, 15.0, 7.0][index % 4];
            polar(index as f32 / 16.0, radius)
        })
        .collect();
    canvas.fill(&Shape::polygon(&star), rgb(GOLD));
    canvas.fill(&Shape::circle((0.0, 0.0), 8.0), rgb(WHITE));
    canvas
}

fn steam() -> Canvas {
    let mut canvas = Canvas::centered(56.0, 56.0);
    let puff = [((-8.0, 4.0), 14.0), ((9.0, 5.0), 13.0), ((0.0, -8.0), 14.0)];
    for (center, radius) in puff {
        canvas.fill(&Shape::circle(center, radius + 2.5), rgb(0xd9d0ea));
    }
    for (center, radius) in puff {
        canvas.fill(
            &Shape::circle((center.0 - 1.0, center.1 - 2.0), radius),
            rgb(WHITE),
        );
    }
    canvas
}

fn leaf() -> Canvas {
    let mut canvas = Canvas::centered(30.0, 14.0);
    canvas.fill(
        &Shape::blob(&[(-13.0, 0.0), (0.0, -4.5), (13.0, 0.0), (0.0, 4.5)]),
        rgb(0x8fce5a),
    );
    canvas.stroke(
        &Shape::curve(&[(-12.0, 0.0), (12.0, 0.0)]),
        rgb(0x5e9f45),
        1.4,
    );
    canvas
}

fn gate() -> Canvas {
    let mut canvas = Canvas::centered(290.0, 270.0);
    for x in [-84.0, 84.0] {
        canvas.toon(&Shape::rounded_rect((x, 18.0), (24.0, 230.0), 5.0), SCARF);
        canvas.toon(
            &Shape::rounded_rect((x, 122.0), (36.0, 24.0), 5.0),
            0x5b5570,
        );
    }
    canvas.toon(
        &Shape::rounded_rect((0.0, -48.0), (216.0, 20.0), 5.0),
        SCARF,
    );
    canvas.toon(&Shape::rounded_rect((0.0, -68.0), (34.0, 40.0), 4.0), GOLD);
    let lintel = Shape::blob(&[
        (-132.0, -122.0),
        (-60.0, -110.0),
        (0.0, -108.0),
        (60.0, -110.0),
        (132.0, -122.0),
        (124.0, -92.0),
        (60.0, -86.0),
        (0.0, -85.0),
        (-60.0, -86.0),
        (-124.0, -92.0),
    ]);
    canvas.toon(&lintel, SCARF);
    canvas
}

fn sign() -> Canvas {
    let mut canvas = Canvas::centered(300.0, 200.0);
    canvas.toon(&Shape::rounded_rect((0.0, 48.0), (14.0, 100.0), 4.0), WOOD);
    let board = Shape::blob(&[
        (-132.0, -78.0),
        (0.0, -82.0),
        (132.0, -77.0),
        (136.0, -36.0),
        (131.0, 7.0),
        (0.0, 11.0),
        (-133.0, 6.0),
        (-136.0, -36.0),
    ]);
    canvas.toon_with(&board, 0xe7a86b, |clip| {
        for y in [-52.0, -22.0] {
            let seam = Shape::curve(&[(-140.0, y), (0.0, y - 3.0), (140.0, y + 1.0)]);
            clip.stroke(&seam, rgb(0xd08f55), 2.4);
        }
    });
    canvas
}

fn panel(width: f32, height: f32) -> Canvas {
    let mut canvas = Canvas::centered(width + 20.0, height + 20.0);
    let paper = Shape::rounded_rect((0.0, 0.0), (width, height), 30.0);
    canvas.toon(&paper, RICE);
    canvas
}

fn shockwave() -> Canvas {
    let mut canvas = Canvas::centered(84.0, 76.0);
    let wave = Shape::blob(&[
        (-34.0, 30.0),
        (-26.0, 2.0),
        (-4.0, -26.0),
        (24.0, -28.0),
        (10.0, -12.0),
        (16.0, 8.0),
        (32.0, 30.0),
    ]);
    canvas.toon_with(&wave, 0xff7a3d, |clip| {
        let glow = Shape::blob(&[
            (-20.0, 34.0),
            (-10.0, 6.0),
            (6.0, -8.0),
            (4.0, 14.0),
            (16.0, 34.0),
        ]);
        clip.fill(&glow, rgb(0xffd45c));
    });
    canvas
}

fn shadow() -> Canvas {
    let mut canvas = Canvas::centered(80.0, 18.0);
    canvas.fill(&Shape::ellipse((0.0, 0.0), (39.0, 8.0)), rgba(INK, 0.22));
    canvas.fill(&Shape::ellipse((0.0, 0.0), (28.0, 5.0)), rgba(INK, 0.27));
    canvas
}

fn warning() -> Canvas {
    let mut canvas = Canvas::centered(52.0, 56.0);
    let flag = Shape::polygon(&[(0.0, -24.0), (22.0, 14.0), (-22.0, 14.0)]);
    canvas.toon(&flag, SCARF);
    canvas.fill(
        &Shape::rounded_rect((0.0, -5.0), (5.0, 13.0), 2.5),
        rgb(WHITE),
    );
    canvas.fill(&Shape::circle((0.0, 7.0), 3.0), rgb(WHITE));
    canvas
}

fn hud() -> Canvas {
    let mut canvas = Canvas::centered(252.0, 108.0);
    let plaque = Shape::rounded_rect((0.0, 0.0), (246.0, 102.0), 22.0);
    canvas.fill(&plaque, rgba(INK, 0.85));
    canvas.stroke(&plaque, rgb(INK), 3.0);
    let trim = Shape::rounded_rect((0.0, 0.0), (236.0, 92.0), 18.0);
    canvas.stroke(&trim, rgba(GOLD, 0.72), 1.8);
    canvas
}
