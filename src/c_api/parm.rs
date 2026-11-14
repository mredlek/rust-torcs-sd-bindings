use uom::si::{angular_velocity::radian_per_second, pressure::pascal};

use crate::{c_api::car::{CarCorner, CarEnd}, prelude::*};
use std::{
    borrow::Cow, ffi::{CStr, CString, c_void}, marker::PhantomData, os::unix::ffi::OsStrExt, path::Path,
};

pub struct Parm<PathRoot: ParmPath + Default>(*mut c_void, PhantomData<PathRoot>);

pub trait ParmPath {
    type Root: ParmPath + Default;
    fn build_cstr(&self, s: &mut String);
}

pub struct ParmWithPath<'this, Root, Path>
    where Root: ParmPath<Root = Root> + Default,
        Path: ParmPath<Root = Root>
{
    parm: &'this Parm<Root>,
    path: Path
}

pub trait TorcsUnit
{
    fn from_unit(val: Self) -> f32;
    fn to_unit(val: f32) -> Self;
    const TORCS_NAME: &'static CStr;
}

pub trait SectionName
{
    fn section_name(&self) -> &'static str;
}

#[derive(Copy, Clone, Debug)]
struct XmlCarModelCarCorner(CarCorner);

impl SectionName for XmlCarModelCarCorner
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarCorner::FrontRight => "Front Right Wheel",
            CarCorner::FrontLeft => "Front Left Wheel",
            CarCorner::RearRight => "Rear Right Wheel",
            CarCorner::RearLeft => "Rear Left Wheel",
        }
    }
}

impl From<CarCorner> for XmlCarModelCarCorner
{
    fn from(value: CarCorner) -> Self {
        Self(value)
    }
}
#[derive(Copy, Clone, Debug)]
struct XmlCarModelSuspensionCarCorner(CarCorner);

impl SectionName for XmlCarModelSuspensionCarCorner
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarCorner::FrontRight => "Front Right Suspension",
            CarCorner::FrontLeft => "Front Left Suspension",
            CarCorner::RearRight => "Rear Right Suspension",
            CarCorner::RearLeft => "Rear Left Suspension",
        }
    }
}

impl From<CarCorner> for XmlCarModelSuspensionCarCorner
{
    fn from(value: CarCorner) -> Self {
        Self(value)
    }
}
#[derive(Copy, Clone, Debug)]
struct XmlCarModelBrakeCarCorner(CarCorner);

impl SectionName for XmlCarModelBrakeCarCorner
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarCorner::FrontRight => "Front Right Brake",
            CarCorner::FrontLeft => "Front Left Brake",
            CarCorner::RearRight => "Rear Right Brake",
            CarCorner::RearLeft => "Rear Left Brake",
        }
    }
}

impl From<CarCorner> for XmlCarModelBrakeCarCorner
{
    fn from(value: CarCorner) -> Self {
        Self(value)
    }
}
#[derive(Copy, Clone, Debug)]
struct XmlCarModelWingCarEnd(CarEnd);

impl SectionName for XmlCarModelWingCarEnd
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Wing",
            CarEnd::Rear => "Rear Wing"
        }
    }
}

impl From<CarEnd> for XmlCarModelWingCarEnd
{
    fn from(value: CarEnd) -> Self {
        Self(value)
    }
}

#[derive(Copy, Clone, Debug)]
struct XmlCarModelAxelCarEnd(CarEnd);

impl SectionName for XmlCarModelAxelCarEnd
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Axle",
            CarEnd::Rear => "Rear Axle"
        }
    }
}

impl From<CarEnd> for XmlCarModelAxelCarEnd
{
    fn from(value: CarEnd) -> Self {
        Self(value)
    }
}
#[derive(Copy, Clone, Debug)]
struct XmlCarModelDifferentialCarEnd(CarEnd);

impl SectionName for XmlCarModelDifferentialCarEnd
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Differential",
            CarEnd::Rear => "Rear Differential"
        }
    }
}

