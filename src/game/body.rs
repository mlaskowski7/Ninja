use bevy::prelude::*;

const SKIN: f32 = 0.01;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolidKind {
    Block,
    Ledge,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    pub area: Rect,
    pub kind: SolidKind,
}

#[derive(Resource, Debug, Default)]
pub struct Solids(pub Vec<Solid>);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub velocity: Vec2,
    pub size: Vec2,
    pub is_grounded: bool,
    pub is_against_wall: bool,
}

impl Body {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            velocity: Vec2::ZERO,
            size: vec2(width, height),
            is_grounded: false,
            is_against_wall: false,
        }
    }

    pub fn area(&self, feet: Vec2) -> Rect {
        Rect::from_center_size(feet + Vec2::Y * self.size.y / 2.0, self.size)
    }

    pub fn advance(&mut self, feet: Vec2, solids: &[Solid], seconds: f32) -> Vec2 {
        let wanted = self.velocity * seconds;
        let across = self.travel_across(feet, wanted.x, solids);
        let feet = feet + Vec2::X * across;
        let along = self.travel_along(feet, wanted.y, solids);

        self.is_against_wall = across != wanted.x;
        self.is_grounded = along != wanted.y && wanted.y <= 0.0;
        if self.is_against_wall {
            self.velocity.x = 0.0;
        }
        if along != wanted.y {
            self.velocity.y = 0.0;
        }
        feet + Vec2::Y * along
    }

    fn travel_across(&self, feet: Vec2, wanted: f32, solids: &[Solid]) -> f32 {
        let area = self.area(feet);
        let blocks = solids.iter().filter(|solid| {
            solid.kind == SolidKind::Block
                && overlaps(
                    (area.min.y, area.max.y),
                    (solid.area.min.y, solid.area.max.y),
                )
        });
        blocks.fold(wanted, |travel, solid| {
            limit_travel(
                travel,
                (area.min.x, area.max.x),
                (solid.area.min.x, solid.area.max.x),
            )
        })
    }

    fn travel_along(&self, feet: Vec2, wanted: f32, solids: &[Solid]) -> f32 {
        let area = self.area(feet);
        let in_column = solids.iter().filter(|solid| {
            overlaps(
                (area.min.x, area.max.x),
                (solid.area.min.x, solid.area.max.x),
            )
        });
        in_column
            .filter(|solid| {
                solid.kind == SolidKind::Block
                    || (wanted <= 0.0 && feet.y >= solid.area.max.y - SKIN)
            })
            .fold(wanted, |travel, solid| {
                limit_travel(
                    travel,
                    (area.min.y, area.max.y),
                    (solid.area.min.y, solid.area.max.y),
                )
            })
    }
}

fn overlaps(first: (f32, f32), second: (f32, f32)) -> bool {
    first.0 < second.1 - SKIN && first.1 > second.0 + SKIN
}

fn limit_travel(travel: f32, mover: (f32, f32), obstacle: (f32, f32)) -> f32 {
    if travel > 0.0 && mover.1 <= obstacle.0 + SKIN {
        travel.min((obstacle.0 - mover.1).max(0.0))
    } else if travel < 0.0 && mover.0 >= obstacle.1 - SKIN {
        travel.max((obstacle.1 - mover.0).min(0.0))
    } else {
        travel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floor(kind: SolidKind) -> Solid {
        Solid {
            area: Rect::new(-100.0, -50.0, 100.0, 0.0),
            kind,
        }
    }

    #[test]
    fn falling_body_lands_on_top_of_a_block() {
        let mut body = Body::new(30.0, 80.0);
        body.velocity = vec2(0.0, -900.0);
        let feet = body.advance(vec2(0.0, 5.0), &[floor(SolidKind::Block)], 0.1);
        assert_eq!(feet, Vec2::ZERO);
        assert!(body.is_grounded);
    }

    #[test]
    fn standing_body_can_run_along_the_floor() {
        let mut body = Body::new(30.0, 80.0);
        body.velocity = vec2(300.0, -10.0);
        let feet = body.advance(Vec2::ZERO, &[floor(SolidKind::Block)], 0.1);
        assert_eq!(feet, vec2(30.0, 0.0));
        assert!(!body.is_against_wall);
    }

    #[test]
    fn rising_body_passes_through_a_ledge() {
        let mut body = Body::new(30.0, 80.0);
        body.velocity = vec2(0.0, 600.0);
        let feet = body.advance(vec2(0.0, -90.0), &[floor(SolidKind::Ledge)], 0.1);
        assert_eq!(feet, vec2(0.0, -30.0));
    }

    #[test]
    fn running_body_stops_at_a_wall() {
        let mut body = Body::new(30.0, 80.0);
        body.velocity = vec2(900.0, 0.0);
        let wall = Solid {
            area: Rect::new(40.0, -50.0, 90.0, 200.0),
            kind: SolidKind::Block,
        };
        let feet = body.advance(Vec2::ZERO, &[wall], 0.1);
        assert_eq!(feet.x, 25.0);
        assert!(body.is_against_wall);
    }
}
