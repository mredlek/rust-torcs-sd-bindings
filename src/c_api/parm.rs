use uom::si::{angular_velocity::radian_per_second, pressure::pascal};

use crate::prelude::*;
use std::{
    borrow::Cow, ffi::{CStr, CString, c_void}, marker::PhantomData, os::unix::ffi::OsStrExt, path::Path,
};

pub struct Parm(*mut c_void);

pub trait ParmPath {
    fn build_cstr(&self, s: &mut String);
}

trait TorcsUnit
{
    fn from_unit(val: Self) -> f32;
    fn to_unit(val: f32) -> Self;
    const TORCS_NAME: &'static CStr;
}

impl TorcsUnit for uom::si::f32::Length {
    fn from_unit(val: Self) -> f32 { val.get::<meter>() }
    fn to_unit(val: f32 ) -> Self { Length::new::<meter>(val) }
    const TORCS_NAME: &'static CStr = c"m";
}
impl TorcsUnit for uom::si::f32::Mass {
    fn from_unit(val: Self) -> f32 { val.get::<kilogram>() }
    fn to_unit(val: f32) -> Self { Mass::new::<kilogram>(val) }
    const TORCS_NAME: &'static CStr = c"kg";
}

impl TorcsUnit for uom::si::f32::Time{
    fn from_unit(val: Self) -> f32 { val.get::<second>() }
    fn to_unit(val: f32) -> Self { Time::new::<second>(val) }
    const TORCS_NAME: &'static CStr = c"s";
}

impl TorcsUnit for uom::si::f32::Pressure{
    fn from_unit(val: Self) -> f32 { val.get::<pascal>() }
    fn to_unit(val: f32) -> Self { Pressure::new::<pascal>(val) }
    const TORCS_NAME: &'static CStr = c"Pa";
}

impl TorcsUnit for uom::si::f32::Angle{
    fn from_unit(val: Self) -> f32 { val.get::<radian>() }
    fn to_unit(val: f32) -> Self { Angle::new::<radian>(val) }
    const TORCS_NAME: &'static CStr = c"rad";
}
impl TorcsUnit for uom::si::f32::Velocity{
    fn from_unit(val: Self) -> f32 { val.get::<meter_per_second>() }
    fn to_unit(val: f32) -> Self { Velocity::new::<meter_per_second>(val) }
    const TORCS_NAME: &'static CStr = c"m/s";
}
impl TorcsUnit for uom::si::f32::AngularVelocity {
    fn from_unit(val: Self) -> f32 { val.get::<radian_per_second>() }
    fn to_unit(val: f32) -> Self { Self::new::<radian_per_second>(val) }
    const TORCS_NAME: &'static CStr = c"rad/s";
}


pub struct PathNumber<'this, P: ParmPath> { path: &'this P, key: &'static CStr }
pub struct PathUnit<'this, P: ParmPath, U: TorcsUnit> { path: &'this P, key: &'static CStr, unit: PhantomData<U> }
pub struct PathString<'this, P: ParmPath> { path: &'this P, key: &'static CStr }

impl<'this, P: ParmPath> PathNumber<'this, P> 
{
    pub fn get(&self, parm: &Parm, def: f32) -> f32
    {
        let mut path = String::new();
        self.path.build_cstr(&mut path);
        let path = CString::new(path).expect("Path does'n contain 0 characters");
        parm.get_num(path.as_c_str(), self.key, def)
    }
}
impl<'this, P: ParmPath> PathString<'this, P> 
{
    pub fn get<'a>(&self, parm: &'a Parm, def: &'a CStr) -> Cow<'a, str>
    {
        let mut path = String::new();
        self.path.build_cstr(&mut path);
        let path = CString::new(path).expect("Path does'n contain 0 characters");
        parm.get_str(path.as_c_str(), self.key, def)
    }
}