impl From<CarEnd> for XmlCarModelDifferentialCarEnd
{
    fn from(value: CarEnd) -> Self {
        Self(value)
    }
}

#[derive(Copy, Clone, Debug)]
struct XmlCarModelAntiRollBarCarEnd(CarEnd);

impl SectionName for XmlCarModelAntiRollBarCarEnd
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Anti-Roll Bar",
            CarEnd::Rear => "Rear Anti-Roll Bar"
        }
    }
}

impl From<CarEnd> for XmlCarModelAntiRollBarCarEnd
{
    fn from(value: CarEnd) -> Self {
        Self(value)
    }
}


impl TorcsUnit for uom::si::f32::Length {
    fn from_unit(val: Self) -> f32 { val.get::<meter>() }
    fn to_unit(val: f32 ) -> Self { Self::new::<meter>(val) }
    const TORCS_NAME: &'static CStr = c"m";
}
impl TorcsUnit for uom::si::f32::Mass {
    fn from_unit(val: Self) -> f32 { val.get::<kilogram>() }
    fn to_unit(val: f32) -> Self { Self::new::<kilogram>(val) }
    const TORCS_NAME: &'static CStr = c"kg";
}

impl TorcsUnit for uom::si::f32::Time{
    fn from_unit(val: Self) -> f32 { val.get::<second>() }
    fn to_unit(val: f32) -> Self { Self::new::<second>(val) }
    const TORCS_NAME: &'static CStr = c"s";
}
impl TorcsUnit for uom::si::f32::Torque{
    fn from_unit(val: Self) -> f32 { val.get::<newton_meter>() }
    fn to_unit(val: f32) -> Self { Self::new::<newton_meter>(val) }
    const TORCS_NAME: &'static CStr = c"N.m";
}

impl TorcsUnit for uom::si::f32::Pressure{
    fn from_unit(val: Self) -> f32 { val.get::<pascal>() }
    fn to_unit(val: f32) -> Self { Self::new::<pascal>(val) }
    const TORCS_NAME: &'static CStr = c"Pa";
}

impl TorcsUnit for uom::si::f32::Angle{
    fn from_unit(val: Self) -> f32 { val.get::<radian>() }
    fn to_unit(val: f32) -> Self { Self::new::<radian>(val) }
    const TORCS_NAME: &'static CStr = c"rad";
}
impl TorcsUnit for uom::si::f32::Velocity{
    fn from_unit(val: Self) -> f32 { val.get::<meter_per_second>() }
    fn to_unit(val: f32) -> Self { Self::new::<meter_per_second>(val) }
    const TORCS_NAME: &'static CStr = c"m/s";
}
impl TorcsUnit for uom::si::f32::AngularVelocity {
    fn from_unit(val: Self) -> f32 { val.get::<radian_per_second>() }
    fn to_unit(val: f32) -> Self { Self::new::<radian_per_second>(val) }
    const TORCS_NAME: &'static CStr = c"rad/s";
}
impl TorcsUnit for uom::si::f32::Volume{
    fn from_unit(val: Self) -> f32 { val.get::<liter>() }
    fn to_unit(val: f32) -> Self { Self::new::<liter>(val) }
    const TORCS_NAME: &'static CStr = c"l";
}
impl TorcsUnit for uom::si::f32::MomentOfInertia{
    fn from_unit(val: Self) -> f32 { val.get::<uom::si::moment_of_inertia::kilogram_square_meter>() }
    fn to_unit(val: f32) -> Self { Self::new::<uom::si::moment_of_inertia::kilogram_square_meter>(val) }
    const TORCS_NAME: &'static CStr = c"kg.m2";
}
impl TorcsUnit for uom::si::f32::Ratio{
    fn from_unit(val: Self) -> f32 { val.get::<uom::si::ratio::percent>() }
    fn to_unit(val: f32) -> Self { Self::new::<uom::si::ratio::percent>(val) }
    const TORCS_NAME: &'static CStr = c"%";
}

