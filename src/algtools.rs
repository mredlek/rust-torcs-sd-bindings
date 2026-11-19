use std::f32::consts::{PI, TAU};
use std::f64::consts::{PI as PI64, TAU as TAU64};
use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::ops::{Add, Range, Shl, ShlAssign};

use uom::si::angle::degree;
use uom::si::Quantity;

use crate::{c_api::track::TrackSegTypeDiscriminant, prelude::*};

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

#[derive(Debug)]
pub struct LengthPoint2(nalgebra::Point2<f32>);
#[derive(Debug)]
pub struct Length64Point2(nalgebra::Point2<f64>);
#[derive(Debug)]
pub struct LengthPoint3(nalgebra::Point3<f32>);
#[derive(Debug)]
pub struct Length64Point3(nalgebra::Point3<f64>);
#[derive(Debug)]
pub struct LengthVector2(nalgebra::Vector2<f32>);
#[derive(Debug)]
pub struct LengthVector3(nalgebra::Vector3<f32>);
#[derive(Debug)]
pub struct Length64Vector2(nalgebra::Vector2<f64>);
#[derive(Debug)]
pub struct Length64Vector3(nalgebra::Vector3<f64>);
#[derive(Debug)]
pub struct VelocityVector2(nalgebra::Vector2<f32>);
#[derive(Debug)]
pub struct VelocityVector3(nalgebra::Vector3<f32>);
#[derive(Debug)]
pub struct AccelerationVector3(nalgebra::Vector3<f32>);
pub struct LengthGlobalIsometry2 {
    offset: nalgebra::Point2<f32>,
    view_angle: Angle,
}
pub struct LengthLocalIsometry2 {
    offset: nalgebra::Vector2<f32>,
    view_angle: Angle,
}
pub struct Length64GlobalIsometry2 {
    offset: nalgebra::Point2<f64>,
    view_angle: Angle64,
}
pub struct Length64LocalIsometry2 {
    offset: nalgebra::Vector2<f64>,
    view_angle: Angle64,
}

impl LengthPoint2 {
    pub fn from_meter(x: f32, y: f32) -> Self {
        Self(NAlgPoint2::new(x, y))
    }
    pub fn from_length(x: Length, y: Length) -> Self {
        Self(NAlgPoint2::new(x.value, y.value))
    }

    pub fn origin() -> Self {
        LengthPoint2(NAlgPoint2::origin())
    }

