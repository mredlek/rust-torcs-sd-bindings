use std::marker::PhantomData;

pub use crate::algtools::{
    AccelerationVector3, Length64Point2, Length64Point3, LengthPoint2, LengthPoint3,
    QuantityFrom64Ext, QuantityTo64Ext, VelocityVector3,
};
pub use crate::algtools::{SpringRate, SpringRate64, SpringRatePerTime, SpringRatePerTime64};
pub use nalgebra::Point2 as NAlgPoint2;
pub use nalgebra::Point3 as NAlgPoint3;
pub use nalgebra::Vector2 as NAlgVector2;
pub use nalgebra::Vector3 as NAlgVector3;
pub use uom::si::acceleration::meter_per_second_squared;
pub use uom::si::angle::radian;
pub use uom::si::angular_velocity::radian_per_second;
pub use uom::si::angular_velocity::revolution_per_minute;
pub use uom::si::f32::Acceleration;
pub use uom::si::f32::Angle;
pub use uom::si::f32::AngularVelocity;
pub use uom::si::f32::Force;
pub use uom::si::f32::Length;
pub use uom::si::f32::Mass;
pub use uom::si::f32::Power;
pub use uom::si::f32::Pressure;
pub use uom::si::f32::Ratio;
pub use uom::si::f32::ThermodynamicTemperature as Temperature;
pub use uom::si::f32::Time;
pub use uom::si::f32::Torque;
pub use uom::si::f32::Velocity;
pub use uom::si::f32::Volume;
pub use uom::si::f64::Acceleration as Acceleration64;
pub use uom::si::f64::Angle as Angle64;
pub use uom::si::f64::AngularVelocity as AngularVelocity64;
pub use uom::si::f64::Force as Force64;
pub use uom::si::f64::Length as Length64;
pub use uom::si::f64::Mass as Mass64;
pub use uom::si::f64::Power as Power64;
pub use uom::si::f64::Pressure as Pressure64;
pub use uom::si::f64::Ratio as Ratio64;
pub use uom::si::f64::ThermodynamicTemperature as Temperature64;
pub use uom::si::f64::Time as Time64;
pub use uom::si::f64::Torque as Torque64;
pub use uom::si::f64::Velocity as Velocity64;
pub use uom::si::f64::Volume as Volume64;
pub use uom::si::force::newton;
pub use uom::si::length::meter;
pub use uom::si::mass::kilogram;
pub use uom::si::power::watt;
pub use uom::si::pressure::bar;
pub use uom::si::pressure::pascal;
pub use uom::si::ratio::ratio;
pub use uom::si::thermodynamic_temperature::kelvin;
pub use uom::si::time::second;
pub use uom::si::torque::newton_meter;
pub use uom::si::velocity::meter_per_second;
pub use uom::si::volume::liter;
pub type Rotation2 = nalgebra::geometry::Rotation2<f32>;
pub type Rotation2_64 = nalgebra::geometry::Rotation2<f64>;
pub type Rotation3 = nalgebra::geometry::Rotation3<f32>;
pub type Rotation3_64 = nalgebra::geometry::Rotation3<f64>;
pub const QUARTER_TURN_ANGLE: f32 = std::f32::consts::FRAC_PI_2;
pub const QUARTER_TURN_ANGLE64: f64 = std::f64::consts::FRAC_PI_2;
pub const QUARTER_TURN_MATRIX: nalgebra::Matrix2<f32> =
    nalgebra::Matrix2::new(0f32, -1f32, 0f32, 1f32);
pub const QUARTER_TURN_MATRIX64: nalgebra::Matrix2<f64> =
    nalgebra::Matrix2::new(0f64, -1f64, 0f64, 1f64);
pub const QUARTER_TURN_ROTATION: nalgebra::Rotation2<f32> =
    nalgebra::Rotation2::from_matrix_unchecked(QUARTER_TURN_MATRIX);
pub const QUARTER_TURN_ROTATION64: nalgebra::Rotation2<f64> =
    nalgebra::Rotation2::from_matrix_unchecked(QUARTER_TURN_MATRIX64);
pub const RATIO_ONE: Ratio = Ratio {
    dimension: PhantomData,
    units: PhantomData,
    value: 1.0f32,
};