impl TorcsUnit for uom::si::f32::Area{
    fn from_unit(val: Self) -> f32 { val.get::<uom::si::area::square_meter>() }
    fn to_unit(val: f32) -> Self { Self::new::<uom::si::area::square_meter>(val) }
    const TORCS_NAME: &'static CStr = c"m2";
}

impl TorcsUnit for crate::algtools::SpringRate {
    fn from_unit(val: Self) -> f32 { (val * Length::new::<uom::si::length::meter>(1.0f32)).get::<uom::si::force::newton>() }
    fn to_unit(val: f32) -> Self { Force::new::<newton>(val) / Length::new::<meter>(1.0f32) }
    const TORCS_NAME: &'static CStr = c"N/m";
}

impl TorcsUnit for crate::algtools::SpringRatePerTime {
    fn from_unit(val: Self) -> f32 { (val * Length::new::<uom::si::length::meter>(1.0f32) * Time::new::<uom::si::time::second>(1.0f32)).get::<uom::si::force::newton>() }
    fn to_unit(val: f32) -> Self { Force::new::<newton>(val) / Length::new::<meter>(1.0f32) / Time::new::<second>(1.0f32) }
    const TORCS_NAME: &'static CStr = c"N/m/s";
}

impl<Root: ParmPath<Root = Root> + Default> Parm<Root>
{
    pub fn with_path<'parm>(&'parm self) -> ParmWithPath<'parm, Root, Root>
    {
        ParmWithPath { parm: self, path: Root::default() }
    }
}

pub struct PathNumber<'this, R: ParmPath + Default, P: ParmPath<Root = R>> { path: &'this P, key: &'static CStr, root: PhantomData<R> }
pub struct PathUnit<'this, R: ParmPath + Default, P: ParmPath<Root = R>, U: TorcsUnit> { path: &'this P, key: &'static CStr, unit: PhantomData<U>, root: PhantomData<R> }
pub struct PathString<'this, R: ParmPath + Default, P: ParmPath<Root = R>> { path: &'this P, key: &'static CStr, root: PhantomData<R> }
pub struct ParmPathNumber<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>> { parm: &'parm Parm<R>, path: PathNumber<'path, R, P> }
pub struct ParmPathUnit<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>, U: TorcsUnit> { parm: &'parm Parm<R>, path: PathUnit<'path, R, P, U> }
pub struct ParmPathString<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>> { parm: &'parm Parm<R>, path: PathString<'path, R, P> }

impl<'this, R: ParmPath + Default, P: ParmPath<Root = R>> PathNumber<'this, R, P> 
{
    pub fn get(&self, parm: &Parm<R>, def: f32) -> f32
    {
        let mut path = String::new();
        self.path.build_cstr(&mut path);
        let path = CString::new(path).expect("Path does'n contain 0 characters");
        parm.get_num_raw(path.as_c_str(), self.key, def)
    }
}
impl<'this, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>, U: TorcsUnit> PathUnit<'this, R, P, U> 
{
    pub fn get(&self, parm: &Parm<R>, def: U) -> U
    {
        let mut path = String::new();
        self.path.build_cstr(&mut path);
        let path = CString::new(path).expect("Path does'n contain 0 characters");
        <U as TorcsUnit>::to_unit(parm.get_num_raw(path.as_c_str(), self.key, <U as TorcsUnit>::from_unit(def)))
    }
}
impl<'this, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>> PathString<'this, R, P> 
{
    pub fn get<'a>(&self, parm: &'a Parm<R>, def: &'a CStr) -> Cow<'a, str>
    {
        let mut path = String::new();
        self.path.build_cstr(&mut path);
        let path = CString::new(path).expect("Path does'n contain 0 characters");
        parm.get_str_raw(path.as_c_str(), self.key, def)
    }
}

