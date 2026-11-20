use strum::EnumIter;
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

pub trait XmlEnumString
{
    fn enum_string(&self) -> &'static CStr;
}

pub trait XmlEnumFromString : Sized
{
    fn from_string(cstr: &CStr) -> Option<Self>;
}

#[derive(Copy, Clone, Debug)]
pub struct XmlCarModelCarCorner<const T: u8>(CarCorner);
impl<const T: u8> From<CarCorner> for XmlCarModelCarCorner<T>
{
    fn from(value: CarCorner) -> Self {
        Self(value)
    }
}
impl XmlCarModelCarCornerConst 
{
    pub const WHEEL: u8 = 0;
    pub const SUSPENSION: u8 = 1;
    pub const BRAKE: u8 = 2;
}

#[derive(Copy, Clone, Debug)]
struct XmlCarModelCarEnd<const T: u8>(CarEnd);
impl<const T: u8> From<CarEnd> for XmlCarModelCarEnd<T>
{
    fn from(value: CarEnd) -> Self {
        Self(value)
    }
}
impl XmlCarModelCarEndConst 
{
    pub const WING: u8 = 0;
    pub const AXLE: u8 = 1;
    pub const DIFFERENTIAL: u8 = 2;
    pub const ANTIROLLBAR: u8 = 3;
}

pub struct XmlCarModelCarCornerConst;
pub struct XmlCarModelCarEndConst;
impl SectionName for XmlCarModelCarCorner<{XmlCarModelCarCornerConst::WHEEL}>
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

impl SectionName for XmlCarModelCarCorner<{XmlCarModelCarCornerConst::SUSPENSION}>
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

impl SectionName for XmlCarModelCarCorner<{XmlCarModelCarCornerConst::BRAKE}>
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


impl SectionName for XmlCarModelCarEnd<{XmlCarModelCarEndConst::WING}>
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Wing",
            CarEnd::Rear => "Rear Wing"
        }
    }
}

impl SectionName for XmlCarModelCarEnd<{XmlCarModelCarEndConst::AXLE}>
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Axle",
            CarEnd::Rear => "Rear Axle"
        }
    }
}

impl SectionName for XmlCarModelCarEnd<{XmlCarModelCarEndConst::DIFFERENTIAL}>
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Differential",
            CarEnd::Rear => "Rear Differential"
        }
    }
}

impl SectionName for XmlCarModelCarEnd<{XmlCarModelCarEndConst::ANTIROLLBAR}>
{
    fn section_name(&self) -> &'static str
    {
        match self.0 {
            CarEnd::Front => "Front Anti-Roll Bar",
            CarEnd::Rear => "Rear Anti-Roll Bar"
        }
    }
}