    pub fn x(&self) -> Length {
        Length::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length {
        Length::new::<meter>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgPoint2<f32> {
        self.0
    }

    pub fn with_rotation_angle(&self, angle: Angle) -> LengthGlobalIsometry2 {
        LengthGlobalIsometry2 {
            offset: self.0,
            view_angle: angle,
        }
    }

    pub fn midpoint(this: &LengthPoint2, other: &LengthPoint2) -> LengthPoint2 {
        LengthPoint2(NAlgPoint2::new(
            f32::midpoint(this.0.x, other.0.x),
            f32::midpoint(this.0.y, other.0.y),
        ))
    }

    pub fn vector_from_origin(&self) -> LengthVector2 {
        LengthVector2(self.0 - NAlgPoint2::origin())
    }
    pub fn localize(&self, relative_to: &LengthGlobalIsometry2) -> LengthVector2 {
        let rotation = Rotation2::new(-relative_to.view_angle.value);
        LengthVector2(rotation.transform_vector(&(self.0 - relative_to.offset)))
    }
}

impl Length64Point2 {
    pub fn from_meter(x: f64, y: f64) -> Self {
        Self(NAlgPoint2::new(x, y))
    }
    pub fn from_length(x: Length64, y: Length64) -> Self {
        Self(NAlgPoint2::new(x.value, y.value))
    }

    pub fn x(&self) -> Length64 {
        Length64::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length64 {
        Length64::new::<meter>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgPoint2<f64> {
        self.0
    }
}
impl LengthPoint3 {
    pub fn from_meter(x: f32, y: f32, z: f32) -> Self {
        Self(NAlgPoint3::new(x, y, z))
    }
    pub fn from_length(x: Length, y: Length, z: Length) -> Self {
        Self(NAlgPoint3::new(x.value, y.value, z.value))
    }
    pub fn midpoint(this: &LengthPoint3, other: &LengthPoint3) -> LengthPoint3 {
        LengthPoint3(NAlgPoint3::new(
            f32::midpoint(this.0.x, other.0.x),
            f32::midpoint(this.0.y, other.0.y),
            f32::midpoint(this.0.z, other.0.z),
        ))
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
    pub fn xy(&self) -> LengthPoint2 {
        LengthPoint2(self.0.xy())
    }
    pub fn to_raw_nalgebra(&self) -> NAlgPoint3<f32> {
        self.0
    }
}

impl Length64Point3 {
    pub fn from_meter(x: f64, y: f64, z: f64) -> Self {
        Self(NAlgPoint3::new(x, y, z))
    }
    pub fn from_length(x: Length64, y: Length64, z: Length64) -> Self {
        Self(NAlgPoint3::new(x.value, y.value, z.value))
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
    pub fn xy(&self) -> Length64Point2 {
        Length64Point2(self.0.xy())
    }
    pub fn to_raw_nalgebra(&self) -> NAlgPoint3<f64> {
        self.0
    }
}
impl LengthVector2 {
    pub fn from_meter(forward: f32, to_left: f32) -> Self {
        Self(NAlgVector2::new(forward, to_left))
    }
    pub fn from_length(forward: Length, to_left: Length) -> Self {
        Self(NAlgVector2::new(forward.value, to_left.value))
    }

    pub fn left(&self) -> Length {
        Length::new::<meter>(self.0.y)
    }
    pub fn forward(&self) -> Length {
        Length::new::<meter>(self.0.x)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector2<f32> {
        self.0
    }

    pub fn angle(&self, direction: AngleDirection) -> Angle {
        Angle::new::<radian>(
            (self.0.y.atan2(self.0.x)
                * match direction {
                    AngleDirection::Clockwise => -1.0f32,
                    AngleDirection::AntiClockwise => 1.0f32,
                })
            .rem_euclid(TAU),
        )
    }

    pub fn norm(&self) -> Length {
        Length::new::<meter>(self.0.norm())
    }

    pub fn with_rotation_angle(&self, angle: Angle) -> LengthLocalIsometry2 {
        LengthLocalIsometry2 {
            offset: self.0,
            view_angle: angle,
        }
    }
    pub fn to_64(&self) -> Length64Vector2 {
        Length64Vector2::from_meter(self.0.x as f64, self.0.y as f64)
    }
}
impl LengthVector3 {
    pub fn from_meter(to_right: f32, forward: f32, up: f32) -> Self {
        Self(NAlgVector3::new(to_right, forward, up))
    }
    pub fn from_length(to_right: Length, forward: Length, up: Length) -> Self {
        Self(NAlgVector3::new(to_right.value, forward.value, up.value))
    }

    pub fn left(&self) -> Length {
        Length::new::<meter>(self.0.y)
    }
    pub fn forward(&self) -> Length {
        Length::new::<meter>(self.0.x)
    }
    pub fn up(&self) -> Length {
        Length::new::<meter>(self.0.z)
    }
    pub fn forward_left(&self) -> LengthVector2 {
        LengthVector2(self.0.xy())
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<f32> {
        self.0
    }
}
impl Length64Vector2 {
    pub fn from_meter(forward: f64, to_left: f64) -> Self {
        Self(NAlgVector2::new(forward, to_left))
    }
    pub fn from_length(forward: Length64, to_left: Length64) -> Self {
        Self(NAlgVector2::new(forward.value, to_left.value))
    }

    pub fn left(&self) -> Length64 {
        Length64::new::<meter>(self.0.y)
    }
    pub fn forward(&self) -> Length64 {
        Length64::new::<meter>(self.0.x)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector2<f64> {
        self.0
    }

    pub fn angle(&self, direction: AngleDirection) -> Angle64 {
        Angle64::new::<radian>(
            (self.0.y.atan2(self.0.x)
                * match direction {
                    AngleDirection::Clockwise => -1.0f64,
                    AngleDirection::AntiClockwise => 1.0f64,
                })
            .rem_euclid(std::f64::consts::TAU),
        )
    }

    pub fn norm(&self) -> Length64 {
        Length64::new::<meter>(self.0.norm())
    }

    pub fn with_rotation_angle(&self, angle: Angle64) -> Length64LocalIsometry2 {
        Length64LocalIsometry2 {
            offset: self.0,
            view_angle: angle,
        }
    }
}
impl Length64Vector3 {
    pub fn from_meter(to_right: f64, forward: f64, up: f64) -> Self {
        Self(NAlgVector3::new(to_right, forward, up))
    }
    pub fn from_length(to_right: Length64, forward: Length64, up: Length64) -> Self {
        Self(NAlgVector3::new(to_right.value, forward.value, up.value))
    }

    pub fn left(&self) -> Length64 {
        Length64::new::<meter>(self.0.y)
    }
    pub fn forward(&self) -> Length64 {
        Length64::new::<meter>(self.0.x)
    }
    pub fn up(&self) -> Length64 {
        Length64::new::<meter>(self.0.z)
    }
    pub fn forward_left(&self) -> Length64Vector2 {
        Length64Vector2(self.0.xy())
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<f64> {
        self.0
    }
}
impl VelocityVector2 {
    pub fn from_meter_per_second(x: f32, y: f32) -> Self {
        Self(nalgebra::Vector2::new(x, y))
    }
    pub fn from_velocity(x: Velocity, y: Velocity) -> Self {
        Self(nalgebra::Vector2::new(x.value, y.value))
    }

    pub fn x(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.x)
    }
    pub fn y(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector2<f32> {
        self.0
    }
    pub fn speed(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.norm())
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
    pub fn xy(&self) -> VelocityVector2 {
        VelocityVector2(self.0.xy())
    }
    pub fn z(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<f32> {
        self.0
    }
    pub fn speed(&self) -> Velocity {
        Velocity::new::<meter_per_second>(self.0.norm())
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
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<f32> {
        self.0
    }
}

impl Add<LengthVector2> for LengthPoint2 {
    type Output = Self;

    fn add(self, rhs: LengthVector2) -> Self::Output {
        LengthPoint2(self.0 + rhs.0)
    }
}
impl Add<LengthVector3> for LengthPoint3 {
    type Output = Self;

    fn add(self, rhs: LengthVector3) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl LengthGlobalIsometry2 {
    pub fn to_point(&self) -> LengthPoint2 {
        LengthPoint2(self.offset)
    }

    pub fn localize(&self, relative_to: &LengthGlobalIsometry2) -> LengthLocalIsometry2 {
        let rotation = Rotation2::new(-relative_to.view_angle.value);
        LengthLocalIsometry2 {
            offset: rotation.transform_vector(&(self.offset - relative_to.offset)),
            view_angle: self.view_angle - relative_to.view_angle,
        }
    }
}

impl Length64GlobalIsometry2 {
    pub fn to_point(&self) -> Length64Point2 {
        Length64Point2(self.offset)
    }

    pub fn localize(&self, relative_to: &Length64GlobalIsometry2) -> Length64LocalIsometry2 {
        let rotation = Rotation2_64::new(-relative_to.view_angle.value);
        Length64LocalIsometry2 {
            offset: rotation.transform_vector(&(self.offset - relative_to.offset)),
            view_angle: self.view_angle - relative_to.view_angle,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum AngleDirection {
    Clockwise,
    AntiClockwise,
}

impl AngleDirection {
    pub const RIGHT: Self = AngleDirection::AntiClockwise;
    pub const LEFT: Self = AngleDirection::Clockwise;
}

impl TryFrom<TrackSegTypeDiscriminant> for AngleDirection {
    type Error = ();

    fn try_from(value: TrackSegTypeDiscriminant) -> Result<Self, Self::Error> {
        match value {
            TrackSegTypeDiscriminant::Right => Ok(AngleDirection::RIGHT),
            TrackSegTypeDiscriminant::Left => Ok(AngleDirection::LEFT),
            TrackSegTypeDiscriminant::Straight => Err(()),
        }
    }
}

impl LengthLocalIsometry2 {
    pub fn to_vector(&self) -> LengthVector2 {
        LengthVector2(self.offset)
    }

    pub fn norm(&self) -> Length {
        Length::new::<meter>(self.offset.norm())
    }

    pub fn angle(&self, direction: AngleDirection) -> Angle {
        Angle::new::<radian>(f32::atan2(
            self.offset.y
                * match direction {
                    AngleDirection::Clockwise => 1.0f32,
                    AngleDirection::AntiClockwise => -1.0f32,
                },
            self.offset.x,
        ))
    }

    /*
    pub fn globalise(&self, global_start: &LengthIsometry2) -> LengthIsometry2 {
        let rotation = Rotation2::new(global_start.view_angle.value);
        let rotated = rotation.transform_vector(&self.offset);
        LengthIsometry2 {
            offset: self.offset + rotated,
            view_angle: self.view_angle + global_start.view_angle,
        }
    }*/
}
impl Length64LocalIsometry2 {
    pub fn to_vector(&self) -> Length64Vector2 {
        Length64Vector2(self.offset)
    }

    pub fn norm(&self) -> Length64 {
        Length64::new::<meter>(self.offset.norm())
    }

    pub fn angle(&self, direction: AngleDirection) -> Angle64 {
        Angle64::new::<radian>(f64::atan2(
            self.offset.y
                * match direction {
                    AngleDirection::Clockwise => 1.0f64,
                    AngleDirection::AntiClockwise => -1.0f64,
                },
            self.offset.x,
        ))
    }

    /*
    pub fn globalise(&self, global_start: &LengthIsometry2) -> LengthIsometry2 {
        let rotation = Rotation2::new(global_start.view_angle.value);
        let rotated = rotation.transform_vector(&self.offset);
        LengthIsometry2 {
            offset: self.offset + rotated,
            view_angle: self.view_angle + global_start.view_angle,
        }
    }*/
}

pub type SpringRate = Quantity<
    uom::si::ISQ<
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::N2,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<f32>,
    f32,
>;
pub type SpringRate64 = Quantity<
    uom::si::ISQ<
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::N2,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<f64>,
    f64,
>;

pub type SpringRatePerTime = Quantity<
    uom::si::ISQ<
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::N3,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<f32>,
    f32,
>;

pub type SpringRatePerTime64 = Quantity<
    uom::si::ISQ<
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::N3,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<f64>,
    f64,
>;

impl Shl<LengthVector2> for LengthGlobalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: LengthVector2) -> Self::Output {
        LengthGlobalIsometry2 {
            offset: self.offset
                + nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0),
            view_angle: self.view_angle,
        }
    }
}
impl Shl<Angle> for LengthGlobalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Angle) -> Self::Output {
        LengthGlobalIsometry2 {
            offset: self.offset,
            view_angle: self.view_angle + rhs,
        }
    }
}
impl ShlAssign<LengthVector2> for LengthGlobalIsometry2 {
    fn shl_assign(&mut self, rhs: LengthVector2) {
        self.offset += nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0);
    }
}
impl ShlAssign<Angle> for LengthGlobalIsometry2 {
    fn shl_assign(&mut self, rhs: Angle) {
        self.view_angle += rhs;
    }
}
impl Shl<LengthVector2> for LengthLocalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: LengthVector2) -> Self::Output {
        LengthLocalIsometry2 {
            offset: self.offset
                + nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0),
            view_angle: self.view_angle,
        }
    }
}
impl Shl<LengthLocalIsometry2> for LengthLocalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: LengthLocalIsometry2) -> Self::Output {
        self << rhs.to_vector() << rhs.view_angle
    }
}
impl Shl<Angle> for LengthLocalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Angle) -> Self::Output {
        LengthLocalIsometry2 {
            offset: self.offset,
            view_angle: self.view_angle + rhs,
        }
    }
}
impl ShlAssign<LengthVector2> for LengthLocalIsometry2 {
    fn shl_assign(&mut self, rhs: LengthVector2) {
        self.offset += nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0);
    }
}
impl ShlAssign<LengthLocalIsometry2> for LengthLocalIsometry2 {
    fn shl_assign(&mut self, rhs: LengthLocalIsometry2) {
        *self <<= rhs.to_vector();
        *self <<= rhs.view_angle;
    }
}
impl ShlAssign<Angle> for LengthLocalIsometry2 {
    fn shl_assign(&mut self, rhs: Angle) {
        self.view_angle += rhs;
    }
}

impl Shl<Length64Vector2> for Length64GlobalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Length64Vector2) -> Self::Output {
        Length64GlobalIsometry2 {
            offset: self.offset
                + nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0),
            view_angle: self.view_angle,
        }
    }
}
impl Shl<Angle64> for Length64GlobalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Angle64) -> Self::Output {
        Length64GlobalIsometry2 {
            offset: self.offset,
            view_angle: self.view_angle + rhs,
        }
    }
}
impl ShlAssign<Length64Vector2> for Length64GlobalIsometry2 {
    fn shl_assign(&mut self, rhs: Length64Vector2) {
        self.offset += nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0);
    }
}
impl ShlAssign<Angle64> for Length64GlobalIsometry2 {
    fn shl_assign(&mut self, rhs: Angle64) {
        self.view_angle += rhs;
    }
}
impl Shl<Length64Vector2> for Length64LocalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Length64Vector2) -> Self::Output {
        Length64LocalIsometry2 {
            offset: self.offset
                + nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0),
            view_angle: self.view_angle,
        }
    }
}
impl Shl<Length64LocalIsometry2> for Length64LocalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Length64LocalIsometry2) -> Self::Output {
        self << rhs.to_vector() << rhs.view_angle
    }
}
impl Shl<Angle64> for Length64LocalIsometry2 {
    type Output = Self;

