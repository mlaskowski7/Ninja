use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint,
    Path, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode,
    Stroke, Transform,
};

use super::palette::{INK, mix, rgb, rgba};

pub const PIXELS_PER_UNIT: f32 = 2.0;
const OUTLINE_WIDTH: f32 = 3.2;

#[derive(Debug, Clone)]
pub struct Shape(Path);

impl Shape {
    pub fn ellipse(center: (f32, f32), radii: (f32, f32)) -> Self {
        let bounds = Rect::from_xywh(
            center.0 - radii.0,
            center.1 - radii.1,
            radii.0 * 2.0,
            radii.1 * 2.0,
        )
        .expect("ellipse radii are positive");
        Self(PathBuilder::from_oval(bounds).expect("ellipse bounds are finite"))
    }

    pub fn circle(center: (f32, f32), radius: f32) -> Self {
        Self::ellipse(center, (radius, radius))
    }

    pub fn blob(points: &[(f32, f32)]) -> Self {
        let count = points.len();
        let at = |index: usize| points[index % count];
        let mut builder = PathBuilder::new();
        builder.move_to(points[0].0, points[0].1);
        for index in 0..count {
            let neighbours = [
                at(index + count - 1),
                at(index),
                at(index + 1),
                at(index + 2),
            ];
            curve_through(&mut builder, neighbours);
        }
        builder.close();
        Self::finish(builder)
    }

    pub fn curve(points: &[(f32, f32)]) -> Self {
        let last = points.len() - 1;
        let mut builder = PathBuilder::new();
        builder.move_to(points[0].0, points[0].1);
        for index in 0..last {
            let neighbours = [
                points[index.saturating_sub(1)],
                points[index],
                points[index + 1],
                points[(index + 2).min(last)],
            ];
            curve_through(&mut builder, neighbours);
        }
        Self::finish(builder)
    }

    pub fn polygon(points: &[(f32, f32)]) -> Self {
        let mut builder = PathBuilder::new();
        builder.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            builder.line_to(x, y);
        }
        builder.close();
        Self::finish(builder)
    }

    pub fn rounded_rect(center: (f32, f32), size: (f32, f32), radius: f32) -> Self {
        let (left, right) = (center.0 - size.0 / 2.0, center.0 + size.0 / 2.0);
        let (top, bottom) = (center.1 - size.1 / 2.0, center.1 + size.1 / 2.0);
        let mut builder = PathBuilder::new();
        builder.move_to(left + radius, top);
        builder.line_to(right - radius, top);
        builder.quad_to(right, top, right, top + radius);
        builder.line_to(right, bottom - radius);
        builder.quad_to(right, bottom, right - radius, bottom);
        builder.line_to(left + radius, bottom);
        builder.quad_to(left, bottom, left, bottom - radius);
        builder.line_to(left, top + radius);
        builder.quad_to(left, top, left + radius, top);
        builder.close();
        Self::finish(builder)
    }

    fn finish(builder: PathBuilder) -> Self {
        Self(builder.finish().expect("shapes have at least two points"))
    }
}

fn curve_through(builder: &mut PathBuilder, [before, from, to, after]: [(f32, f32); 4]) {
    builder.cubic_to(
        from.0 + (to.0 - before.0) / 6.0,
        from.1 + (to.1 - before.1) / 6.0,
        to.0 - (after.0 - from.0) / 6.0,
        to.1 - (after.1 - from.1) / 6.0,
        to.0,
        to.1,
    );
}

#[derive(Debug, Clone)]
pub struct Canvas {
    pixmap: Pixmap,
    transform: Transform,
}

impl Canvas {
    pub fn centered(width: f32, height: f32) -> Self {
        Self::with_origin((width, height), (width / 2.0, height / 2.0))
    }

    pub fn magnified(width: f32, height: f32, factor: f32) -> Self {
        let mut canvas = Self::centered(width * factor, height * factor);
        canvas.transform = canvas.transform.pre_scale(factor, factor);
        canvas
    }

    pub fn top_left(width: f32, height: f32) -> Self {
        Self::with_origin((width, height), (0.0, 0.0))
    }

    fn with_origin(size: (f32, f32), origin: (f32, f32)) -> Self {
        let pixels = |units: f32| (units * PIXELS_PER_UNIT).ceil().max(1.0) as u32;
        let pixmap = Pixmap::new(pixels(size.0), pixels(size.1)).expect("canvas size is non-zero");
        let transform = Transform::from_scale(PIXELS_PER_UNIT, PIXELS_PER_UNIT)
            .pre_translate(origin.0, origin.1);
        Self { pixmap, transform }
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    pub fn stamp(&mut self, stamped: &Canvas, offset: (f32, f32), degrees: f32) {
        let (width, height) = stamped.units();
        let placement = self
            .transform
            .pre_translate(offset.0, offset.1)
            .pre_rotate(degrees)
            .pre_translate(-width / 2.0, -height / 2.0)
            .pre_scale(1.0 / PIXELS_PER_UNIT, 1.0 / PIXELS_PER_UNIT);
        let paint = PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..PixmapPaint::default()
        };
        self.pixmap
            .draw_pixmap(0, 0, stamped.pixmap.as_ref(), &paint, placement, None);
    }