impl<T: strum::IntoEnumIterator + XmlEnumString> XmlEnumFromString for T
{
    fn from_string(cstr: &CStr) -> Option<Self> {
        <T as strum::IntoEnumIterator>::iter().find(|it| it.enum_string() == cstr)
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

impl TorcsUnit for crate::algtools::SpringRate<f32> {
    fn from_unit(val: Self) -> f32 { (val * Length::new::<uom::si::length::meter>(1.0f32)).get::<uom::si::force::newton>() }
    fn to_unit(val: f32) -> Self { Force::new::<newton>(val) / Length::new::<meter>(1.0f32) }
    const TORCS_NAME: &'static CStr = c"N/m";
}

impl TorcsUnit for crate::algtools::SpringRatePerTime<f32> {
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

#[derive(Copy,Clone,PartialEq,Debug,EnumIter)]
pub enum XmlCarModelTrans
{
    Front,
    Rear,
    All
}

#[derive(Copy,Clone,PartialEq,Debug, EnumIter)]
pub enum XmlCarModelDifferentialType
{
    Free,
    Spool,
    None,
    LimitedSlip,
    ViscousCoupler
}

#[derive(Copy,Clone,PartialEq,Debug, EnumIter)]
pub enum XmlCarModelLight
{
    Rear,
    Brake,
    Brake2,
    Head1,
    Head2,
    Reverse
}

impl XmlEnumString for XmlCarModelTrans {
    fn enum_string(&self) -> &'static CStr {
        match self {
            XmlCarModelTrans::Front => CStr::from_bytes_until_nul(crate::ffi::VAL_TRANS_FWD).expect("Valid cstring"),
            XmlCarModelTrans::Rear => CStr::from_bytes_until_nul(crate::ffi::VAL_TRANS_RWD).expect("Valid cstring"),
            XmlCarModelTrans::All => CStr::from_bytes_until_nul(crate::ffi::VAL_TRANS_4WD).expect("Valid cstring"),
        }
    }
}
impl XmlEnumString for XmlCarModelDifferentialType {
    fn enum_string(&self) -> &'static CStr {
        match self {
            XmlCarModelDifferentialType::Free => CStr::from_bytes_until_nul(crate::ffi::VAL_DIFF_FREE).expect("Valid cstring"),
            XmlCarModelDifferentialType::Spool => CStr::from_bytes_until_nul(crate::ffi::VAL_DIFF_SPOOL).expect("Valid cstring"),
            XmlCarModelDifferentialType::None => CStr::from_bytes_until_nul(crate::ffi::VAL_DIFF_NONE).expect("Valid cstring"),
            XmlCarModelDifferentialType::LimitedSlip => CStr::from_bytes_until_nul(crate::ffi::VAL_DIFF_LIMITED_SLIP).expect("Valid cstring"),
            XmlCarModelDifferentialType::ViscousCoupler => CStr::from_bytes_until_nul(crate::ffi::VAL_DIFF_VISCOUS_COUPLER).expect("Valid cstring"),
        }
    }
}
impl XmlEnumString for XmlCarModelLight {
    fn enum_string(&self) -> &'static CStr {
        match self {
            XmlCarModelLight::Rear => CStr::from_bytes_until_nul(crate::ffi::VAL_LIGHT_REAR).expect("Valid cstring"),
            XmlCarModelLight::Brake => CStr::from_bytes_until_nul(crate::ffi::VAL_LIGHT_BRAKE).expect("Valid cstring"),
            XmlCarModelLight::Brake2 => CStr::from_bytes_until_nul(crate::ffi::VAL_LIGHT_BRAKE2).expect("Valid cstring"),
            XmlCarModelLight::Head1 => CStr::from_bytes_until_nul(crate::ffi::VAL_LIGHT_HEAD1).expect("Valid cstring"),
            XmlCarModelLight::Head2 => CStr::from_bytes_until_nul(crate::ffi::VAL_LIGHT_HEAD2).expect("Valid cstring"),
            XmlCarModelLight::Reverse => CStr::from_bytes_until_nul(crate::ffi::VAL_LIGHT_REVERSE).expect("Valid cstring"),
        }
    }
}

pub struct PathNumber<'this, R: ParmPath + Default, P: ParmPath<Root = R>> { path: &'this P, key: &'static CStr, root: PhantomData<R> }
pub struct PathUnit<'this, R: ParmPath + Default, P: ParmPath<Root = R>, U: TorcsUnit> { path: &'this P, key: &'static CStr, unit: PhantomData<U>, root: PhantomData<R> }
pub struct PathString<'this, R: ParmPath + Default, P: ParmPath<Root = R>> { path: &'this P, key: &'static CStr, root: PhantomData<R> }
pub struct PathStringEnum<'this, R: ParmPath + Default, P: ParmPath<Root = R>, E: XmlEnumString+ XmlEnumFromString> { path: &'this P, key: &'static CStr, root: PhantomData<R>, rustenum: PhantomData<E> }
pub struct ParmPathNumber<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>> { parm: &'parm Parm<R>, path: PathNumber<'path, R, P> }
pub struct ParmPathUnit<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>, U: TorcsUnit> { parm: &'parm Parm<R>, path: PathUnit<'path, R, P, U> }
pub struct ParmPathString<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>> { parm: &'parm Parm<R>, path: PathString<'path, R, P> }
pub struct ParmPathStringEnum<'parm, 'path, R: ParmPath + Default, P: ParmPath<Root = R>, E: XmlEnumString + XmlEnumFromString> { parm: &'parm Parm<R>, path: PathStringEnum<'path, R, P, E> }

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

