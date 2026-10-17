use uom::ConstZero;

use crate::prelude::*;

/*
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
}*/

pub struct LengthPoint2(nalgebra::Point2<f32>);
pub struct Length64Point2(nalgebra::Point2<f64>);
pub struct LengthPoint3(nalgebra::Point3<f32>);
pub struct Length64Point3(nalgebra::Point3<f64>);
pub struct VelocityVector3(nalgebra::Vector3<f32>);
pub struct AccelerationVector3(nalgebra::Vector3<f32>);

impl LengthPoint2 {
    pub fn from_meter(x: f32, y: f32) -> Self {
        Self(nalgebra::Point2::new(x, y))
    }
    pub fn from_length(x: Length, y: Length) -> Self {
        Self(nalgebra::Point2::new(x.value, y.value))
    }

    pub fn x(&self) -> Length {
        Length::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length {
        Length::new::<meter>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> nalgebra::Point2<f32> {
        self.0
    }
}

impl Length64Point2 {
    pub fn from_meter(x: f64, y: f64) -> Self {
        Self(nalgebra::Point2::new(x, y))
    }
    pub fn from_length(x: Length64, y: Length64) -> Self {
        Self(nalgebra::Point2::new(x.value, y.value))
    }

    pub fn x(&self) -> Length64 {
        Length64::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length64 {
        Length64::new::<meter>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> nalgebra::Point2<f64> {
        self.0
    }
}
impl LengthPoint3 {
    pub fn from_meter(x: f32, y: f32, z: f32) -> Self {
        Self(nalgebra::Point3::new(x, y, z))
    }
    pub fn from_length(x: Length, y: Length, z: Length) -> Self {
        Self(nalgebra::Point3::new(x.value, y.value, z.value))
    }

    pub fn x(&self) -> Length {
        Length::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length {
        Length::new::<meter>(self.0.y)
    }
    pub fn z(&self) -> Length {
        Length::new::<meter>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> nalgebra::Point3<f32> {
        self.0
    }
}

impl Length64Point3 {
    pub fn from_meter(x: f64, y: f64, z: f64) -> Self {
        Self(nalgebra::Point3::new(x, y, z))
    }
    pub fn from_length(x: Length64, y: Length64, z: Length64) -> Self {
        Self(nalgebra::Point3::new(x.value, y.value, z.value))
    }

    pub fn x(&self) -> Length64 {
        Length64::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length64 {
        Length64::new::<meter>(self.0.y)
    }
    pub fn z(&self) -> Length64 {
        Length64::new::<meter>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> nalgebra::Point3<f64> {
        self.0
    }
}
impl VelocityVector3 {
    pub fn from_meter_per_second(x: f32, y: f32, z: f32) -> Self {
        Self(nalgebra::Vector3::new(x, y, z))
    }
    pub fn from_velocity(x: Velocity, y: Velocity, z: Velocity) -> Self {
        Self(nalgebra::Vector3::new(x.value, y.value, z.value))
    }

    pub fn x(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.x)
    }
    pub fn y(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.y)
    }
    pub fn z(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> nalgebra::Vector3<f32> {
        self.0
    }
}
impl AccelerationVector3 {
    pub fn from_meter_per_second_squared(x: f32, y: f32, z: f32) -> Self {
        Self(nalgebra::Vector3::new(x, y, z))
    }
    pub fn from_acceleration(x: Acceleration, y: Acceleration, z: Acceleration) -> Self {
        Self(nalgebra::Vector3::new(x.value, y.value, z.value))
    }

    pub fn x(&self) -> Acceleration {
        Acceleration::new::<meter_per_second_squared>(self.0.x)
    }
    pub fn y(&self) -> Acceleration {
        Acceleration::new::<meter_per_second_squared>(self.0.y)
    }
    pub fn z(&self) -> Acceleration {
        Acceleration::new::<meter_per_second_squared>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> nalgebra::Vector3<f32> {
        self.0
    }
}