macro_rules! xmlfile {
    (root($name:ident, $inner:tt)) => {
        #[derive(Clone, Debug)]
        pub struct $name;
        impl ParmPath for $name
        {
            fn build_cstr(&self, _s:&mut String)
            {
            }
        }
        
        xmlfile!(imp section($name, $inner));
    };
    (def $parent:ident: section($name:ident, $xmlname:literal)) => {
        #[derive(Clone, Debug)]
        pub struct $name {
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
                s.push_str($xmlname)
            }
        }
    };
    (def $parent:ident: list($name:ident, $xmlname:literal, $start:literal..)) => {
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
        }
    };
    (imp section($name:ident, { $($inner_name:ident: $inner_kind:ident $inner:tt ),* })) => {
        impl $name 
        {
            $(
                xmlfile!(implitem, $inner_name: $inner_kind $inner);
            )*
        }
        $(
            xmlfile!(defitem, $name, $inner_name: $inner_kind $inner);
        )*
    };
    (imp list($name:ident, { $($inner_name:ident: $inner_kind:ident $inner:tt ),* })) => {
        impl $name 
        {
            $(
                xmlfile!(implitem, $inner_name: $inner_kind $inner);
            )*
        }
        $(
            xmlfile!(defitem, $name, $inner_name: $inner_kind $inner);
        )*
    };
    (defitem, $parent:ident, $name:ident: number($xmlname:literal)) => {};
    (implitem, $name:ident: number($xmlname:literal)) => {
        pub fn $name<'a>(&'a self) -> PathNumber<'a, Self>
        {
            PathNumber { path: self, key: $xmlname }
        }

    };
    (defitem, $parent:ident, $name:ident: number($unit:ty, $xmlname:literal)) => {};
    (implitem, $name:ident: number($unit:ty, $xmlname:literal)) => {
        pub fn $name<'a>(&'a self) -> PathUnit<'a, Self, $unit>
        {
            PathUnit { path: self, key: $xmlname, unit: PhantomData }
        }

    };
    (defitem, $parent:ident, $name:ident: string($xmlname:literal)) => {};
    (implitem, $name:ident: string($xmlname:literal)) => {
        pub fn $name<'a>(&'a self) -> PathString<'a, Self>
        {
            PathString { path: self, key: $xmlname }
        }

    };
    (defitem, $parent:ident, $name:ident: section($innerty:ident, $xmlname:literal, $inner:tt)) => {
        xmlfile!(def $parent: section($innerty, $xmlname));
        xmlfile!(imp section($innerty, $inner));
    };
    (implitem, $name:ident: section($innerty:ident, $xmlname:literal, $inner:tt)) => {
        pub fn $name(self) -> $innerty
        {
            $innerty { parent: self }
        }
    };
    (defitem, $parent:ident, $name:ident: list($innerty:ident, $xmlname:literal, $xmlstart:literal.., $inner:tt)) => {
        xmlfile!(def $parent: list($innerty, $xmlname, $xmlstart..));
        xmlfile!(imp list($innerty, $inner));
    };
    (implitem, $name:ident: list($innerty:ident, $xmlname:literal, $xmlstart:literal.., $inner:tt)) => {
        pub fn $name(self, index: usize) -> $innerty
        {
            $innerty { parent: self, index }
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
            graphic2: section(XmlCarModelGraphic2, "Graphic2", {
                inner: string(c"inner")
            }),
            ranges: list(XmlCarModelRanges, "Ranges", 1.., {
                theshold: number(c"treshold"),
                car: string(c"car"),
                wheels: string(c"wheels")
            })
        })
    }));

impl Parm {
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
            Ok(Self(ptr))
        }
    }

    pub fn name(&self) -> &CStr {
        unsafe { CStr::from_ptr(crate::ffi::GfParmGetName(self.0)) }
    }
    pub fn filename(&self) -> &CStr {
        unsafe { CStr::from_ptr(crate::ffi::GfParmGetFileName(self.0)) }
    }

    pub fn get_str<'this>(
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
    pub fn get_cur_str<'this>(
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

    pub fn get_num<'this>(&'this self, path: &'this CStr, key: &'static CStr, num: f32) -> f32 {
        unsafe {
            crate::ffi::GfParmGetNum(self.0, path.as_ptr(), key.as_ptr(), std::ptr::null(), num)
        }
    }
    pub fn get_cur_num<'this>(&'this self, path: &'this CStr, key: &'static CStr, num: f32) -> f32 {
        unsafe {
            crate::ffi::GfParmGetCurNum(self.0, path.as_ptr(), key.as_ptr(), std::ptr::null(), num)
        }
    }
    pub fn get_num_unit<'this, Unit: TorcsUnit>(&'this self, path: &'this CStr, key: &'static CStr, num: Unit) -> Unit {
        Unit::to_unit(unsafe {
            crate::ffi::GfParmGetNum(self.0, path.as_ptr(), key.as_ptr(), Unit::TORCS_NAME.as_ptr() as *const i8, Unit::from_unit(num))
        })
    }
    pub fn get_cur_num_unit<'this, Unit: TorcsUnit>(&'this self, path: &'this CStr, key: &'static CStr, num: Unit) -> Unit {
        Unit::to_unit(
        unsafe {
            crate::ffi::GfParmGetCurNum(self.0, path.as_ptr(), key.as_ptr(), Unit::TORCS_NAME.as_ptr() as *const i8, Unit::from_unit(num))
        }
        )
    }
}
