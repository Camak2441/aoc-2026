use std::ops;

#[derive(Debug, Clone, Copy, PartialEq, Eq, std::hash::Hash)]
pub struct Vector2D {
    pub x: isize,
    pub y: isize,
}

impl ops::Add<Vector2D> for Vector2D {
    type Output = Vector2D;

    fn add(self, _rhs: Vector2D) -> Self::Output {
        Vector2D { x: self.x + _rhs.x, y: self.y + _rhs.y }
    }
}

impl ops::Neg for Vector2D {
    type Output = Vector2D;

    fn neg(self) -> Self::Output {
        Vector2D { x: -self.x, y: -self.y }
    }
}

impl ops::Sub<Vector2D> for Vector2D {
    type Output = Vector2D;

    fn sub(self, _rhs: Vector2D) -> Self::Output {
        Vector2D { x: self.x - _rhs.x, y: self.y - _rhs.y }
    }
}
