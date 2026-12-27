use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, INK, SCARF, WHITE, mix, rgb, rgba};
use super::scenery::{SCENERY_HEIGHT, SCENERY_WIDTH, SceneryArt, layer, wrapped};

const COPPER: u32 = 0xe08a4e;
const IRON: u32 = 0x58506e;
const DARK_IRON: u32 = 0x3b3452;
const EMBER: u32 = 0xff8a3c;
const RICE: u32 = 0xfff6e4;

#[derive(Debug)]
pub struct KeepArt {
    pub kettle: Canvas,
    pub kettle_lid: Canvas,
    pub kettle_foot: Canvas,
    pub hot_rice: Canvas,
    pub vent: Canvas,
    pub steam_jet: Canvas,
    pub gauge: Canvas,
    pub gear: Canvas,
    pub barrel: Canvas,
    pub belt: Canvas,
    pub shogun_body: Canvas,
    pub shogun_helmet: Canvas,
    pub shogun_angry: Canvas,
    pub shogun_tired: Canvas,
    pub shogun_happy: Canvas,
    pub gauntlet: Canvas,
}

impl KeepArt {
    pub fn paint() -> Self {
        Self {
            kettle: kettle(),
            kettle_lid: kettle_lid(),
            kettle_foot: kettle_foot(),
            hot_rice: hot_rice(),
            vent: vent(),
            steam_jet: steam_jet(),
            gauge: gauge(),
            gear: gear(),
            barrel: barrel(),
            belt: belt(),
            shogun_body: shogun_body(),
            shogun_helmet: shogun_helmet(),
            shogun_angry: shogun_face(Mood::Angry),
            shogun_tired: shogun_face(Mood::Tired),
            shogun_happy: shogun_face(Mood::Happy),
            gauntlet: gauntlet(),
        }
    }
}

impl SceneryArt {
    pub fn steam_keep() -> Self {
        Self {
            sky: furnace_glow(),
            mountains: machinery(),
            hills: cauldrons(),
            grove: pipework(),
            foreground: valves(),
        }
    }
}

fn kettle() -> Canvas {
    let mut canvas = Canvas::centered(130.0, 96.0);
    let handle = Shape::curve(&[(-28.0, 18.0), (-54.0, 14.0), (-54.0, -18.0), (-28.0, -20.0)]);
    canvas.stroke(&handle, rgb(INK), 15.0);
    canvas.stroke(&handle, rgb(DARK_IRON), 9.0);
    let spout = Shape::polygon(&[(26.0, 6.0), (54.0, -26.0), (62.0, -18.0), (32.0, 26.0)]);
    canvas.toon(&spout, COPPER);
    let belly = Shape::blob(&[
        (-24.0, -32.0),
        (24.0, -32.0),
        (39.0, 6.0),
        (28.0, 36.0),
        (-28.0, 36.0),
        (-39.0, 6.0),
    ]);
    canvas.toon_with(&belly, COPPER, |clip| {
        clip.shine((-20.0, -10.0), (7.0, 15.0));
        clip.stroke(
            &Shape::curve(&[(-44.0, 25.0), (0.0, 31.0), (44.0, 25.0)]),
            rgb(GOLD),
            6.0,
        );
    });
    for (x, tilt) in [(-1.0, 1.0), (21.0, -1.0)] {
        canvas.toon(&Shape::ellipse((x, -4.0), (9.5, 10.5)), WHITE);
        canvas.fill(&Shape::circle((x + 2.5, -2.0), 4.2), rgb(INK));
        let brow = Shape::curve(&[
            (x - 10.0, -15.0 - tilt * 3.0),
            (x + 10.0, -15.0 + tilt * 3.0),
        ]);
        canvas.stroke(&brow, rgb(INK), 5.0);
    }
    canvas
}

fn kettle_lid() -> Canvas {
    let mut canvas = Canvas::centered(80.0, 44.0);
    let dome = Shape::blob(&[
        (-29.0, 12.0),
        (-20.0, -4.0),
        (0.0, -10.0),
        (20.0, -4.0),
        (29.0, 12.0),
    ]);
    canvas.toon(&dome, COPPER);
    canvas.toon(&Shape::circle((0.0, -12.0), 6.0), GOLD);
    canvas
}

