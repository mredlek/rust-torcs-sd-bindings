use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::ops::{Add, Range, Shl, ShlAssign};

use uom::si::angle::degree;
use uom::si::Quantity;

use crate::c_api::track::TrackSegTypeDiscriminant;
use crate::prelude::*;
use crate::BackingField;

#[macro_export]
macro_rules! where_backingfield{
    {} => {};
    {
        $(#[$($derive:tt)*])*
        $vis:vis struct $def:ident<$generic:ident: BackingField>($($field:ty),*) $([where $($where:tt)*])?;
        $($rest:tt)*
    } =>
    {
        $(#[$($derive)*])*
        $vis struct $def<$generic: BackingField>($($field),*)
            where
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>
                $($($where)*)?;
        where_backingfield!($($rest)*);
    };
    {
        $(#[$($derive:tt)*])*
        $vis:vis struct $def:ident<$generic:ident: BackingField> $([where $($where:tt)*])? { $($inner:tt)* }
        $($rest:tt)*
    } =>
    {
        $(#[$($derive)*])*
        $vis struct $def<$generic: BackingField>
            where
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                $($($where)*)?
        {
            $($inner)*
        }
        where_backingfield!($($rest)*);
    };
    {
        $(#[$($derive:tt)*])*
        $vis:vis trait $def:ident<$($generic:ident: BackingField),* $(, [$generics:tt])?> $([where $($where:tt)*])?
        {
            $($inner:tt)*
        }
        $($rest:tt)*

    } => {
        $(#[$($derive)*])*
        $vis trait $def<$($generic: BackingField),* $(, $generics)?>
            where
                $(
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                )*
        $($($where)*)?
{
    $($inner)*
}
        where_backingfield!($($rest)*);
    };
    {
        impl<$($generic:ident: BackingField),*$(, [$($impl:tt)*])?> [$traitty:ty] for $implty:ty
            $([where $($where:tt)*])?
        {
            $($inner:tt)*
        }
        $($rest:tt)*
    } => {
        impl<$($generic: BackingField),*$(, $($impl)*)?> $traitty for $implty
            where
                $(
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                )*
                $($($where)*)?
        {
            $($inner)*
        }
        where_backingfield!($($rest)*);

    };
    {
        impl<$generic:ident: BackingField$(, [$($impl:tt)*])*> $implty:ty
            $([where $($where:tt)*])?
        {
            $($inner:tt)*
        }
        $($rest:tt)*
    } => {
        impl<$generic: BackingField$(, $($impl)*)*> $implty
            where
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                $($($where)*)?
        {
            $($inner)*
        }
        where_backingfield!($($rest)*);
    };
    {
        $vis:vis fn $fnname:ident<$generic:ident: BackingField$(, [$($impl:tt)*])*>($($args:tt)*) $(-> $res:ty )?
            $([where $($where:tt)*])?
        {
            $($inner:tt)*
        }
        $($rest:tt)*
    } =>
    {
        $vis fn $fnname<$generic: BackingField  $($impl)*>($($args)*) $(-> $res )?
            where
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                $($($where)*)?
        {
            $($inner)*
        }
        where_backingfield!($($rest)*);
    };
    {
        $vis:vis fn $fnname:ident<$generic:ident: BackingField$(, [$($impl:tt)*])*>($($args:tt)*) $(-> $res:ty )?
            $([where $($where:tt)*])?;
        $($rest:tt)*
    } =>
    {
        $vis fn $fnname<$generic: BackingField$($impl)*>($($args)*) $(-> $res )?
            where
                uom::si::length::meter: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::radian: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::angle::degree: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::mass::kilogram: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::time::second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::velocity::meter_per_second: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::acceleration::meter_per_second_squared:
                    uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::electric_current::ampere: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::amount_of_substance::mole: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::luminous_intensity::candela: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                uom::si::thermodynamic_temperature::kelvin: uom::Conversion<$generic, T = <$generic as uom::Conversion<$generic>>::T>,
                $($($where)*)?
            ;
        where_backingfield!($($rest)*);
    };
}

where_backingfield! {
#[derive(Debug)]
pub struct LengthPoint2<V: BackingField>(nalgebra::Point2<V>);
#[derive(Debug)]
pub struct LengthPoint3<V: BackingField>(nalgebra::Point3<V>);
#[derive(Debug)]
pub struct LengthVector2<V: BackingField>(nalgebra::Vector2<V>);
#[derive(Debug)]
pub struct LengthVector3<V: BackingField>(nalgebra::Vector3<V>);
#[derive(Debug)]
pub struct VelocityVector2<V: BackingField>(nalgebra::Vector2<V>);
#[derive(Debug)]
pub struct VelocityVector3<V: BackingField>(nalgebra::Vector3<V>);
#[derive(Debug)]
pub struct AccelerationVector3<V: BackingField>(nalgebra::Vector3<V>);
pub struct LengthGlobalIsometry2<V: BackingField> {
    offset: nalgebra::Point2<V>,
    view_angle: Angle<V>,
}
pub struct LengthLocalIsometry2<V: BackingField>
{
    offset: nalgebra::Vector2<V>,
    view_angle: Angle<V>,
}

}
where_backingfield! {
impl<V: BackingField> LengthPoint2<V>
{
    pub fn from_meter(x: V, y: V) -> Self {
        Self(NAlgPoint2::new(x, y))
    }
    pub fn from_length(x: Length<V>, y: Length<V>) -> Self {
        Self(NAlgPoint2::new(x.value, y.value))
    }

    pub fn origin() -> Self {
        LengthPoint2(NAlgPoint2::origin())
    }

    pub fn x(&self) -> Length<V> {
        Length::<V>::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length<V> {
        Length::new::<meter>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgPoint2<V> {
        self.0
    }

    pub fn with_rotation_angle(&self, angle: Angle<V>) -> LengthGlobalIsometry2<V> {
        LengthGlobalIsometry2 {
            offset: self.0,
            view_angle: angle,
        }
    }

    pub fn midpoint(this: &LengthPoint2<V>, other: &LengthPoint2<V>) -> LengthPoint2<V> {
        LengthPoint2(NAlgPoint2::new(
            V::midpoint(this.0.x, other.0.x),
            V::midpoint(this.0.y, other.0.y),
        ))
    }

    pub fn vector_from_origin(&self) -> LengthVector2<V> {
        LengthVector2(self.0 - NAlgPoint2::origin())
    }
    pub fn localize(&self, relative_to: &LengthGlobalIsometry2<V>) -> LengthVector2<V> {
        let rotation = Rotation2::new(-relative_to.view_angle.value);
        LengthVector2::<V>(rotation.transform_vector(&(self.0 - relative_to.offset)))
    }
}
impl<V: BackingField> LengthPoint3<V>
{
    pub fn from_meter(x: V, y: V, z: V) -> Self {
        Self(NAlgPoint3::new(x, y, z))
    }
    pub fn from_length(x: Length<V>, y: Length<V>, z: Length<V>) -> Self {
        Self(NAlgPoint3::new(x.value, y.value, z.value))
    }
    pub fn midpoint(this: &LengthPoint3<V>, other: &LengthPoint3<V>) -> LengthPoint3<V> {
        LengthPoint3(NAlgPoint3::new(
            V::midpoint(this.0.x, other.0.x),
            V::midpoint(this.0.y, other.0.y),
            V::midpoint(this.0.z, other.0.z),
        ))
    }

    pub fn x(&self) -> Length<V> {
        Length::new::<meter>(self.0.x)
    }
    pub fn y(&self) -> Length<V> {
        Length::new::<meter>(self.0.y)
    }
    pub fn z(&self) -> Length<V> {
        Length::new::<meter>(self.0.z)
    }
    pub fn xy(&self) -> LengthPoint2<V> {
        LengthPoint2(self.0.xy())
    }
    pub fn to_raw_nalgebra(&self) -> NAlgPoint3<V> {
        self.0
    }
}

impl<V: BackingField> LengthVector2<V>
{
    pub fn from_meter(forward: V, to_left: V) -> Self {
        Self(NAlgVector2::new(forward, to_left))
    }
    pub fn from_length(forward: Length<V>, to_left: Length<V>) -> Self {
        Self(NAlgVector2::new(forward.value, to_left.value))
    }

    pub fn left(&self) -> Length<V> {
        Length::new::<meter>(self.0.y)
    }
    pub fn forward(&self) -> Length<V> {
        Length::new::<meter>(self.0.x)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector2<V> {
        self.0
    }

    pub fn angle(&self, direction: AngleDirection) -> Angle<V> {
        Angle::new::<radian>(
            (self.0.y.atan2(self.0.x)
                * match direction {
                    AngleDirection::Clockwise => -V::one(),
                    AngleDirection::AntiClockwise => V::one(),
                })
            .rem_euclid(V::TAU),
        )
    }

    pub fn norm(&self) -> Length<V> {
        Length::new::<meter>(self.0.norm())
    }

    pub fn with_rotation_angle(&self, angle: Angle<V>) -> LengthLocalIsometry2<V> {
        LengthLocalIsometry2 {
            offset: self.0,
            view_angle: angle,
        }
    }
    where_backingfield! {
        pub fn to_f<W: BackingField>(&self) -> LengthVector2<W>
            [where W: From<V>]
        {
            LengthVector2(self.0.map(<W as From<V>>::from))
        }
    }
}
impl<V: BackingField> LengthVector3<V>
{
    pub fn from_meter(to_right: V, forward: V, up: V) -> Self {
        Self(NAlgVector3::new(to_right, forward, up))
    }
    pub fn from_length(to_right: Length<V>, forward: Length<V>, up: Length<V>) -> Self {
        Self(NAlgVector3::new(to_right.value, forward.value, up.value))
    }

    pub fn left(&self) -> Length<V> {
        Length::new::<meter>(self.0.y)
    }
    pub fn forward(&self) -> Length<V> {
        Length::new::<meter>(self.0.x)
    }
    pub fn up(&self) -> Length<V> {
        Length::new::<meter>(self.0.z)
    }
    pub fn forward_left(&self) -> LengthVector2<V> {
        LengthVector2(self.0.xy())
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<V> {
        self.0
    }
    where_backingfield! {
        pub fn to_f<W: BackingField>(&self) -> LengthVector3<W>
            [where W: From<V>]
        {
            LengthVector3(self.0.map(<W as From<V>>::from))
        }
    }
}
impl<V: BackingField> VelocityVector2<V>
{
    pub fn from_meter_per_second(x: V, y: V) -> Self {
        Self(nalgebra::Vector2::new(x, y))
    }
    pub fn from_velocity(x: Velocity<V>, y: Velocity<V>) -> Self {
        Self(nalgebra::Vector2::new(x.value, y.value))
    }

    pub fn x(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.x)
    }
    pub fn y(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.y)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector2<V> {
        self.0
    }
    pub fn speed(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.norm())
    }
    where_backingfield! {
        pub fn to_f<W: BackingField>(&self) -> VelocityVector2<W>
            [where W: From<V>]
        {
            VelocityVector2(self.0.map(<W as From<V>>::from))
        }
    }
}
impl<V: BackingField> VelocityVector3<V>
{
    pub fn from_meter_per_second(x: V, y: V, z: V) -> Self {
        Self(nalgebra::Vector3::new(x, y, z))
    }
    pub fn from_velocity(x: Velocity<V>, y: Velocity<V>, z: Velocity<V>) -> Self {
        Self(nalgebra::Vector3::new(x.value, y.value, z.value))
    }

    pub fn x(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.x)
    }
    pub fn y(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.y)
    }
    pub fn xy(&self) -> VelocityVector2<V> {
        VelocityVector2(self.0.xy())
    }
    pub fn z(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<V> {
        self.0
    }
    pub fn speed(&self) -> Velocity<V> {
        Velocity::new::<meter_per_second>(self.0.norm())
    }
    where_backingfield! {
        pub fn to_f<W: BackingField>(&self) -> VelocityVector3<W>
            [where W: From<V>]
        {
            VelocityVector3(self.0.map(<W as From<V>>::from))
        }
    }
}
impl<V: BackingField> AccelerationVector3<V>
{
    pub fn from_meter_per_second_squared(x: V, y: V, z: V) -> Self {
        Self(nalgebra::Vector3::new(x, y, z))
    }
    pub fn from_acceleration(x: Acceleration<V>, y: Acceleration<V>, z: Acceleration<V>) -> Self {
        Self(nalgebra::Vector3::new(x.value, y.value, z.value))
    }

    pub fn x(&self) -> Acceleration<V> {
        Acceleration::new::<meter_per_second_squared>(self.0.x)
    }
    pub fn y(&self) -> Acceleration<V> {
        Acceleration::new::<meter_per_second_squared>(self.0.y)
    }
    pub fn z(&self) -> Acceleration<V> {
        Acceleration::new::<meter_per_second_squared>(self.0.z)
    }
    pub fn to_raw_nalgebra(&self) -> NAlgVector3<V> {
        self.0
    }
    where_backingfield! {
        pub fn to_f<W: BackingField>(&self) -> AccelerationVector3<W>
            [where W: From<V>]
        {
            AccelerationVector3(self.0.map(<W as From<V>>::from))
        }
    }
}
impl<V: BackingField> [Add<LengthVector2<V>>] for LengthPoint2<V>
{
    type Output = Self;

    fn add(self, rhs: LengthVector2<V>) -> Self::Output {
        LengthPoint2(self.0 + rhs.0)
    }
}
impl<V: BackingField> [Add<LengthVector3<V>>] for LengthPoint3<V>
{
    type Output = Self;

    fn add(self, rhs: LengthVector3<V>) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl<V: BackingField> LengthGlobalIsometry2<V>
{
    pub fn to_point(&self) -> LengthPoint2<V> {
        LengthPoint2(self.offset)
    }

    pub fn localize(&self, relative_to: &LengthGlobalIsometry2<V>) -> LengthLocalIsometry2<V> {
        let rotation = Rotation2::new(-relative_to.view_angle.value);
        LengthLocalIsometry2 {
            offset: rotation.transform_vector(&(self.offset - relative_to.offset)),
            view_angle: self.view_angle - relative_to.view_angle,
        }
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

where_backingfield! {
impl<V: BackingField> LengthLocalIsometry2<V>
{
    pub fn to_vector(&self) -> LengthVector2<V> {
        LengthVector2(self.offset)
    }

    pub fn norm(&self) -> Length<V> {
        Length::new::<meter>(self.offset.norm())
    }

    pub fn angle(&self, direction: AngleDirection) -> Angle<V> {
        Angle::new::<radian>(V::atan2(
            self.offset.y
                * match direction {
                    AngleDirection::Clockwise => V::one(),
                    AngleDirection::AntiClockwise => -V::one(),
                },
            self.offset.x,
        ))
    }
    /*
    where_backingfield! {
        pub fn to_f<W: BackingField>(&self) -> LengthLocalIsometry2<W>
            [where W: From<V>]
        {
            LengthLocalIsometry2 {
                offset: self.offset.map(<W as From<V>>::from)),
                view_angle: Angle::to_f<W>()

            }
        }
    }*/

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
}
pub type SpringRate<V: BackingField> = Quantity<
    uom::si::ISQ<
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::N2,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<V>,
    V,
>;
/*where
uom::si::length::meter: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::angle::radian: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::angle::degree: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::mass::kilogram: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::time::second: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::velocity::meter_per_second: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::acceleration::meter_per_second_squared:
    uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::electric_current::ampere: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::amount_of_substance::mole: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::luminous_intensity::candela: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>;*/
pub type SpringRatePerTime<V: BackingField> = Quantity<
    uom::si::ISQ<
        uom::typenum::Z0,
        uom::typenum::P1,
        uom::typenum::N3,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
        uom::typenum::Z0,
    >,
    uom::si::SI<V>,
    V,
>;
/*where
uom::si::length::meter: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::angle::radian: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::angle::degree: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::mass::kilogram: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::time::second: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::velocity::meter_per_second: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::acceleration::meter_per_second_squared:
    uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::electric_current::ampere: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::amount_of_substance::mole: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>,
uom::si::luminous_intensity::candela: uom::Conversion<V, T = <V as uom::Conversion<V>>::T>;*/

where_backingfield! {
impl<V: BackingField> [Shl<LengthVector2<V>>] for LengthGlobalIsometry2<V>
{
    type Output = Self;

    fn shl(self, rhs: LengthVector2<V>) -> Self::Output {
        let res = LengthGlobalIsometry2 {
            offset: self.offset
                + nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0),
            view_angle: self.view_angle,
        };
        res
    }
}
impl<V: BackingField> [Shl<Angle<V>>] for LengthGlobalIsometry2<V>
{
    type Output = Self;

    fn shl(self, rhs: Angle<V>) -> Self::Output {
        LengthGlobalIsometry2 {
            offset: self.offset,
            view_angle: self.view_angle + rhs,
        }
    }
}
impl<V: BackingField> [ShlAssign<LengthVector2<V>>] for LengthGlobalIsometry2<V>
{
    fn shl_assign(&mut self, rhs: LengthVector2<V>) {
        self.offset += nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0);
    }
}
impl<V: BackingField> [ShlAssign<Angle<V>>] for LengthGlobalIsometry2<V>
{
    fn shl_assign(&mut self, rhs: Angle<V>) {
        self.view_angle += rhs;
    }
}
impl<V: BackingField> [Shl<LengthVector2<V>>] for LengthLocalIsometry2<V>
{
    type Output = Self;

    fn shl(self, rhs: LengthVector2<V>) -> Self::Output {
        LengthLocalIsometry2 {
            offset: self.offset
                + nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0),
            view_angle: self.view_angle,
        }
    }
}
impl<V: BackingField> [Shl<LengthLocalIsometry2<V>>] for LengthLocalIsometry2<V>
{
    type Output = Self;

    fn shl(self, rhs: LengthLocalIsometry2<V>) -> Self::Output {
        self << rhs.to_vector() << rhs.view_angle
    }
}
impl<V: BackingField> [Shl<Angle<V>>] for LengthLocalIsometry2<V> {
    type Output = Self;

    fn shl(self, rhs: Angle<V>) -> Self::Output {
        LengthLocalIsometry2 {
            offset: self.offset,
            view_angle: self.view_angle + rhs,
        }
    }
}
impl<V: BackingField> [ShlAssign<LengthVector2<V>>] for LengthLocalIsometry2<V>
{
    fn shl_assign(&mut self, rhs: LengthVector2<V>) {
        self.offset += nalgebra::Rotation2::new(self.view_angle.value).transform_vector(&rhs.0);
    }
}
impl<V: BackingField> [ShlAssign<LengthLocalIsometry2<V>>] for LengthLocalIsometry2<V>
{
    fn shl_assign(&mut self, rhs: LengthLocalIsometry2<V>) {
        *self <<= rhs.to_vector();
        *self <<= rhs.view_angle;
    }
}
impl<V: BackingField> [ShlAssign<Angle<V>>] for LengthLocalIsometry2<V>
{
    fn shl_assign(&mut self, rhs: Angle<V>) {
        self.view_angle += rhs;
    }
}

impl<V: BackingField> [AngleExt] for Angle<V>
{
    fn norm_pi_pi(self) -> Self {
        Angle::<V>::new::<radian>(V::rem_euclid(self.get::<radian>() + V::PI, V::TAU) - V::PI)
    }

    fn midpoint(&self, other: Self) -> Self {
        (*self + other) / (V::one() + V::one())
    }

    fn closest_angle_to_range(&self, best_range: Range<Self>) -> Self {
        let midpoint = best_range.start.midpoint(best_range.end);
        let min_angle = midpoint - Angle::<V>::new::<radian>(-V::PI);
        Angle::<V>::new::<radian>((*self + min_angle).get::<radian>().rem_euclid(V::TAU))
            - min_angle
    }
}

impl<V: BackingField> [RatioExt] for Ratio<V>
{
    fn clamp_0_1(self) -> Self
    {
        Ratio { dimension: PhantomData, units: PhantomData, value: self.value.clamp(V::zero(), V::one()) }
    }
    fn clamp_m1_1(self) -> Self
    {
        Ratio { dimension: PhantomData, units: PhantomData, value: self.value.clamp(-V::one(), V::one()) }
    }
}

impl<V: BackingField> [Debug] for LengthLocalIsometry2<V>
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LengthLocalIsometry2")
            .field("offset", &self.offset)
            .field("view_angle", &self.view_angle.get::<degree>())
            .finish()
    }
}

impl<V: BackingField> [Debug] for LengthGlobalIsometry2<V>
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LengthGlobalIsometry2")
            .field("offset", &self.offset)
            .field("view_angle", &self.view_angle.get::<degree>())
            .finish()
    }
}
}

pub trait AngleExt: Sized {
    fn norm_pi_pi(self) -> Self;
    fn midpoint(&self, other: Self) -> Self;
    fn closest_angle_to_range(&self, best_range: Range<Self>) -> Self;
}

pub trait RatioExt: Sized {
    fn clamp_0_1(self) -> Self;
    fn clamp_m1_1(self) -> Self;
}

pub trait FloatToFloat<Target> {
    fn cast(self) -> Target;
}

impl FloatToFloat<f64> for f64 {
    fn cast(self) -> f64 {
        self
    }
}

impl FloatToFloat<f64> for f32 {
    fn cast(self) -> f64 {
        self as f64
    }
}

impl FloatToFloat<f32> for f64 {
    fn cast(self) -> f32 {
        self as f32
    }
}

impl FloatToFloat<f32> for f32 {
    fn cast(self) -> f32 {
        self as f32
    }
}

where_backingfield! {
pub trait QuantityTofExt<V: BackingField, [D]>
[where
    D: uom::si::Dimension + ?Sized,]
{
    where_backingfield!{
    fn to_f<W: BackingField>(self) -> Quantity<D, uom::si::SI<W>, W> [ where V: FloatToFloat<W> ];
    }
}


impl<V: BackingField, [D]> [QuantityTofExt<V, D>] for Quantity<D, uom::si::SI<V>, V>
    [where
    D: uom::si::Dimension + ?Sized]
{
    where_backingfield! {
    fn to_f<W: BackingField>(self) -> Quantity<D, uom::si::SI<W>, W> [ where V: FloatToFloat<W> ] {
        Quantity {
            dimension: PhantomData,
            units: PhantomData,
            value: <V as FloatToFloat<W>>::cast(self.value),
        }
    }
    }
}

pub trait QuantityNumExt<V: BackingField, [D]>
[where
    D: uom::si::Dimension + ?Sized,]
{
    fn rem_euclid(self, other: Self) -> Self;
    fn clamp(self, min: Self, max: Self) -> Self;
}

impl<V: BackingField, [D]> [QuantityNumExt<V, D>] for Quantity<D, uom::si::SI<V>, V>
    [where
    D: uom::si::Dimension + ?Sized]
{
    fn rem_euclid(self, other: Self) -> Self {
        Quantity {
            dimension: PhantomData,
            units: PhantomData,
            value: V::rem_euclid(self.value, other.value)
        }
    }

    fn clamp(self, min: Self, max: Self) -> Self
    {
        Quantity {
            dimension: PhantomData,
            units: PhantomData,
            value: V::clamp(self.value, min.value, max.value)
        }
    }
}
}
