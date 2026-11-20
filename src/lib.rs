pub mod algtools;
pub mod c_api;
pub mod ffi;
pub mod module;
pub mod prelude;
pub mod robot;
pub mod robottools;
//mod tgf;
//mod tgfxml;

pub trait BackingField:
    nalgebra::Scalar
    + num_traits::Float
    + num_traits::Signed
    + std::ops::Neg<Output = Self>
    + nalgebra::SimdRealField<Element = Self>
    + uom::Conversion<Self>
where
    uom::si::length::meter: uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::angle::radian: uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::angle::degree: uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::mass::kilogram: uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::time::second: uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::velocity::meter_per_second:
        uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::acceleration::meter_per_second_squared:
        uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::electric_current::ampere:
        uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::amount_of_substance::mole:
        uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
    uom::si::luminous_intensity::candela:
        uom::Conversion<Self, T = <Self as uom::Conversion<Self>>::T>,
{
    type SI: uom::si::Units<
            Self,
            length = uom::si::length::meter,
            mass = uom::si::mass::kilogram,
            time = uom::si::time::second,
            electric_current = uom::si::electric_current::ampere,
            thermodynamic_temperature = uom::si::thermodynamic_temperature::kelvin,
            amount_of_substance = uom::si::amount_of_substance::mole,
            luminous_intensity = uom::si::luminous_intensity::candela,
        > + ?Sized;

    const PI: Self;
    const TAU: Self;
    fn midpoint(self, other: Self) -> Self;
    fn rem_euclid(self, modd: Self) -> Self;
}

impl BackingField for f32 {
    type SI = uom::si::SI<Self>;
    const PI: Self = std::f32::consts::PI;
    const TAU: Self = std::f32::consts::TAU;

    fn midpoint(self, other: Self) -> Self {
        Self::midpoint(self, other)
    }
    fn rem_euclid(self, modd: Self) -> Self {
        self.rem_euclid(modd)
    }
}
impl BackingField for f64 {
    type SI = uom::si::SI<Self>;
    const PI: Self = std::f64::consts::PI;
    const TAU: Self = std::f64::consts::TAU;
    fn midpoint(self, other: Self) -> Self {
        Self::midpoint(self, other)
    }
    fn rem_euclid(self, modd: Self) -> Self {
        self.rem_euclid(modd)
    }
}
