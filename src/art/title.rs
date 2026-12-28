use super::canvas::{Canvas, Shape};
use super::palette::{GOLD, HOOD_DARK, INK, SCARF, WHITE, rgb};

const N: &[(f32, f32)] = &[
    (-55., 59.),
    (-42., -61.),
    (-8., -61.),
    (15., -5.),
    (21., -61.),
    (55., -61.),
    (42., 59.),
    (9., 59.),
    (-15., 4.),
    (-21., 59.),
];
const I: &[(f32, f32)] = &[
    (-29., -61.),
    (41., -61.),
    (37., -32.),
    (22., -32.),
    (15., 30.),
    (31., 30.),
    (27., 59.),
    (-43., 59.),
    (-40., 30.),
    (-24., 30.),
    (-17., -32.),
    (-32., -32.),
];
const J: &[(f32, f32)] = &[
    (-26., -61.),
    (54., -61.),
    (51., -30.),
    (38., -30.),
    (30., 40.),
    (10., 60.),
    (-36., 60.),
    (-54., 39.),
    (-51., 5.),
    (-16., 5.),
    (-17., 25.),
    (-13., 29.),
    (-8., 29.),
    (-5., 25.),
    (1., -30.),
    (-29., -30.),
];
const A: &[(f32, f32)] = &[
    (-63., 59.),
    (-15., -61.),
    (30., -61.),
    (54., 59.),
    (15., 59.),
    (13., 40.),
    (-16., 40.),
    (-23., 59.),
];

pub fn title() -> Canvas {
    let mut canvas = Canvas::centered(840., 216.);
    scarf(&mut canvas);
    for (x, y, tilt, points) in [
        (-212., 0., -7., N),
        (-109., -9., -3., I),
        (-5., -15., 0., N),
        (104., -9., 4., J),
        (218., 0., 6., A),
    ] {
        canvas.at((x, y), tilt, |canvas| {
            let letter = Shape::polygon(points);
            canvas.at((3., 10.), 0., |canvas| {
                canvas.stroke(&letter, rgb(INK), 20.);
                canvas.fill(&letter, rgb(HOOD_DARK));
            });
            canvas.stroke(&letter, rgb(INK), 15.);
            canvas.fill_vertical(&letter, (-18., rgb(0xfff9d6)), (60., rgb(GOLD)));
            if points == A {
                let hole = Shape::polygon(&[(-9., 14.), (7., -28.), (11., 14.)]);
                canvas.fill(&hole, rgb(INK));
            }
        });
    }
    for (x, y) in [(-246., -54.), (29., -75.), (254., 36.)] {
        glint(&mut canvas, x, y);
    }
    canvas
}

fn scarf(canvas: &mut Canvas) {
    for (angle, length) in [(-12., 135.), (23., 105.)] {
        canvas.at((-244., -7.), angle, |canvas| {
            let tail = Shape::blob(&[
                (10., 7.),
                (-44., -3.),
                (-length, -12.),
                (-length * 0.6, 21.),
                (-16., 26.),
            ]);
            canvas.toon(&tail, SCARF);
            canvas.stroke(
                &Shape::curve(&[(-9., 9.), (-47., 6.), (-length * 0.7, 0.)]),
                rgb(0xb72d45),
                4.,
            );
        });
    }
}

fn glint(canvas: &mut Canvas, x: f32, y: f32) {
    canvas.at((x, y), 12., |canvas| {
        let star = Shape::polygon(&[
            (0., -17.),
            (4., -4.),
            (14., 0.),
            (4., 4.),
            (0., 17.),
            (-4., 4.),
            (-14., 0.),
            (-4., -4.),
        ]);
        canvas.stroke(&star, rgb(INK), 5.);
        canvas.fill(&star, rgb(WHITE));
    });
}

pub fn ribbon() -> Canvas {
    let mut canvas = Canvas::centered(660., 76.);
    for side in [-1., 1.] {
        let fold = Shape::polygon(&[
            (216. * side, -14.),
            (321. * side, -21.),
            (298. * side, 5.),
            (321. * side, 29.),
            (226. * side, 27.),
        ]);
        canvas.toon(&fold, 0xb72d45);
    }
    canvas.toon(&Shape::rounded_rect((0., 0.), (504., 54.), 12.), SCARF);
    canvas
}
