use super::canvas::{Canvas, Shape};
use super::palette::{INK, WHITE, mix, rgb};

const GREEN: u32 = 0xa5d66b;
const BIB: u32 = 0xfff4e0;
const HAIR: u32 = 0xe9e4f5;
const MOUTH: u32 = 0x8c2f4f;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Villager {
    Grandpa,
    Granny,
    Kid,
    BigGramps,
}

impl Villager {
    pub const ALL: [Self; 4] = [Self::Grandpa, Self::Granny, Self::Kid, Self::BigGramps];

    pub fn magnification(self) -> f32 {
        match self {
            Self::Grandpa | Self::Granny | Self::Kid => 1.0,
            Self::BigGramps => 2.4,
        }
    }

    fn skin(self) -> u32 {
        match self {
            Self::Grandpa => GREEN,
            Self::Granny => mix(GREEN, 0x7fc8c0, 0.6),
            Self::Kid => mix(GREEN, 0xffe27a, 0.4),
            Self::BigGramps => mix(GREEN, 0x5fae7a, 0.55),
        }
    }

    fn robe(self) -> u32 {
        match self {
            Self::Grandpa => 0x5a7fb8,
            Self::Granny => 0xc56a9c,
            Self::Kid => 0xe08a3c,
            Self::BigGramps => 0xd6574a,
        }
    }
}

#[derive(Debug)]
pub struct HungryArt {
    pub head: Canvas,
    pub fed_head: Canvas,
    pub jaw: Canvas,
    pub body: Canvas,
    pub hand: Canvas,
    pub foot: Canvas,
}

impl HungryArt {
    pub fn paint(villager: Villager) -> Self {
        Self {
            head: head(villager, starving_eyes),
            fed_head: head(villager, blissful_eyes),
            jaw: jaw(villager),
            body: body(villager),
            hand: hand(villager),
            foot: foot(villager),
        }
    }
}

fn head(villager: Villager, draw_eyes: fn(&mut Canvas)) -> Canvas {
    let mut canvas = easel(villager, 104.0, 112.0);
    hair_behind(&mut canvas, villager);
    let skull = Shape::blob(&[
        (-27.0, 0.0),
        (-25.0, -22.0),
        (-4.0, -34.0),
        (20.0, -28.0),
        (30.0, -8.0),
        (30.0, 14.0),
        (6.0, 17.0),
        (-22.0, 15.0),
    ]);
    canvas.toon_with(&skull, villager.skin(), |clip| {
        clip.shine((-4.0, -26.0), (10.0, 4.0));
        let gum = Shape::curve(&[(0.0, 17.0), (16.0, 15.5), (34.0, 14.0)]);
        clip.stroke(&gum, rgb(MOUTH), 7.0);
    });
    for x in [10.0, 24.0] {
        canvas.toon(&Shape::rounded_rect((x, 16.0), (8.0, 9.0), 2.0), WHITE);
    }
    draw_eyes(&mut canvas);
    hair_in_front(&mut canvas, villager);
    canvas
}

fn starving_eyes(canvas: &mut Canvas) {
    for (center, radius) in [((4.0, -6.0), 10.5), ((23.0, -8.0), 7.8)] {
        let white = Shape::circle(center, radius);
        canvas.fill(&white, rgb(0xfffbd6));
        canvas.stroke(&white, rgb(INK), 2.8);
        canvas.fill(
            &Shape::circle((center.0 + 2.5, center.1 + 1.0), 2.6),
            rgb(INK),
        );
        let bag = Shape::curve(&[
            (center.0 - radius * 0.8, center.1 + radius + 1.0),
            (center.0, center.1 + radius + 3.5),
            (center.0 + radius * 0.8, center.1 + radius + 1.0),
        ]);
        canvas.stroke(&bag, rgb(mix(GREEN, INK, 0.5)), 2.0);
    }
}

fn blissful_eyes(canvas: &mut Canvas) {
    for x in [4.0, 23.0] {
        let lid = Shape::curve(&[(x - 7.0, -4.0), (x, -11.0), (x + 7.0, -4.0)]);
        canvas.stroke(&lid, rgb(INK), 3.2);
        canvas.fill(&Shape::ellipse((x, 4.0), (5.5, 3.0)), rgb(0xff9d8a));
    }
}

fn hair_behind(canvas: &mut Canvas, villager: Villager) {
    match villager {
        Villager::Grandpa | Villager::BigGramps => {
            canvas.toon(&Shape::circle((-26.0, -2.0), 8.0), HAIR);
            canvas.toon(&Shape::circle((-24.0, -12.0), 7.0), HAIR);
        }
        Villager::Granny => canvas.toon(&Shape::circle((-15.0, -36.0), 11.0), HAIR),
        Villager::Kid => {
            let tuft = Shape::blob(&[
                (-10.0, -26.0),
                (-16.0, -46.0),
                (-4.0, -38.0),
                (4.0, -48.0),
                (8.0, -28.0),
            ]);
            canvas.toon(&tuft, 0x3f3357);
        }
    }
}