    fn shl(self, rhs: Angle64) -> Self::Output {
        Length64LocalIsometry2 {
            offset: self.offset,
            view_angle: self.view_angle + rhs,
        }
    }
}
impl ShlAssign<Length64Vector2> for Length64LocalIsometry2 {
    fn shl_assign(&mut self, rhs: Length64Vector2) {
        self.offset += nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0);
    }
}
impl ShlAssign<Length64LocalIsometry2> for Length64LocalIsometry2 {
    fn shl_assign(&mut self, rhs: Length64LocalIsometry2) {
        *self <<= rhs.to_vector();
        *self <<= rhs.view_angle;
    }
}
impl ShlAssign<Angle64> for Length64LocalIsometry2 {
    fn shl_assign(&mut self, rhs: Angle64) {
        self.view_angle += rhs;
    }
}

pub trait AngleExt: Sized {
    fn norm_pi_pi(self) -> Self;
    fn midpoint(&self, other: Self) -> Self;
    fn closest_angle_to_range(&self, best_range: Range<Self>) -> Self;
}

impl AngleExt for Angle64 {
    fn norm_pi_pi(self) -> Self {
        Angle64::new::<radian>((self.get::<radian>() + PI64).rem_euclid(TAU64) - PI64)
    }

    fn midpoint(&self, other: Self) -> Self {
        (*self + other) / 2.064
    }