fn kettle_foot() -> Canvas {
    let mut canvas = Canvas::centered(36.0, 24.0);
    canvas.toon(
        &Shape::rounded_rect((0.0, 0.0), (24.0, 13.0), 5.0),
        DARK_IRON,
    );
    canvas
}

fn hot_rice() -> Canvas {
    let mut canvas = Canvas::centered(78.0, 78.0);
    canvas.glow((0.0, 0.0), 38.0, EMBER, 0.85);
    let ball = Shape::circle((0.0, 0.0), 19.0);
    canvas.toon_with(&ball, 0xff7a3a, |clip| {
        for (x, y) in [
            (-7.0, -8.0),
            (6.0, -5.0),
            (-3.0, 5.0),
            (9.0, 8.0),
            (-12.0, 2.0),
        ] {
            clip.fill(&Shape::ellipse((x, y), (5.0, 3.0)), rgb(0xffe08a));
        }
    });
    canvas
}

fn vent() -> Canvas {
    let mut canvas = Canvas::centered(100.0, 40.0);
    canvas.toon(&Shape::rounded_rect((0.0, 4.0), (74.0, 20.0), 5.0), COPPER);
    for x in [-22.0, 0.0, 22.0] {
        canvas.fill(&Shape::rounded_rect((x, 0.0), (12.0, 7.0), 3.0), rgb(INK));
    }
    canvas
}

fn steam_jet() -> Canvas {
    let mut canvas = Canvas::centered(170.0, 260.0);
    for (reach, tint, alpha) in [(1.0, EMBER, 0.55), (0.8, 0xffd9b0, 0.8), (0.5, WHITE, 0.95)] {
        for (x, y, radius) in [
            (0.0, 104.0, 19.0),
            (-7.0, 70.0, 27.0),
            (9.0, 32.0, 34.0),
            (-11.0, -8.0, 40.0),
            (10.0, -50.0, 44.0),
            (-6.0, -78.0, 40.0),
        ] {
            canvas.fill(&Shape::circle((x, y), radius * reach), rgba(tint, alpha));
        }
    }
    canvas
}

fn gauge() -> Canvas {
    let mut canvas = Canvas::centered(90.0, 130.0);
    canvas.toon(&Shape::rounded_rect((0.0, 32.0), (15.0, 58.0), 3.0), COPPER);
    canvas.toon(&Shape::circle((0.0, -20.0), 33.0), COPPER);
    canvas.toon(&Shape::circle((0.0, -20.0), 24.0), RICE);
    canvas.stroke(
        &Shape::curve(&[(0.0, -20.0), (14.0, -34.0)]),
        rgb(SCARF),
        5.0,
    );
    canvas.fill(&Shape::circle((0.0, -20.0), 4.5), rgb(INK));
    canvas
}

fn gear() -> Canvas {
    let mut canvas = Canvas::centered(150.0, 150.0);
    toothed_wheel(&mut canvas, 50.0, IRON);
    canvas.toon(&Shape::circle((0.0, 0.0), 48.0), IRON);
    canvas.toon(&Shape::circle((0.0, 0.0), 18.0), COPPER);
    canvas
}

fn toothed_wheel(canvas: &mut Canvas, radius: f32, tint: u32) {
    for tooth in 0..10 {
        canvas.at((0.0, 0.0), tooth as f32 * 36.0, |canvas| {
            canvas.toon(
                &Shape::rounded_rect((0.0, -radius), (radius * 0.36, radius * 0.44), 4.0),
                tint,
            );
        });
    }
}

fn barrel() -> Canvas {
    let mut canvas = Canvas::centered(90.0, 110.0);
    let staves = Shape::blob(&[
        (-25.0, -42.0),
        (25.0, -42.0),
        (34.0, 0.0),
        (25.0, 42.0),
        (-25.0, 42.0),
        (-34.0, 0.0),
    ]);
    canvas.toon_with(&staves, 0xb8744f, |clip| {
        for y in [-24.0, 24.0] {
            clip.stroke(
                &Shape::curve(&[(-40.0, y), (0.0, y + 5.0), (40.0, y)]),
                rgb(DARK_IRON),
                7.0,
            );
        }
    });
    canvas.toon(&Shape::circle((0.0, 0.0), 13.0), RICE);
    canvas
}