impl<'parm, 'path, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>> ParmPathNumber<'parm, 'path, R, P>
{
    pub fn get<'get>(&'get self, def: f32) -> f32
    {
        self.path.get(self.parm, def)
    }
}
impl<'parm, 'path, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>, U: TorcsUnit>  ParmPathUnit<'parm, 'path, R, P, U>
{
    pub fn get<'get>(&'get self, def: U) -> U
    {
        self.path.get(self.parm, def)
    }
}
impl<'parm, 'path, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>> ParmPathString<'parm, 'path, R, P>
{
    pub fn get<'get>(&'get self, def: &'get CStr) -> Cow<'get, str>
    {
        self.path.get(self.parm, def)
    }
}

macro_rules! xmlfile {
    (root($structname:ident, $inner:tt)) => {
        #[derive(Clone, Debug, Default)]
        pub struct $structname;
        impl ParmPath for $structname
        {
            type Root = Self;
            fn build_cstr(&self, _s:&mut String)
            {
            }
        }
        
        xmlfile!(imp root: $structname, section($structname, $inner));
    };
    (def root: $root:ident, parent: $parent:ident, section($name:ident, $xmlname:literal, { $( $innerfnname:ident: $inner_kind:ident $inner:tt),* } )) => {
        #[derive(Clone, Debug)]
        pub struct $name {
            parent: $parent
        }
        impl ParmPath for $name
        {
            type Root = <$parent as ParmPath>::Root;
            fn build_cstr(&self, s: &mut String)
            {
                self.parent.build_cstr(s);
                if s.is_empty() {
                    s.push('/');
                }
                s.push_str($xmlname)
            }
        }
    };
    (def root: $root:ident, parent: $parent:ident, enum($name:ident, $enumty:ty, { $( $innerfnname:ident: $inner_kind:ident $inner:tt),* } )) => {
        #[derive(Clone, Debug)]
        pub struct $name {
            parent: $parent,
            path: $enumty
        }
        impl ParmPath for $name
        {
            type Root = <$parent as ParmPath>::Root;
            fn build_cstr(&self, s: &mut String)
            {
                self.parent.build_cstr(s);
                if s.is_empty() {
                    s.push('/');
                }
                s.push_str(self.path.section_name())
            }
        }
    };
    (def root: $root:ident, parent: $parent:ident, list($name:ident, $xmlname:literal, $start:literal..)) => {
        #[derive(Clone, Debug)]
        pub struct $name {
            index: usize,
            parent: $parent
        }
        impl ParmPath for $name
        {
            fn build_cstr(&self, s: &mut String)
            {
                self.parent.build_cstr(s);
                if s.is_empty() {
                    s.push('/');
                }
                s.push_str($xmlname);
                s.push('/');
                s.push_str(self.index.to_string().as_str());
            }

            type Root = <$parent as ParmPath>::Root;
        }
    };
    (imp root: $root:ident, section($structname:ident, { $($inner_name:ident: $inner_kind:ident $inner:tt ),* })) => {
        impl $structname 
        {
            $(
                xmlfile!(implitem, root: $root, fnname: $inner_name, $inner_kind $inner);
            )*
        }
        impl<'parm> ParmWithPath<'parm, $root, $structname>
        {
            $(
                xmlfile!(impl_parm_item, root: $root, fnname: $inner_name, structname: $structname, $inner_kind $inner);
            )*
        }
        $(
            xmlfile!(defitem, root: $root, parent: $structname, fnname: $inner_name, $inner_kind $inner);
        )*
    };
    (imp root: $root:ident, enum($structname:ident, { $($inner_name:ident: $inner_kind:ident $inner:tt ),* })) => {
        impl $structname 
        {
            $(
                xmlfile!(implitem, root: $root, fnname: $inner_name, $inner_kind $inner);
            )*
        }
        impl<'parm> ParmWithPath<'parm, $root, $structname>
        {
            $(
                xmlfile!(impl_parm_item, root: $root, fnname: $inner_name, structname: $structname, $inner_kind $inner);
            )*
        }
        $(
            xmlfile!(defitem, root: $root, parent: $structname, fnname: $inner_name, $inner_kind $inner);
        )*
    };
    (imp root: $root:ident, list($structname:ident, { $($inner_name:ident: $inner_kind:ident $inner:tt ),* })) => {
        impl $structname 
        {
            $(
                xmlfile!(implitem, root: $root, fnname: $inner_name, $inner_kind $inner);
            )*
        }
        $(
            xmlfile!(defitem, root:$root, parent: $structname, fnname: $inner_name, $inner_kind $inner);
        )*
    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, number($xmlname:literal)) => {};
    (implitem, root: $root:ident, fnname: $fnname:ident, number($xmlname:literal)) => {
        pub fn $fnname<'a>(&'a self) -> PathNumber<'a, $root, Self>
        {
            PathNumber { path: self, key: $xmlname, root: PhantomData }
        }

    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, number($xmlname:literal)) => {
        pub fn $fnname<'a>(&'a self) -> ParmPathNumber<'parm, 'a, $root, $structname>
        {
            ParmPathNumber { parm: self.parm, path: self.path.$fnname() }
        }

    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, number($unit:ty, $xmlname:literal)) => {};
    (implitem, root: $root:ident, fnname: $fnname:ident, number($unit:ty, $xmlname:literal)) => {
        pub fn $fnname<'a>(&'a self) -> PathUnit<'a, $root, Self, $unit>
        {
            PathUnit { path: self, key: $xmlname, unit: PhantomData, root: PhantomData }
        }

    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, number($unit:ty, $xmlname:literal)) => {
        pub fn $fnname<'a>(&'a self) -> ParmPathUnit<'parm, 'a, $root, $structname, $unit>
        {
            ParmPathUnit { parm: self.parm, path: self.path.$fnname() }
        }

    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, string($xmlname:literal)) => {};
    (implitem, root: $root:ident, fnname: $fnname:ident, string($xmlname:literal)) => {
        pub fn $fnname<'a>(&'a self) -> PathString<'a, $root, Self>
        {
            PathString { path: self, key: $xmlname, root: PhantomData }
        }

    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, string($xmlname:literal)) => {
        pub fn $fnname<'a>(&'a self) -> ParmPathString<'parm, 'a, $root, $structname>
        {
            ParmPathString { parm: self.parm, path: self.path.$fnname() }
        }

    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, section($innerty:ident, $xmlname:literal, $inner:tt)) => {
        xmlfile!(def root: $root, parent: $parent, section($innerty, $xmlname, $inner));
        xmlfile!(imp root: $root, section($innerty, $inner));
    };
    (implitem, root: $root:ident, fnname: $fnname:ident, section($innerty:ident, $xmlname:literal, $inner:tt)) => {
        pub fn $fnname(self) -> $innerty
        {
            $innerty { parent: self }
        }
    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, section($innerty:ident, $xmlname:literal, $inner:tt)) => {
        pub fn $fnname(self) -> ParmWithPath<'parm, $root, $innerty>
        {
            ParmWithPath { parm: self.parm, path: self.path.$fnname() }
        }
    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, enum($innerty:ident, $enum:ty, $inner:tt)) => {
        xmlfile!(def root: $root, parent: $parent, enum($innerty, $enum, $inner));
        xmlfile!(imp root: $root, enum($innerty, $inner));
    };
    (implitem, root: $root:ident, fnname: $fnname:ident, enum($innerty:ident, $enum:ty, $inner:tt)) => {
        pub fn $fnname(self, path: impl Into<$enum>) -> $innerty
        {
            $innerty { parent: self, path: path.into() }
        }
    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, enum($innerty:ident, $enum:ty, $inner:tt)) => {
        pub fn $fnname(self, val: impl Into<$enum>) -> ParmWithPath<'parm, $root, $innerty>
        {
            ParmWithPath { parm: self.parm, path: self.path.$fnname(val) }
        }
    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, list($innerty:ident, $xmlname:literal, $xmlstart:literal.., $inner:tt)) => {
        xmlfile!(def root: $root, parent: $parent, list($innerty, $xmlname, $xmlstart..));
        xmlfile!(imp root: $root, list($innerty, $inner));
    };
    (implitem, root: $root:ident, fnname: $fnname:ident, list($innerty:ident, $xmlname:literal, $xmlstart:literal.., $inner:tt)) => {
        pub fn $fnname(self, index: usize) -> $innerty
        {
            $innerty { parent: self, index }
        }
    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, list($innerty:ident, $xmlname:literal, $xmlstart:literal.., $inner:tt)) => {
        pub fn $fnname(self, index: usize) -> ParmWithPath<'parm, $root, $innerty>
        {
            ParmWithPath { parm: self.parm, path: self.path.$fnname(index) }
        }
    };
}

