use super::auntie::auntie;
use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, HOOD_DARK, INK, SCARF, STEEL, WHITE, mix, rgb, rgba};

const STONE: u32 = 0xb9bccb;
const LEAF: u32 = 0x58a85c;
const TEA: u32 = 0x9ccc65;

#[derive(Debug)]
pub struct ScenicArt {
    pub stone_lantern: Canvas,
    pub boulder: Canvas,
    pub flowers: Canvas,
    pub bunting: Canvas,
    pub drum: Canvas,
    pub cushion: Canvas,
    pub teacup: Canvas,
    pub small_key: Canvas,
    pub wide_key: Canvas,
    pub south: Canvas,
    pub north: Canvas,
    pub west: Canvas,
    pub east: Canvas,
    pub pot: Canvas,
    pub chat_panel: Canvas,
    pub auntie: Canvas,
}

impl ScenicArt {
    pub fn paint() -> Self {
        Self {
            stone_lantern: stone_lantern(),
            boulder: boulder(),
            flowers: flowers(),
            bunting: bunting(),
            drum: drum(),
            cushion: cushion(),
            teacup: teacup(),
            small_key: key_cap(50.0),
            wide_key: key_cap(124.0),
            south: pad_button((0, 1)),
            north: pad_button((0, -1)),
            west: pad_button((-1, 0)),
            east: pad_button((1, 0)),
            pot: pot(),
            chat_panel: chat_panel(),
            auntie: auntie(),
        }
    }
}

fn stone_lantern() -> Canvas {
    let mut canvas = Canvas::centered(90.0, 120.0);
    canvas.toon(&Shape::rounded_rect((0.0, 48.0), (52.0, 14.0), 4.0), STONE);
    canvas.toon(&Shape::rounded_rect((0.0, 22.0), (18.0, 42.0), 3.0), STONE);
    canvas.toon(&Shape::rounded_rect((0.0, -14.0), (40.0, 32.0), 4.0), STONE);
    canvas.toon(
        &Shape::rounded_rect((0.0, -14.0), (20.0, 18.0), 3.0),
        0xffd873,
    );
    let roof = Shape::blob(&[
        (-38.0, -28.0),
        (-18.0, -44.0),
        (0.0, -56.0),
        (18.0, -44.0),
        (38.0, -28.0),
        (0.0, -32.0),
    ]);
    canvas.toon(&roof, STONE);
    canvas
}

fn boulder() -> Canvas {
    let mut canvas = Canvas::centered(110.0, 72.0);
    let rock = Shape::blob(&[
        (-46.0, 30.0),
        (-40.0, 0.0),
        (-10.0, -28.0),
        (24.0, -18.0),
        (46.0, 8.0),
        (44.0, 30.0),
    ]);
    canvas.toon_with(&rock, STONE, |clip| {
        let moss = Shape::blob(&[
            (-34.0, -14.0),
            (-8.0, -34.0),
            (30.0, -22.0),
            (10.0, -12.0),
            (-8.0, -16.0),
        ]);
        clip.fill(&moss, rgb(LEAF));
    });
    canvas
}

fn flowers() -> Canvas {
    let mut canvas = Canvas::centered(100.0, 64.0);
    for (x, height, petals) in [
        (-28.0, 30.0, 0xff8fb0),
        (0.0, 44.0, 0xfff1a8),
        (26.0, 34.0, 0xb79bff),
    ] {
        let stem = Shape::curve(&[(x * 0.7, 30.0), (x * 0.9, 12.0), (x, 28.0 - height)]);
        canvas.stroke(&stem, rgb(LEAF), 4.0);
        canvas.at((x, 24.0 - height), 0.0, |canvas| {
            for step in 0..5 {
                canvas.at((0.0, 0.0), step as f32 * 72.0, |canvas| {
                    canvas.toon(&Shape::ellipse((0.0, -7.0), (5.0, 6.5)), petals);
                });
            }
            canvas.fill(&Shape::circle((0.0, 0.0), 4.0), rgb(GOLD));
        });
    }
    canvas
}

fn bunting() -> Canvas {
    let mut canvas = Canvas::centered(320.0, 190.0);
    for x in [-145.0, 145.0] {
        canvas.toon(
            &Shape::rounded_rect((x, 12.0), (10.0, 160.0), 4.0),
            0xc98350,
        );
    }
    let rope = Shape::curve(&[(-145.0, -62.0), (0.0, -34.0), (145.0, -62.0)]);
    canvas.stroke(&rope, rgb(INK), 3.0);
    for (x, y, paper) in [
        (-92.0, -26.0, SCARF),
        (-32.0, -14.0, GOLD),
        (32.0, -14.0, SCARF),
        (92.0, -26.0, GOLD),
    ] {
        canvas.toon_with(&Shape::ellipse((x, y), (17.0, 20.0)), paper, |clip| {
            clip.shine((x - 5.0, y - 8.0), (5.0, 7.0));
        });
        canvas.toon(
            &Shape::rounded_rect((x, y - 20.0), (16.0, 6.0), 2.0),
            HOOD_DARK,
        );
    }
    canvas
}