fn belt() -> Canvas {
    let mut canvas = Canvas::centered(100.0, 34.0);
    canvas.fill(
        &Shape::rounded_rect((0.0, 0.0), (104.0, 22.0), 0.0),
        rgb(INK),
    );
    canvas.fill(
        &Shape::rounded_rect((0.0, 0.0), (104.0, 15.0), 0.0),
        rgb(DARK_IRON),
    );
    for x in [-25.0, 25.0] {
        let arrow = Shape::polygon(&[
            (x + 8.0, -6.0),
            (x + 14.0, -6.0),
            (x + 3.0, 0.0),
            (x + 14.0, 6.0),
            (x + 8.0, 6.0),
            (x - 4.0, 0.0),
        ]);
        canvas.fill(&arrow, rgb(GOLD));
    }
    canvas
}

fn shogun_body() -> Canvas {
    let mut canvas = Canvas::centered(380.0, 340.0);
    for side in [-1.0, 1.0] {
        canvas.toon(
            &Shape::rounded_rect((side * 82.0, 142.0), (68.0, 34.0), 10.0),
            DARK_IRON,
        );
        canvas.toon(
            &Shape::rounded_rect((side * 148.0, -20.0), (44.0, 70.0), 18.0),
            COPPER,
        );
    }
    let pot = Shape::blob(&[
        (-126.0, -112.0),
        (0.0, -120.0),
        (126.0, -112.0),
        (150.0, 10.0),
        (112.0, 134.0),
        (0.0, 144.0),
        (-112.0, 134.0),
        (-150.0, 10.0),
    ]);
    canvas.toon_with(&pot, 0x7b3b52, |clip| {
        clip.shine((-104.0, -30.0), (16.0, 48.0));
        for y in [84.0, 112.0] {
            clip.stroke(
                &Shape::curve(&[(-160.0, y), (0.0, y + 14.0), (160.0, y)]),
                rgb(GOLD),
                9.0,
            );
        }
    });
    canvas.toon(
        &Shape::rounded_rect((0.0, -22.0), (218.0, 124.0), 40.0),
        0x2a1b3d,
    );
    for x in [-132.0, -44.0, 44.0, 132.0] {
        canvas.toon(&Shape::circle((x, -104.0), 8.0), GOLD);
    }
    canvas
}