xmlfile!(root(XmlCarModel, 
    { 
        graphic: section(XmlCarModelGraphic, "Graphic", {
            wheel_texture: string(c"wheel texture"),
            shadow_texture: string(c"shador texture"),
            tachometer_texture: string(c"shador texture"),
            tachometer_min_value: number(uom::si::f32::AngularVelocity, c"tachometer min value"),
            tachometer_max: number(uom::si::f32::AngularVelocity, c"tachometer max value"),
            speedometer_texture: string(c"speedometer texture"),
            speedometer_min_value: number(uom::si::f32::Velocity, c"speedometer min value"),
            speedometer_max_value: number(uom::si::f32::Velocity, c"speedometer max value"),
            ranges: list(XmlCarModelRanges, "Ranges", 1.., {
                theshold: number(c"treshold"),
                car: string(c"car"),
                wheels: string(c"wheels")
            })
        }),
        car: section(XmlCarModelCar, "Car", {
            category: string(c"category"),
            body_length: number(uom::si::f32::Length, c"body length"),
            body_width: number(uom::si::f32::Length, c"body width"),
            body_height: number(uom::si::f32::Length, c"body height"),
            overall_length: number(uom::si::f32::Length, c"overall length"),
            overall_width: number(uom::si::f32::Length, c"overall width"),
            mass: number(uom::si::f32::Mass, c"mass"),
            gc_height: number(uom::si::f32::Length, c"GC height"),
            front_rear_weight_repartition: number(c"front-rear weight repartition"),
            front_right_left_weight_repartition: number(c"front right-left weight repartition"),
            rear_right_left_weight_repartition: number(c"rear right-left weight repartition"),
            mass_repartition_coefficient: number(c"mass repartition coefficient"),
            fuel_tank: number(uom::si::f32::Volume, c"fuel tank"),
            initial_fuel: number(uom::si::f32::Volume, c"initial fuel")
        }),
        aerodynamics: section(XmlCarModelAerodynamics, "Aerodynamics", {
			cx: number(c"Cx"),
			front_area: number(uom::si::f32::Area, c"front area"),
			front_clift: number(c"front Clift"),
			rear_clift: number(c"rear Clift")
		}),
        clutch: section(XmlCarModelClutch, "Clutch", {
            inertia: number(uom::si::f32::MomentOfInertia, c"inertia")
        }),
        gearbox: section(XmlCarModelGearbox, "Gearbox", {
            shift_time: number(uom::si::f32::Time, c"shift time"),
            gears: list(XmlCarModelGearboxGears, "gears", 1..,{
                ratio: number(c"ratio"),
                inertia: number(c"inertia"),
                efficiency: number(c"efficiency")
            })
        }),
        engine: section(XmlCarModelEngine, "Engine", {
            revs_maxi: number(uom::si::f32::AngularVelocity, c"revs maxi"),
            revs_limiter: number(uom::si::f32::AngularVelocity, c"revs limiter"),
            tickover: number(uom::si::f32::AngularVelocity, c"tickover"),
            fuel_cons_factor: number(c"fuel cons factor"),
            turbo: string(c"turbo"),
            turbo_rpm: number(uom::si::f32::AngularVelocity, c"turbo rpm"),
            turbo_factor: number(c"turbo factor"),
            turbo_lag: number(c"turbo lag")
,           data_points: list(XmlCarModelEngineDataPoints, "data points", 1.., {
                rpm: number(uom::si::f32::AngularVelocity, c"rpm"),
                tq: number(uom::si::f32::Torque, c"Tq")
            })
        }),
        drivetrain: section(XmlCarModelDrivetrain, "Drivetrain", {
            _type: string(c"type"),
            inertia: number(uom::si::f32::MomentOfInertia, c"inertia")
        }),
        steer: section(XmlCarModelSteer, "Steer", {
            steer_lock: number(uom::si::f32::Angle, c"steer lock"),
            max_steer_speed: number(uom::si::f32::AngularVelocity, c"max steer speed")
        }),
        brake_system: section(XmlCarModelBrakeSystem, "Brake System", {
            front_rear_brake_repartition: number(c"front-rear brake repartition"),
            max_pressure: number(uom::si::f32::Pressure, c"max pressure")
        }),
        axle: enum(XmlCarModelAxle, XmlCarModelAxelCarEnd, {
                        xpos: number(c"xpos"),
                        inertia: number(uom::si::f32::MomentOfInertia, c"inertia"),
                        roll_center_height: number(uom::si::f32::Length, c"roll center height"),
                        spring: number(crate::algtools::SpringRate, c"spring"),
                        suspension_course: number(uom::si::f32::Length, c"suspension course"),
                        slow_bump: number(crate::algtools::SpringRatePerTime, c"slow bump"),
                        slow_rebound: number(crate::algtools::SpringRatePerTime, c"slow rebound")
                }),
        differential: enum(XmlCarModelDifferential, XmlCarModelDifferentialCarEnd, {
                _type: string(c"type"),
                inertia: number(uom::si::f32::MomentOfInertia, c"inertia"),
                ratio: number(c"ratio"),
                efficiency: number(c"efficiency"),
                max_slip_bias: number(c"max slip bias"),
                locking_input_torque: number(c"locking input torque"),
                locking_brake_input_torque: number(c"locking brake input torque")
        }),
        wheel: enum(XmlCarModelWheelPath, XmlCarModelCarCorner, {
            rim_diameter: number(uom::si::f32::Length, c"rim diameter"),
            tire_width: number(uom::si::f32::Length, c"tire width"),
            tire_height_width_ratio: number(c"tire height-width ratio"),
            inertia: number(uom::si::f32::MomentOfInertia, c"inertia"),
            ride_height: number(uom::si::f32::Length, c"ride height"),
            toe: number(uom::si::f32::Angle, c"toe"),
            camber: number(uom::si::f32::Angle, c"camber"),
            stiffness: number(uom::si::f32::Length, c"stiffness"),
            dynamic_friction: number(uom::si::f32::Ratio, c"dynamic friction"),
            mu: number(c"mu")
        }),
        wing: enum(XmlCarModelWing, XmlCarModelWingCarEnd, {
			area: number(/* uom::si::f32:: m2, */c"area"),
			angle: number(/* uom::si::f32:: deg, */c"angle"),
			xpos: number(uom::si::f32::Length, c"xpos"),
			zpos: number(uom::si::f32::Length, c"zpos")
		}),
        anti_roll_bar: enum(XmlCarModelAntiRollBar, XmlCarModelAntiRollBarCarEnd, {
                spring: number(crate::algtools::SpringRate, c"spring")
        }),
        suspension: enum(XmlCarModelSuspension, XmlCarModelSuspensionCarCorner, {
			spring: number(crate::algtools::SpringRate, c"spring"),
			suspension_course: number(uom::si::f32::Length, c"suspension course"),
			bellcrank: number(c"bellcrank"),
			packers: number(uom::si::f32::Length, c"packers")
		}),
        brake: enum(XmlCarModelRearLeftBrake, XmlCarModelBrakeCarCorner, {
			disk_diameter: number(uom::si::f32::Length, c"disk diameter"),
			piston_area: number(uom::si::f32::Area, c"piston area"),
			mu: number(c"mu"),
			inertia: number(uom::si::f32::MomentOfInertia, c"inertia")
		})

    }));

