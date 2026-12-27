use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, HOOD, HOOD_DARK, INK, SCARF, SKIN, STEEL, WHITE, rgb, rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outfit {
    pub cloth: u32,
    pub trim: u32,
    pub scarf: u32,
}

impl Outfit {
    pub const HERO: Self = Self {
        cloth: HOOD,
        trim: HOOD_DARK,
        scarf: SCARF,
    };
    pub const COURIER: Self = Self {
        cloth: 0x4a5578,
        trim: 0x262b45,
        scarf: GOLD,
    };
    pub const SUZU: Self = Self {
        cloth: 0x2fb3a6,
        trim: 0x14606b,
        scarf: GOLD,
    };
}

#[derive(Debug)]
pub struct NinjaArt {
    pub head: Canvas,
    pub eyes_open: Canvas,
    pub eyes_blink: Canvas,
    pub eyes_fierce: Canvas,
    pub eyes_hurt: Canvas,
    pub body: Canvas,
    pub hand: Canvas,
    pub foot: Canvas,
    pub sword: Canvas,
    pub scarf_link: Canvas,
    pub scarf_shadow: Canvas,
}

impl NinjaArt {
    pub fn paint(outfit: Outfit) -> Self {
        Self {
            head: head(outfit),
            eyes_open: eyes(open_eye),
            eyes_blink: eyes(closed_eye),
            eyes_fierce: eyes(fierce_eye),
            eyes_hurt: eyes_hurt(),
            body: body(outfit),
            hand: hand(outfit),
            foot: foot(outfit),
            sword: sword(),
            scarf_link: disc(outfit.scarf),
            scarf_shadow: disc(INK),
        }
    }
}

fn head(outfit: Outfit) -> Canvas {
    let mut canvas = Canvas::centered(110.0, 96.0);
    headband_tails(&mut canvas, outfit);
    let hood = Shape::blob(&[
        (-31.0, 6.0),
        (-31.0, -14.0),
        (-24.0, -29.0),
        (-27.0, -41.0),
        (-10.0, -35.0),
        (12.0, -32.0),
        (29.0, -17.0),
        (33.0, 5.0),
        (24.0, 23.0),
        (0.0, 29.0),
        (-22.0, 23.0),
    ]);
    canvas.toon_with(&hood, outfit.cloth, |clip| {
        clip.shine((-8.0, -25.0), (11.0, 4.5));
        let face = Shape::blob(&[
            (-6.0, 1.0),
            (2.0, -9.0),
            (18.0, -11.0),
            (36.0, -8.0),
            (37.0, 11.0),
            (18.0, 14.0),
            (0.0, 12.0),
        ]);
        clip.fill(&face, rgb(SKIN));
        clip.stroke(&face, rgb(INK), 2.8);
        let band = Shape::curve(&[(-34.0, -8.0), (-10.0, -14.0), (14.0, -17.0), (36.0, -13.0)]);
        clip.stroke(&band, rgb(INK), 15.0);
        clip.stroke(&band, rgb(outfit.trim), 9.5);
    });
    headband_plate(&mut canvas);
    canvas
}

fn headband_tails(canvas: &mut Canvas, outfit: Outfit) {
    let long_tail = Shape::blob(&[(-28.0, -9.0), (-42.0, -14.0), (-52.0, -8.0), (-41.0, -4.0)]);
    let short_tail = Shape::blob(&[(-28.0, -5.0), (-40.0, 0.0), (-46.0, 9.0), (-33.0, 5.0)]);
    canvas.toon(&short_tail, outfit.trim);
    canvas.toon(&long_tail, outfit.trim);
}

fn headband_plate(canvas: &mut Canvas) {
    canvas.at((17.0, -17.0), 3.0, |canvas| {
        let plate = Shape::rounded_rect((0.0, 0.0), (28.0, 15.0), 4.0);
        canvas.toon_with(&plate, STEEL, |clip| {
            let gleam = Shape::polygon(&[(-9.0, 9.0), (-3.0, -9.0), (1.0, -9.0), (-5.0, 9.0)]);
            clip.fill(&gleam, rgba(WHITE, 0.9));
        });
        let swirl = Shape::curve(&[
            (5.0, 1.5),
            (3.0, 0.0),
            (5.0, -2.5),
            (8.0, 0.0),
            (5.0, 4.0),
            (0.5, 1.0),
        ]);
        canvas.stroke(&swirl, rgb(INK), 1.8);
    });
}

fn eyes(draw_eye: fn(&mut Canvas, (f32, f32))) -> Canvas {
    let mut canvas = Canvas::centered(44.0, 32.0);
    draw_eye(&mut canvas, (-7.5, 0.0));
    draw_eye(&mut canvas, (7.5, 0.0));
    canvas
}

