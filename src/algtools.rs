use uom::ConstZero;

use crate::prelude::*;

pub trait NAlgebraPointExt2<Uom> {
    fn translate_along_vector(&self, direction: Vector2<Length>, scale: Length) -> Self;
    fn translate_along_rotation(&self, direction: Rotation2, scale: Length) -> Self;
}

impl NAlgebraPointExt2<Length> for Point2<Length> {
    fn translate_along_vector(&self, direction: Vector2<Length>, scale: Length) -> Self {
        let direction: Vector2<f32> = direction.map(|f| f.value);
        let scale = scale.value / direction.norm();
        self + (direction * scale).map(Length::new::<meter>)
    }
    fn translate_along_rotation(&self, direction: Rotation2, scale: Length) -> Self {
        self + (direction * Vector2::x() * scale.value).map(Length::new::<meter>)
    }
}