impl<PathRoot> Parm<PathRoot>
    where PathRoot: ParmPath + Default
{
    pub(crate) unsafe fn from_ptr(ptr: *mut c_void) -> Self
    {
        assert!(!ptr.is_null());
        Parm(ptr, PhantomData)
    }
    pub fn read(path: &impl AsRef<Path>, mode: i32) -> Result<Self, ()> {
        let ptr = unsafe {
            crate::ffi::GfParmReadFile(
                path.as_ref().as_os_str().as_bytes().as_ptr() as *const i8,
                mode,
            )
        };
        if ptr.is_null() {
            Err(())
        } else {
            Ok(Self(ptr, PhantomData))
        }
    }

    pub fn name(&self) -> &CStr {
        unsafe { CStr::from_ptr(crate::ffi::GfParmGetName(self.0)) }
    }
    pub fn filename(&self) -> &CStr {
        unsafe { CStr::from_ptr(crate::ffi::GfParmGetFileName(self.0)) }
    }
    fn get_str_raw<'this>(
        &'this self,
        path: &CStr,
        key: &CStr,
        def: &'this CStr,
    ) -> Cow<'this, str> {
        unsafe {
            CStr::from_ptr(crate::ffi::GfParmGetStr(
                self.0,
                path.as_ptr(),
                key.as_ptr(),
                def.as_ptr(),
            ))
            .to_string_lossy()
        }
    }
    fn get_cur_str_raw<'this>(
        &'this self,
        path: &'this CStr,
        key: &'static CStr,
        def: &'this CStr,
    ) -> Cow<'this, str> {
        unsafe {
            CStr::from_ptr(crate::ffi::GfParmGetCurStr(
                self.0,
                path.as_ptr(),
                key.as_ptr(),
                def.as_ptr(),
            ))
            .to_string_lossy()
        }
    }

    fn get_num_raw<'this>(&'this self, path: &'this CStr, key: &'static CStr, num: f32) -> f32 {
        unsafe {
            crate::ffi::GfParmGetNum(self.0, path.as_ptr(), key.as_ptr(), std::ptr::null(), num)
        }
    }
    fn get_cur_num_raw<'this>(&'this self, path: &'this CStr, key: &'static CStr, num: f32) -> f32 {
        unsafe {
            crate::ffi::GfParmGetCurNum(self.0, path.as_ptr(), key.as_ptr(), std::ptr::null(), num)
        }
    }
    fn get_num_unit_raw<'this, Unit: TorcsUnit>(&'this self, path: &'this CStr, key: &'static CStr, num: Unit) -> Unit {
        Unit::to_unit(unsafe {
            crate::ffi::GfParmGetNum(self.0, path.as_ptr(), key.as_ptr(), Unit::TORCS_NAME.as_ptr() as *const i8, Unit::from_unit(num))
        })
    }
    fn get_cur_num_unit_raw<'this, Unit: TorcsUnit>(&'this self, path: &'this CStr, key: &'static CStr, num: Unit) -> Unit {
        Unit::to_unit(
        unsafe {
            crate::ffi::GfParmGetCurNum(self.0, path.as_ptr(), key.as_ptr(), Unit::TORCS_NAME.as_ptr() as *const i8, Unit::from_unit(num))
        }
        )
    }
}