    pub fn units(&self) -> (f32, f32) {
        (
            self.pixmap.width() as f32 / PIXELS_PER_UNIT,
            self.pixmap.height() as f32 / PIXELS_PER_UNIT,
        )
    }

    pub fn at(&mut self, offset: (f32, f32), degrees: f32, draw: impl FnOnce(&mut Self)) {
        let outer = self.transform;
        self.transform = outer.pre_translate(offset.0, offset.1).pre_rotate(degrees);
        draw(self);
        self.transform = outer;
    }

    pub fn enlarged(&mut self, factor: f32, draw: impl FnOnce(&mut Self)) {
        let outer = self.transform;
        self.transform = outer.pre_scale(factor, factor);
        draw(self);
        self.transform = outer;
    }

    pub fn fill(&mut self, shape: &Shape, color: Color) {
        self.fill_with(shape, Shader::SolidColor(color), None);
    }

    pub fn fill_vertical(&mut self, shape: &Shape, top: (f32, Color), bottom: (f32, Color)) {
        let gradient = LinearGradient::new(
            Point::from_xy(0.0, top.0),
            Point::from_xy(0.0, bottom.0),
            vec![
                GradientStop::new(0.0, top.1),
                GradientStop::new(1.0, bottom.1),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        );
        self.fill_with(shape, gradient.expect("gradient ends are distinct"), None);
    }

    pub fn glow(&mut self, center: (f32, f32), radius: f32, hex: u32, strength: f32) {
        let middle = Point::from_xy(center.0, center.1);
        let gradient = RadialGradient::new(
            middle,
            0.0,
            middle,
            radius,
            vec![
                GradientStop::new(0.0, rgba(hex, strength)),
                GradientStop::new(0.4, rgba(hex, strength * 0.4)),
                GradientStop::new(1.0, rgba(hex, 0.0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        );
        let shader = gradient.expect("glow radius is positive");
        self.fill_with(&Shape::circle(center, radius), shader, None);
    }

    pub fn stroke(&mut self, shape: &Shape, color: Color, width: f32) {
        self.stroke_masked(shape, color, width, None);
    }

    pub fn outline(&mut self, shape: &Shape) {
        self.stroke(shape, rgb(INK), OUTLINE_WIDTH);
    }

    pub fn toon(&mut self, shape: &Shape, hex: u32) {
        self.toon_with(shape, hex, |_| {});
    }

    pub fn toon_with(&mut self, shape: &Shape, hex: u32, details: impl FnOnce(&mut Clipped)) {
        self.fill(shape, rgb(mix(hex, INK, 0.28)));
        let mask = self.mask_of(shape);
        let mut clipped = Clipped { canvas: self, mask };
        clipped.canvas.at((-2.6, -4.2), 0.0, |canvas| {
            canvas.fill_with(shape, Shader::SolidColor(rgb(hex)), Some(&clipped.mask));
        });
        details(&mut clipped);
        self.outline(shape);
    }

    fn mask_of(&self, shape: &Shape) -> Mask {
        let mut mask = Mask::new(self.pixmap.width(), self.pixmap.height())
            .expect("mask matches a non-empty canvas");
        mask.fill_path(&shape.0, FillRule::Winding, true, self.transform);
        mask
    }

    fn fill_with(&mut self, shape: &Shape, shader: Shader, mask: Option<&Mask>) {
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Paint::default()
        };
        self.pixmap
            .fill_path(&shape.0, &paint, FillRule::Winding, self.transform, mask);
    }

    fn stroke_masked(&mut self, shape: &Shape, color: Color, width: f32, mask: Option<&Mask>) {
        let paint = Paint {
            shader: Shader::SolidColor(color),
            anti_alias: true,
            ..Paint::default()
        };
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        self.pixmap
            .stroke_path(&shape.0, &paint, &stroke, self.transform, mask);
    }
}

pub struct Clipped<'canvas> {
    canvas: &'canvas mut Canvas,
    mask: Mask,
}

impl Clipped<'_> {
    pub fn fill(&mut self, shape: &Shape, color: Color) {
        self.canvas
            .fill_with(shape, Shader::SolidColor(color), Some(&self.mask));
    }

    pub fn stroke(&mut self, shape: &Shape, color: Color, width: f32) {
        self.canvas
            .stroke_masked(shape, color, width, Some(&self.mask));
    }

    pub fn shine(&mut self, center: (f32, f32), radii: (f32, f32)) {
        self.fill(&Shape::ellipse(center, radii), rgba(0xffffff, 0.35));
    }
}