fn shogun_helmet() -> Canvas {
    let mut canvas = Canvas::centered(400.0, 240.0);
    for side in [-1.0, 1.0] {
        let horn = Shape::blob(&[
            (side * 26.0, 12.0),
            (side * 92.0, -28.0),
            (side * 104.0, -100.0),
            (side * 128.0, -26.0),
            (side * 66.0, 40.0),
        ]);
        canvas.toon(&horn, GOLD);
    }
    let dome = Shape::blob(&[
        (-150.0, 84.0),
        (-116.0, 24.0),
        (-50.0, -18.0),
        (50.0, -18.0),
        (116.0, 24.0),
        (150.0, 84.0),
        (0.0, 70.0),
    ]);
    canvas.toon_with(&dome, IRON, |clip| {
        for x in [-72.0, 0.0, 72.0] {
            let rib = Shape::curve(&[(x * 0.5, -30.0), (x * 1.3, 90.0)]);
            clip.stroke(&rib, rgba(INK, 0.35), 5.0);
        }
        clip.shine((-70.0, 24.0), (26.0, 11.0));
    });
    canvas.toon(&Shape::circle((0.0, 14.0), 24.0), SCARF);
    canvas.toon(&Shape::circle((0.0, -26.0), 13.0), GOLD);
    canvas
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mood {
    Angry,
    Tired,
    Happy,
}

fn shogun_face(mood: Mood) -> Canvas {
    let mut canvas = Canvas::centered(220.0, 130.0);
    let glow = if mood == Mood::Angry { EMBER } else { 0xffe08a };
    for side in [-1.0, 1.0] {
        let x = side * 50.0;
        match mood {
            Mood::Angry => {
                let eye = Shape::polygon(&[
                    (x - side * 30.0, 4.0),
                    (x + side * 32.0, -30.0),
                    (x + side * 26.0, 10.0),
                    (x - side * 8.0, 16.0),
                ]);
                canvas.fill(&eye, rgb(glow));
                canvas.fill(&Shape::circle((x + side * 6.0, -4.0), 7.0), rgb(0x2a1b3d));
            }
            Mood::Tired => {
                for tilt in [-1.0, 1.0] {
                    let stroke = Shape::curve(&[
                        (x - 18.0, -8.0 - tilt * 14.0),
                        (x + 18.0, -8.0 + tilt * 14.0),
                    ]);
                    canvas.stroke(&stroke, rgb(glow), 8.0);
                }
            }
            Mood::Happy => {
                let arc = Shape::curve(&[(x - 24.0, 4.0), (x, -22.0), (x + 24.0, 4.0)]);
                canvas.stroke(&arc, rgb(glow), 9.0);
            }
        }
    }
    let mouth = match mood {
        Mood::Angry => vec![
            (-34.0, 44.0),
            (-17.0, 30.0),
            (0.0, 44.0),
            (17.0, 30.0),
            (34.0, 44.0),
        ],
        Mood::Tired => vec![(-22.0, 40.0), (0.0, 30.0), (22.0, 40.0)],
        Mood::Happy => vec![(-34.0, 26.0), (0.0, 48.0), (34.0, 26.0)],
    };
    canvas.stroke(&Shape::curve(&mouth), rgb(glow), 8.0);
    canvas
}

fn gauntlet() -> Canvas {
    let mut canvas = Canvas::centered(180.0, 180.0);
    canvas.toon(
        &Shape::rounded_rect((0.0, -48.0), (74.0, 46.0), 10.0),
        COPPER,
    );
    let fist = Shape::rounded_rect((0.0, 14.0), (124.0, 94.0), 30.0);
    canvas.toon_with(&fist, IRON, |clip| {
        clip.shine((-34.0, -8.0), (18.0, 9.0));
        for x in [-30.0, 0.0, 30.0] {
            clip.stroke(&Shape::curve(&[(x, 20.0), (x, 70.0)]), rgba(INK, 0.45), 5.0);
        }
    });
    for x in [-44.0, -15.0, 15.0, 44.0] {
        let spike = Shape::polygon(&[(x - 10.0, 56.0), (x, 80.0), (x + 10.0, 56.0)]);
        canvas.toon(&spike, WHITE);
    }
    canvas
}

fn furnace_glow() -> Canvas {
    let mut canvas = layer();
    let whole = Shape::polygon(&[
        (0.0, 0.0),
        (SCENERY_WIDTH, 0.0),
        (SCENERY_WIDTH, SCENERY_HEIGHT),
        (0.0, SCENERY_HEIGHT),
    ]);
    canvas.fill_vertical(&whole, (0.0, rgb(0x4a1f45)), (640.0, rgb(0xf0805a)));
    for x in [300.0, 860.0, 1400.0] {
        canvas.glow((x, 560.0), 300.0, 0xffc56b, 0.55);
    }
    for column in 0..8 {
        let x = (column as f32 + 0.5) * SCENERY_WIDTH / 8.0;
        let window = Shape::rounded_rect((x, 200.0), (76.0, 210.0), 38.0);
        canvas.fill(&window, rgba(0xffb070, 0.35));
        canvas.stroke(
            &Shape::curve(&[(x, 95.0), (x, 305.0)]),
            rgba(0x4a1f45, 0.7),
            6.0,
        );
        canvas.stroke(
            &Shape::curve(&[(x - 38.0, 200.0), (x + 38.0, 200.0)]),
            rgba(0x4a1f45, 0.7),
            6.0,
        );
    }
    canvas
}

fn machinery() -> Canvas {
    let mut canvas = layer();
    for (x, y, radius) in [
        (180.0, 420.0, 130.0),
        (390.0, 520.0, 86.0),
        (820.0, 380.0, 170.0),
        (1080.0, 500.0, 100.0),
        (1420.0, 430.0, 140.0),
    ] {
        wrapped(&mut canvas, x, y, |canvas| {
            let tint = rgb(0x9a4a5c);
            for tooth in 0..12 {
                canvas.at((0.0, 0.0), tooth as f32 * 30.0, |canvas| {
                    canvas.fill(
                        &Shape::rounded_rect((0.0, -radius), (radius * 0.26, radius * 0.34), 5.0),
                        tint,
                    );
                });
            }
            canvas.fill(&Shape::circle((0.0, 0.0), radius), tint);
            canvas.fill(&Shape::circle((0.0, 0.0), radius * 0.62), rgb(0xb85e62));
            canvas.fill(&Shape::circle((0.0, 0.0), radius * 0.2), tint);
        });
    }
    canvas
}

fn cauldrons() -> Canvas {
    let mut canvas = layer();
    let shade = 0x74384f;
    canvas.fill(
        &Shape::polygon(&[
            (0.0, 590.0),
            (SCENERY_WIDTH, 590.0),
            (SCENERY_WIDTH, SCENERY_HEIGHT),
            (0.0, SCENERY_HEIGHT),
        ]),
        rgb(shade),
    );
    for (x, size) in [(230.0, 1.2), (640.0, 0.85), (1010.0, 1.35), (1400.0, 0.95)] {
        wrapped(&mut canvas, x, 590.0, |canvas| {
            canvas.enlarged(size, |canvas| cauldron(canvas, shade));
        });
    }
    canvas
}

fn cauldron(canvas: &mut Canvas, shade: u32) {
    for (x, y, radius) in [
        (-30.0, -196.0, 26.0),
        (12.0, -222.0, 34.0),
        (46.0, -190.0, 22.0),
    ] {
        canvas.fill(&Shape::circle((x, y), radius), rgba(0xffd9b0, 0.35));
    }
    let belly = Shape::blob(&[
        (-100.0, -140.0),
        (100.0, -140.0),
        (122.0, -60.0),
        (70.0, 14.0),
        (-70.0, 14.0),
        (-122.0, -60.0),
    ]);
    canvas.fill(&belly, rgb(shade));
    canvas.fill(
        &Shape::rounded_rect((0.0, -146.0), (232.0, 22.0), 10.0),
        rgb(mix(shade, INK, 0.3)),
    );
    canvas.fill(&Shape::ellipse((0.0, -154.0), (98.0, 9.0)), rgb(0xffb45c));
}

fn pipework() -> Canvas {
    let mut canvas = layer();
    let mut rng = SmallRng::seed_from_u64(77);
    let tint = 0x54284a;
    for y in [70.0, 128.0] {
        let run = Shape::curve(&[(-20.0, y), (SCENERY_WIDTH + 20.0, y)]);
        canvas.stroke(&run, rgb(tint), 30.0);
        canvas.stroke(&run, rgba(0xff9a5c, 0.35), 6.0);
    }
    for pipe in 0..7 {
        let x = (pipe as f32 + 0.5) * SCENERY_WIDTH / 7.0 + rng.random_range(-40.0..40.0);
        let width = rng.random_range(24.0..44.0);
        let bend = rng.random_range(380.0..560.0);
        wrapped(&mut canvas, x, 0.0, |canvas| {
            let drop = Shape::curve(&[(0.0, 70.0), (0.0, bend)]);
            canvas.stroke(&drop, rgb(tint), width);
            canvas.stroke(
                &Shape::curve(&[(-width * 0.25, 80.0), (-width * 0.25, bend)]),
                rgba(0xff9a5c, 0.35),
                5.0,
            );
            for y in [170.0, bend] {
                canvas.fill(
                    &Shape::rounded_rect((0.0, y), (width + 18.0, 20.0), 5.0),
                    rgb(mix(tint, INK, 0.35)),
                );
            }
            canvas.fill(
                &Shape::ellipse((0.0, bend + 8.0), (width * 0.4, 6.0)),
                rgb(0xff9a5c),
            );
        });
    }
    canvas
}

fn valves() -> Canvas {
    let mut canvas = layer();
    for x in [240.0, 1080.0] {
        wrapped(&mut canvas, x, SCENERY_HEIGHT + 4.0, |canvas| {
            canvas.fill(
                &Shape::rounded_rect((0.0, -10.0), (220.0, 42.0), 18.0),
                rgb(0x2d1734),
            );
            canvas.fill(
                &Shape::rounded_rect((0.0, -46.0), (18.0, 50.0), 4.0),
                rgb(0x2d1734),
            );
            canvas.fill(&Shape::ellipse((0.0, -74.0), (44.0, 12.0)), rgb(0x2d1734));
        });
    }
    canvas
}