fn drum() -> Canvas {
    let mut canvas = Canvas::centered(120.0, 70.0);
    let barrel = Shape::blob(&[
        (-44.0, -16.0),
        (0.0, -12.0),
        (44.0, -16.0),
        (50.0, 6.0),
        (42.0, 28.0),
        (0.0, 31.0),
        (-42.0, 28.0),
        (-50.0, 6.0),
    ]);
    canvas.toon(&barrel, SCARF);
    for x in [-34.0, -12.0, 12.0, 34.0] {
        canvas.fill(&Shape::circle((x, 0.0), 3.5), rgb(GOLD));
    }
    canvas.toon(&Shape::ellipse((0.0, -18.0), (47.0, 11.0)), 0xfff4e0);
    canvas
}

fn cushion() -> Canvas {
    let mut canvas = Canvas::centered(130.0, 44.0);
    let pillow = Shape::blob(&[
        (-56.0, -4.0),
        (0.0, -14.0),
        (56.0, -4.0),
        (54.0, 13.0),
        (0.0, 16.0),
        (-54.0, 13.0),
    ]);
    canvas.toon(&pillow, SCARF);
    canvas.fill(&Shape::ellipse((0.0, -5.0), (34.0, 5.0)), rgba(WHITE, 0.25));
    canvas
}

fn teacup() -> Canvas {
    let mut canvas = Canvas::centered(40.0, 34.0);
    let cup = Shape::blob(&[
        (-13.0, -9.0),
        (13.0, -9.0),
        (11.0, 7.0),
        (5.0, 12.0),
        (-5.0, 12.0),
        (-11.0, 7.0),
    ]);
    canvas.toon(&cup, STEEL);
    canvas.toon(&Shape::ellipse((0.0, -9.0), (13.0, 4.0)), TEA);
    canvas
}

fn pad_button(active: (i8, i8)) -> Canvas {
    let mut pad = Canvas::centered(50.0, 50.0);
    pad.toon(&Shape::circle((0.0, 0.0), 22.0), HOOD_DARK);
    for (x, y) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let center = (f32::from(x) * 11.5, f32::from(y) * 11.5);
        if (x, y) == active {
            pad.fill(&Shape::circle(center, 8.0), rgb(GOLD));
            pad.fill(
                &Shape::circle((center.0 - 2.0, center.1 - 2.0), 2.4),
                rgb(WHITE),
            );
        } else {
            pad.stroke(&Shape::circle(center, 4.0), rgb(STEEL), 2.0);
        }
    }
    pad
}

fn key_cap(width: f32) -> Canvas {
    let mut canvas = Canvas::centered(width, 50.0);
    let base = Shape::rounded_rect((0.0, 3.0), (width - 6.0, 41.0), 10.0);
    canvas.toon(&base, mix(STONE, INK, 0.25));
    let top = Shape::rounded_rect((0.0, -3.0), (width - 8.0, 36.0), 9.0);
    canvas.toon(&top, 0xfffaf0);
    canvas
}

fn pot() -> Canvas {
    let mut canvas = Canvas::centered(190.0, 150.0);
    for x in [-48.0, 48.0] {
        canvas.toon(&Shape::rounded_rect((x, 56.0), (16.0, 26.0), 5.0), 0x4d4a63);
    }
    let belly = Shape::blob(&[
        (-70.0, -34.0),
        (0.0, -28.0),
        (70.0, -34.0),
        (82.0, 6.0),
        (58.0, 48.0),
        (0.0, 58.0),
        (-58.0, 48.0),
        (-82.0, 6.0),
    ]);
    canvas.toon_with(&belly, 0x5b5876, |clip| {
        clip.shine((-44.0, -4.0), (12.0, 22.0));
        let band = Shape::curve(&[(-90.0, 14.0), (0.0, 26.0), (90.0, 14.0)]);
        clip.stroke(&band, rgb(GOLD), 9.0);
    });
    canvas.toon(&Shape::ellipse((0.0, -36.0), (76.0, 18.0)), 0x4d4a63);
    canvas.toon(&Shape::ellipse((0.0, -37.0), (63.0, 12.0)), 0xffc766);
    for (x, y) in [(-26.0, -38.0), (8.0, -34.0), (34.0, -39.0)] {
        canvas.fill(&Shape::ellipse((x, y), (9.0, 4.5)), rgb(0xfff4e0));
        canvas.fill(&Shape::ellipse((x, y), (4.0, 2.0)), rgb(0xff8fb0));
    }
    canvas
}

fn chat_panel() -> Canvas {
    let mut canvas = Canvas::centered(660.0, 112.0);
    canvas.toon(
        &Shape::rounded_rect((0.0, 0.0), (644.0, 96.0), 24.0),
        0xfffaf0,
    );
    canvas
}