fn hair_in_front(canvas: &mut Canvas, villager: Villager) {
    match villager {
        Villager::Grandpa => {
            let moustache = Shape::blob(&[
                (14.0, 5.0),
                (27.0, 7.0),
                (40.0, 15.0),
                (26.0, 13.0),
                (15.0, 11.0),
                (4.0, 14.0),
                (-8.0, 17.0),
                (3.0, 7.0),
            ]);
            canvas.toon(&moustache, HAIR);
        }
        Villager::Granny => {
            let fringe = Shape::blob(&[
                (-28.0, -4.0),
                (-26.0, -24.0),
                (-4.0, -36.0),
                (22.0, -30.0),
                (4.0, -24.0),
                (-14.0, -14.0),
            ]);
            canvas.toon(&fringe, HAIR);
        }
        Villager::Kid => {}
        Villager::BigGramps => {
            nightcap(canvas);
            eyebrows(canvas);
            walrus_moustache(canvas);
        }
    }
}

fn nightcap(canvas: &mut Canvas) {
    let cap = Shape::blob(&[
        (-27.0, -16.0),
        (-22.0, -34.0),
        (-2.0, -45.0),
        (-22.0, -47.0),
        (-40.0, -34.0),
        (-26.0, -46.0),
        (4.0, -49.0),
        (22.0, -32.0),
        (25.0, -24.0),
        (-2.0, -28.0),
    ]);
    canvas.toon(&cap, 0xffd873);
    canvas.toon(&Shape::circle((-41.0, -31.0), 6.0), HAIR);
}

fn eyebrows(canvas: &mut Canvas) {
    for (x, y) in [(3.0, -19.0), (24.0, -18.0)] {
        let brow = Shape::blob(&[
            (x - 9.0, y - 3.0),
            (x, y - 4.0),
            (x + 9.0, y + 1.0),
            (x, y + 3.0),
        ]);
        canvas.toon(&brow, HAIR);
    }
}

fn walrus_moustache(canvas: &mut Canvas) {
    let moustache = Shape::blob(&[
        (14.0, 3.0),
        (31.0, 5.0),
        (42.0, 20.0),
        (30.0, 17.0),
        (15.0, 12.0),
        (0.0, 18.0),
        (-14.0, 24.0),
        (-1.0, 6.0),
    ]);
    canvas.toon(&moustache, HAIR);
}

fn jaw(villager: Villager) -> Canvas {
    let mut canvas = easel(villager, 72.0, 36.0);
    let chin = Shape::blob(&[
        (-22.0, -6.0),
        (4.0, -4.0),
        (28.0, -7.0),
        (25.0, 8.0),
        (4.0, 13.0),
        (-16.0, 8.0),
    ]);
    canvas.toon(&chin, villager.skin());
    canvas.toon(&Shape::rounded_rect((15.0, -7.0), (8.0, 9.0), 2.0), WHITE);
    canvas
}

fn body(villager: Villager) -> Canvas {
    let mut canvas = easel(villager, 56.0, 56.0);
    let robe = Shape::blob(&[
        (-13.0, -18.0),
        (12.0, -18.0),
        (18.0, 6.0),
        (17.0, 20.0),
        (4.0, 16.0),
        (-6.0, 21.0),
        (-18.0, 18.0),
        (-17.0, 2.0),
    ]);
    canvas.toon(&robe, villager.robe());
    let bib = Shape::blob(&[
        (-5.0, -17.0),
        (13.0, -17.0),
        (16.0, -2.0),
        (6.0, 8.0),
        (-5.0, 0.0),
    ]);
    canvas.toon(&bib, BIB);
    let bowl = Shape::polygon(&[(0.0, -8.0), (12.0, -8.0), (9.0, -2.0), (3.0, -2.0)]);
    canvas.fill(&bowl, rgb(0xff4b3e));
    if villager == Villager::BigGramps {
        queue_ticket(&mut canvas);
    }
    canvas
}

fn queue_ticket(canvas: &mut Canvas) {
    canvas.at((-8.0, 5.0), -12.0, |canvas| {
        canvas.toon(&Shape::rounded_rect((0.0, 0.0), (13.0, 16.0), 2.0), WHITE);
        let one = Shape::polygon(&[
            (-2.5, -4.0),
            (1.5, -5.5),
            (1.5, 5.0),
            (-1.0, 5.0),
            (-1.0, -2.5),
        ]);
        canvas.fill(&one, rgb(INK));
    });
}

fn easel(villager: Villager, width: f32, height: f32) -> Canvas {
    Canvas::magnified(width, height, villager.magnification())
}

fn hand(villager: Villager) -> Canvas {
    let mut canvas = easel(villager, 32.0, 28.0);
    for (x, y) in [(8.0, -5.0), (10.0, 1.0), (7.0, 6.0)] {
        canvas.toon(&Shape::ellipse((x, y), (5.0, 3.6)), villager.skin());
    }
    canvas.toon(&Shape::circle((-1.0, 0.0), 8.0), villager.skin());
    canvas
}

fn foot(villager: Villager) -> Canvas {
    let mut canvas = easel(villager, 34.0, 22.0);
    let sole = Shape::blob(&[
        (-10.0, -5.0),
        (3.0, -5.0),
        (12.0, 0.0),
        (12.0, 5.0),
        (-11.0, 5.0),
    ]);
    canvas.toon(&sole, villager.skin());
    canvas
}