impl<'this, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>, E: XmlEnumString + XmlEnumFromString> PathStringEnum<'this, R, P, E> 
{
    pub fn get<'a>(&self, parm: &'a Parm<R>, def: E) -> E
    {
        let mut path = String::new();
        self.path.build_cstr(&mut path);
        let path = CString::new(path).expect("Path does'n contain 0 characters");
        <E as XmlEnumFromString>::from_string( parm.get_cstr_raw(path.as_c_str(), self.key, <E as XmlEnumString>::enum_string(&def))).unwrap_or(def)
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

impl<'parm, 'path, R: ParmPath<Root = R> + Default, P: ParmPath<Root = R>, E: XmlEnumString + XmlEnumFromString> ParmPathStringEnum<'parm, 'path, R, P, E>
{
    pub fn get<'get>(&'get self, def: E) -> E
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
    (def root: $root:ident, parent: $parent:ident, section_enum($name:ident, $section_enumty:ty, { $( $innerfnname:ident: $inner_kind:ident $inner:tt),* } )) => {
        #[derive(Clone, Debug)]
        pub struct $name {
            parent: $parent,
            path: $section_enumty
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
    (def root: $root:ident, parent: $parent:ident, list($name:ident, $start:literal..)) => {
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
    (imp root: $root:ident, section_enum($structname:ident, { $($inner_name:ident: $inner_kind:ident $inner:tt ),* })) => {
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
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, string_enum($xmlname:literal, $rustenum:ty)) => {};
    (implitem, root: $root:ident, fnname: $fnname:ident, string_enum($xmlname:literal, $rustenum:ty)) => {
        pub fn $fnname<'a>(&'a self) -> PathStringEnum<'a, $root, Self, $rustenum>
        {
            PathStringEnum { path: self, key: $xmlname, root: PhantomData, rustenum: PhantomData }
        }

    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, string_enum($xmlname:literal, $rustenum:ty)) => {
        pub fn $fnname<'a>(&'a self) -> ParmPathStringEnum<'parm, 'a, $root, $structname, $rustenum>
        {
            ParmPathStringEnum { parm: self.parm, path: self.path.$fnname() }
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
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, section_enum($innerty:ident, $section_enum:ty, $inner:tt)) => {
        xmlfile!(def root: $root, parent: $parent, section_enum($innerty, $section_enum, $inner));
        xmlfile!(imp root: $root, section_enum($innerty, $inner));
    };
    (implitem, root: $root:ident, fnname: $fnname:ident, section_enum($innerty:ident, $section_enum:ty, $inner:tt)) => {
        pub fn $fnname(self, path: impl Into<$section_enum>) -> $innerty
        {
            $innerty { parent: self, path: path.into() }
        }
    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, section_enum($innerty:ident, $section_enum:ty, $inner:tt)) => {
        pub fn $fnname(self, val: impl Into<$section_enum>) -> ParmWithPath<'parm, $root, $innerty>
        {
            ParmWithPath { parm: self.parm, path: self.path.$fnname(val) }
        }
    };
    (defitem, root: $root:ident, parent: $parent:ident, fnname: $fnname:ident, list($innerty:ident, $xmlstart:literal.., $inner:tt)) => {
        xmlfile!(def root: $root, parent: $parent, list($innerty, $xmlstart..));
        xmlfile!(imp root: $root, list($innerty, $inner));
    };
    (implitem, root: $root:ident, fnname: $fnname:ident, list($innerty:ident, $xmlstart:literal.., $inner:tt)) => {
        pub fn $fnname(self, index: usize) -> $innerty
        {
            $innerty { parent: self, index }
        }
    };
    (impl_parm_item, root: $root:ident, fnname: $fnname:ident, structname: $structname:ident, list($innerty:ident, $xmlstart:literal.., $inner:tt)) => {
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
            ranges: section(XmlCarModelRanges, "Ranges", {
                range: list(XmlCarModelRange, 1.., {
                    theshold: number(c"treshold"),
                    car: string(c"car"),
                    wheels: string(c"wheels")
                })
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
            gears: section(XmlCarModelGearboxGears, "gears",{
                gear: list(XmlCarModelGearboxGear, 1.., {
                    ratio: number(c"ratio"),
                    inertia: number(c"inertia"),
                    efficiency: number(c"efficiency")
                })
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
,           data_points: section(XmlCarModelEngineDataPoints, "data points", {
                data_point: list(XmlCarModelEngineDataPoint, 1.., {
                    rpm: number(uom::si::f32::AngularVelocity, c"rpm"),
                    tq: number(uom::si::f32::Torque, c"Tq")
                })
            })
        }),
        drivetrain: section(XmlCarModelDrivetrain, "Drivetrain", {
            _type: string_enum(c"type", XmlCarModelTrans),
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
        axle: section_enum(XmlCarModelAxle, XmlCarModelCarEnd<{XmlCarModelCarEndConst::AXLE}>, {
                        xpos: number(c"xpos"),
                        inertia: number(uom::si::f32::MomentOfInertia, c"inertia"),
                        roll_center_height: number(uom::si::f32::Length, c"roll center height"),
                        spring: number(crate::algtools::SpringRate<f32>, c"spring"),
                        suspension_course: number(uom::si::f32::Length, c"suspension course"),
                        slow_bump: number(crate::algtools::SpringRatePerTime<f32>, c"slow bump"),
                        slow_rebound: number(crate::algtools::SpringRatePerTime<f32>, c"slow rebound")
                }),
        differential: section_enum(XmlCarModelDifferential, XmlCarModelCarEnd<{XmlCarModelCarEndConst::DIFFERENTIAL}>, {
                _type: string(c"type"),
                inertia: number(uom::si::f32::MomentOfInertia, c"inertia"),
                ratio: number(c"ratio"),
                efficiency: number(c"efficiency"),
                max_slip_bias: number(c"max slip bias"),
                locking_input_torque: number(c"locking input torque"),
                locking_brake_input_torque: number(c"locking brake input torque")
        }),
        wheel: section_enum(XmlCarModelWheelPath, XmlCarModelCarCorner<{XmlCarModelCarCornerConst::WHEEL}>, {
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
        wing: section_enum(XmlCarModelWing, XmlCarModelCarEnd<{XmlCarModelCarEndConst::WING}>, {
			area: number(uom::si::f32::Area, c"area"),
			angle: number(uom::si::f32::Angle, c"angle"),
			xpos: number(uom::si::f32::Length, c"xpos"),
			zpos: number(uom::si::f32::Length, c"zpos")
		}),
        anti_roll_bar: section_enum(XmlCarModelAntiRollBar, XmlCarModelCarEnd<{XmlCarModelCarEndConst::ANTIROLLBAR}>, {
                spring: number(crate::algtools::SpringRate<f32>, c"spring")
        }),
        suspension: section_enum(XmlCarModelSuspension, XmlCarModelCarCorner<{XmlCarModelCarCornerConst::SUSPENSION}>, {
			spring: number(crate::algtools::SpringRate<f32>, c"spring"),
			suspension_course: number(uom::si::f32::Length, c"suspension course"),
			bellcrank: number(c"bellcrank"),
			packers: number(uom::si::f32::Length, c"packers")
		}),
        brake: section_enum(XmlCarModelRearLeftBrake, XmlCarModelCarCorner<{XmlCarModelCarCornerConst::BRAKE}>, {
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
    fn get_cstr_raw<'this>(
        &'this self,
        path: &CStr,
        key: &CStr,
        def: &'this CStr,
    ) -> &'this CStr {
        unsafe {
            CStr::from_ptr(crate::ffi::GfParmGetStr(
                self.0,
                path.as_ptr(),
                key.as_ptr(),
                def.as_ptr(),
            ))
        }
    }
    fn get_str_raw<'this>(
        &'this self,
        path: &CStr,
        key: &CStr,
        def: &'this CStr,
    ) -> Cow<'this, str> {
        self.get_cstr_raw(path, key, def).to_string_lossy()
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
