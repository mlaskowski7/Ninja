use super::canvas::{Canvas, Shape};
use super::palette::{INK, SCARF, SKIN, WHITE, mix, rgb};

const HAIR: u32 = 0x4a3558;

pub fn auntie() -> Canvas {
    let mut canvas = Canvas::centered(110.0, 118.0);
    canvas.toon(&Shape::circle((-8.0, -38.0), 15.0), HAIR);
    for degrees in [-38.0, 30.0] {
        canvas.at((-8.0, -40.0), degrees, |canvas| {
            canvas.toon(&Shape::rounded_rect((0.0, 0.0), (52.0, 4.0), 2.0), SCARF);
        });
    }
    canvas.toon(&Shape::ellipse((-2.0, -4.0), (36.0, 32.0)), HAIR);
    let face = Shape::blob(&[
        (-20.0, -10.0),
        (2.0, -20.0),
        (26.0, -14.0),
        (33.0, 6.0),
        (22.0, 28.0),
        (0.0, 31.0),
        (-19.0, 18.0),
    ]);
    canvas.toon(&face, SKIN);
    draw_features(&mut canvas);
    canvas
}

fn draw_features(canvas: &mut Canvas) {
    for (x, tilt) in [(3.0, 1.0), (23.0, -1.0)] {
        let white = Shape::circle((x, 2.0), 7.0);
        canvas.fill(&white, rgb(WHITE));
        canvas.stroke(&white, rgb(INK), 2.6);
        canvas.fill(&Shape::circle((x + 1.5, 2.5), 2.8), rgb(INK));
        let brow = Shape::curve(&[
            (x - 8.0, -9.0 - tilt * 2.5),
            (x, -7.5),
            (x + 8.0, -9.0 + tilt * 2.5),
        ]);
        canvas.stroke(&brow, rgb(HAIR), 5.0);
        canvas.fill(
            &Shape::ellipse((x - tilt * 7.0, 13.0), (5.0, 3.0)),
            rgb(mix(SKIN, SCARF, 0.35)),
        );
    }
    let mouth = Shape::blob(&[
        (6.0, 17.0),
        (14.0, 14.0),
        (23.0, 17.0),
        (20.0, 26.0),
        (9.0, 26.0),
    ]);
    canvas.toon(&mouth, 0x8c2f4f);
}