fn open_eye(canvas: &mut Canvas, center: (f32, f32)) {
    let white = Shape::ellipse(center, (5.8, 8.6));
    canvas.fill(&white, rgb(WHITE));
    canvas.stroke(&white, rgb(INK), 2.4);
    canvas.fill(
        &Shape::ellipse((center.0 + 1.6, center.1 + 0.6), (3.2, 5.0)),
        rgb(INK),
    );
    canvas.fill(
        &Shape::circle((center.0 + 2.6, center.1 - 1.8), 1.4),
        rgb(WHITE),
    );
}

fn closed_eye(canvas: &mut Canvas, (x, y): (f32, f32)) {
    let lid = Shape::curve(&[(x - 5.0, y + 2.0), (x, y - 2.0), (x + 5.0, y + 2.0)]);
    canvas.stroke(&lid, rgb(INK), 3.0);
}

fn fierce_eye(canvas: &mut Canvas, center: (f32, f32)) {
    open_eye(canvas, center);
    let inward = -center.0.signum();
    let brow = Shape::polygon(&[
        (center.0 - inward * 9.0, center.1 - 11.0),
        (center.0 + inward * 7.0, center.1 - 4.5),
        (center.0 + inward * 7.0, center.1 - 10.0),
        (center.0 - inward * 7.0, center.1 - 14.0),
    ]);
    canvas.fill(&brow, rgb(INK));
}

fn eyes_hurt() -> Canvas {
    let mut canvas = Canvas::centered(44.0, 32.0);
    for side in [-1.0, 1.0] {
        let squeeze = Shape::curve(&[(side * 13.0, -6.0), (side * 3.5, 0.0), (side * 13.0, 6.0)]);
        canvas.stroke(&squeeze, rgb(INK), 3.2);
    }
    canvas
}

fn body(outfit: Outfit) -> Canvas {
    let mut canvas = Canvas::centered(48.0, 46.0);
    let torso = Shape::blob(&[
        (-13.0, -14.0),
        (12.0, -14.0),
        (16.0, 4.0),
        (12.0, 16.0),
        (-12.0, 16.0),
        (-16.0, 4.0),
    ]);
    canvas.toon_with(&torso, outfit.cloth, |clip| {
        let lapel = Shape::curve(&[(-2.0, -18.0), (8.0, -4.0), (15.0, 6.0)]);
        clip.stroke(&lapel, rgb(outfit.trim), 5.0);
        let belt = Shape::curve(&[(-18.0, 7.0), (0.0, 9.5), (18.0, 7.0)]);
        clip.stroke(&belt, rgb(INK), 9.5);
        clip.stroke(&belt, rgb(GOLD), 5.0);
    });
    canvas
}

fn hand(outfit: Outfit) -> Canvas {
    let mut canvas = Canvas::centered(24.0, 24.0);
    canvas.toon_with(&Shape::circle((0.0, 0.0), 8.2), SKIN, |clip| {
        let cuff = Shape::curve(&[(-9.0, -8.0), (-6.0, 0.0), (-9.0, 8.0)]);
        clip.stroke(&cuff, rgb(outfit.trim), 7.0);
    });
    canvas
}

fn foot(outfit: Outfit) -> Canvas {
    let mut canvas = Canvas::centered(34.0, 24.0);
    let boot = Shape::blob(&[
        (-10.0, -7.0),
        (0.0, -7.0),
        (12.0, 0.0),
        (12.0, 7.0),
        (-10.0, 7.0),
        (-12.0, 0.0),
    ]);
    canvas.toon_with(&boot, outfit.trim, |clip| {
        let sole = Shape::curve(&[(-14.0, 7.0), (14.0, 7.0)]);
        clip.stroke(&sole, rgb(STEEL), 4.0);
    });
    canvas
}

fn sword() -> Canvas {
    let mut canvas = Canvas::centered(104.0, 28.0);
    let blade = Shape::blob(&[
        (-22.0, -5.0),
        (10.0, -6.5),
        (36.0, -8.0),
        (48.0, -9.0),
        (38.0, 3.0),
        (10.0, 6.0),
        (-22.0, 5.0),
    ]);
    canvas.toon_with(&blade, STEEL, |clip| {
        let edge = Shape::curve(&[(-22.0, 3.5), (12.0, 4.5), (46.0, -6.0)]);
        clip.stroke(&edge, rgb(WHITE), 3.0);
    });
    let grip = Shape::rounded_rect((-35.0, 0.0), (26.0, 8.5), 3.5);
    canvas.toon_with(&grip, SCARF, |clip| {
        for x in [-43.0, -36.0, -29.0] {
            let wrap = Shape::curve(&[(x, -6.0), (x + 5.0, 6.0)]);
            clip.stroke(&wrap, rgb(INK), 2.0);
        }
    });
    canvas.toon(&Shape::rounded_rect((-22.0, 0.0), (6.0, 19.0), 2.5), GOLD);
    canvas
}

fn disc(hex: u32) -> Canvas {
    let mut canvas = Canvas::centered(20.0, 20.0);
    canvas.fill(&Shape::circle((0.0, 0.0), 8.0), rgb(hex));
    canvas
}