    fn closest_angle_to_range(&self, best_range: Range<Self>) -> Self {
        let midpoint = best_range.start.midpoint(best_range.end);
        let min_angle = midpoint - -Angle64::new::<radian>(PI64);
        Angle64::new::<radian>((*self + min_angle).get::<radian>().rem_euclid(TAU64)) - min_angle
    }
}

impl AngleExt for Angle {
    fn norm_pi_pi(self) -> Self {
        Angle::new::<radian>((self.get::<radian>() + PI).rem_euclid(TAU) - PI)
    }

    fn midpoint(&self, other: Self) -> Self {
        (*self + other) / 2.0f32
    }

    fn closest_angle_to_range(&self, best_range: Range<Self>) -> Self {
        let midpoint = best_range.start.midpoint(best_range.end);
        let min_angle = midpoint - -Angle::new::<radian>(PI);
        Angle::new::<radian>(
            (*self + min_angle)
                .get::<radian>()
                .rem_euclid(std::f32::consts::TAU),
        ) - min_angle
    }
}

impl Debug for LengthLocalIsometry2 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LengthLocalIsometry2")
            .field("offset", &self.offset)
            .field("view_angle", &self.view_angle.get::<degree>())
            .finish()
    }
}

impl Debug for LengthGlobalIsometry2 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LengthGlobalIsometry2")
            .field("offset", &self.offset)
            .field("view_angle", &self.view_angle.get::<degree>())
            .finish()
    }
}

pub trait QuantityTo64Ext<D>
where
    D: uom::si::Dimension + ?Sized,
{
    fn to_64(self) -> Quantity<D, uom::si::SI<f64>, f64>;
}
pub trait QuantityFrom64Ext<D>
where
    D: uom::si::Dimension + ?Sized,
{
    fn from_64(self) -> Quantity<D, uom::si::SI<f32>, f32>;
}

impl<D> QuantityTo64Ext<D> for Quantity<D, uom::si::SI<f32>, f32>
where
    D: uom::si::Dimension + ?Sized,
{
    fn to_64(self) -> Quantity<D, uom::si::SI<f64>, f64> {
        Quantity {
            dimension: PhantomData,
            units: PhantomData,
            value: self.value as f64,
        }
    }
}

impl<D> QuantityFrom64Ext<D> for Quantity<D, uom::si::SI<f64>, f64>
where
    D: uom::si::Dimension + ?Sized,
{
    fn from_64(self) -> Quantity<D, uom::si::SI<f32>, f32> {
        Quantity {
            dimension: PhantomData,
            units: PhantomData,
            value: self.value as f32,
        }
    }
}
