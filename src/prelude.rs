use std::marker::PhantomData;

pub use crate::algtools::{
    AccelerationVector3, LengthPoint2, LengthPoint3, QuantityTofExt, VelocityVector3,
};
pub use crate::algtools::{SpringRate, SpringRatePerTime};
use crate::BackingField;
pub use nalgebra::Point2 as NAlgPoint2;
pub use nalgebra::Point3 as NAlgPoint3;
pub use nalgebra::Vector2 as NAlgVector2;
pub use nalgebra::Vector3 as NAlgVector3;
pub use uom::si::acceleration::meter_per_second_squared;
pub use uom::si::angle::radian;
pub use uom::si::angular_velocity::radian_per_second;
pub use uom::si::angular_velocity::revolution_per_minute;
pub type Acceleration<V: BackingField> = uom::si::acceleration::Acceleration<uom::si::SI<V>, V>;
pub type Area<V: BackingField> = uom::si::area::Area<uom::si::SI<V>, V>;
pub type Angle<V: BackingField> = uom::si::angle::Angle<uom::si::SI<V>, V>;
pub type AngularVelocity<V: BackingField> =
    uom::si::angular_velocity::AngularVelocity<uom::si::SI<V>, V>;
pub type Force<V: BackingField> = uom::si::force::Force<uom::si::SI<V>, V>;
pub type Mass<V: BackingField> = uom::si::mass::Mass<uom::si::SI<V>, V>;
pub type Power<V: BackingField> = uom::si::power::Power<uom::si::SI<V>, V>;
pub type Pressure<V: BackingField> = uom::si::pressure::Pressure<uom::si::SI<V>, V>;
pub type Ratio<V: BackingField> = uom::si::ratio::Ratio<uom::si::SI<V>, V>;
pub type Temperature<V: BackingField> =
    uom::si::thermodynamic_temperature::ThermodynamicTemperature<uom::si::SI<V>, V>;
pub type Time<V: BackingField> = uom::si::time::Time<uom::si::SI<V>, V>;
pub type Torque<V: BackingField> = uom::si::torque::Torque<uom::si::SI<V>, V>;
pub type Length<V: BackingField> = uom::si::length::Length<uom::si::SI<V>, V>;
pub type Velocity<V: BackingField> = uom::si::velocity::Velocity<uom::si::SI<V>, V>;
pub type Volume<V: BackingField> = uom::si::volume::Volume<uom::si::SI<V>, V>;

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
pub type Rotation2<V: BackingField> = nalgebra::geometry::Rotation2<V>;
pub type Rotation3<V: BackingField> = nalgebra::geometry::Rotation3<V>;
/*pub const QUARTER_TURN_ANGLE: f32 = std::f32::consts::FRAC_PI_2;
pub const QUARTER_TURN_ANGLE64: f64 = std::f64::consts::FRAC_PI_2;
pub const QUARTER_TURN_MATRIX: nalgebra::Matrix2<f32> =
    nalgebra::Matrix2::new(0f32, -1f32, 0f32, 1f32);
pub const QUARTER_TURN_MATRIX64: nalgebra::Matrix2<f64> =
    nalgebra::Matrix2::new(0f64, -1f64, 0f64, 1f64);
pub const QUARTER_TURN_ROTATION: nalgebra::Rotation2<f32> =
    nalgebra::Rotation2::from_matrix_unchecked(QUARTER_TURN_MATRIX);
pub const QUARTER_TURN_ROTATION64: nalgebra::Rotation2<f64> =
    nalgebra::Rotation2::from_matrix_unchecked(QUARTER_TURN_MATRIX64);*/
pub const RATIO_ONE_32: Ratio<f32> = Ratio {
    dimension: PhantomData,
    units: PhantomData,
    value: 1.0f32,
};
pub const RATIO_ONE_64: Ratio<f64> = Ratio {
    dimension: PhantomData,
    units: PhantomData,
    value: 1.0f64,
};
