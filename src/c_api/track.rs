use crate::{c_api::tgf::Pt3D, prelude::*};
use bitflags::bitflags;
use derive_more::{From, TryFrom};
use std::{ffi::CStr, marker::PhantomData};

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom)]
#[try_from(repr)]
#[repr(i32)]
pub enum TrackSegType {
    Right = crate::ffi::TR_RGT as i32,
    Left = crate::ffi::TR_LFT as i32,
    Straight = crate::ffi::TR_STR as i32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom)]
#[try_from(repr)]
#[repr(i32)]
pub enum TrackSegType2 {
    Main = crate::ffi::TR_MAIN as i32,
    LeftSide = crate::ffi::TR_LSIDE as i32,
    RightSide = crate::ffi::TR_RSIDE as i32,
    LeftBorder = crate::ffi::TR_LBORDER as i32,
    RightBorder = crate::ffi::TR_RBORDER as i32,
}
#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom)]
#[try_from(repr)]
#[repr(i32)]
pub enum BorderStyle {
    Plan = crate::ffi::TR_PLAN as i32,
    Curb = crate::ffi::TR_CURB as i32,
    Wall = crate::ffi::TR_WALL as i32,
    Fence = crate::ffi::TR_FENCE as i32,
    Pitbuilding = crate::ffi::TR_PITBUILDING as i32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom)]
#[try_from(repr)]
#[repr(i32)]
pub enum SegmentCorner {
    StartLeft = crate::ffi::TR_SL as i32,
    StartRight = crate::ffi::TR_SR as i32,
    EndLeft = crate::ffi::TR_EL as i32,
    EndRight = crate::ffi::TR_ER as i32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom)]
#[try_from(repr)]
#[repr(i32)]
pub enum SegmentAngle {
    ZStart = crate::ffi::TR_ZS as i32,
    ZEnd = crate::ffi::TR_ZE as i32,
    YLeft = crate::ffi::TR_YL as i32,
    YRight = crate::ffi::TR_YR as i32,
    XStart = crate::ffi::TR_XS as i32,
    XEnd = crate::ffi::TR_XE as i32,
    CenterStart = crate::ffi::TR_CS as i32,
}

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct RaceInfo : u32
    {
        const NORMAL = crate::ffi::TR_NORMAL;
        const LAST = crate::ffi::TR_LAST;
        const START = crate::ffi::TR_START;
        const PITLANE = crate::ffi::TR_PITLANE;
        const SPEEDLIMIT = crate::ffi::TR_SPEEDLIMIT;
        const PITENTRY = crate::ffi::TR_PITENTRY;
        const PITEXIT = crate::ffi::TR_PITEXIT;
        const PIT = crate::ffi::TR_PIT;
        const PITSTART = crate::ffi::TR_PITSTART;
        const PITEND = crate::ffi::TR_PITEND;
    }
}

pub(crate) struct CSurface<'track: 'this, 'this>(
    &'this crate::ffi::tTrackSurface,
    PhantomData<&'track ()>,
);

pub(crate) struct CTrack<'track: 'this, 'this>(&'this crate::ffi::tTrack, PhantomData<&'track ()>);

pub(crate) struct CTrackSeg<'track: 'this, 'this>(
    &'this crate::ffi::tTrackSeg,
    PhantomData<&'track ()>,
);

impl<'track: 'this, 'this> CSurface<'track, 'this> {
    pub unsafe fn from_ptr(f: *const crate::ffi::tTrackSurface) -> Self {
        CSurface(unsafe { &*f }, PhantomData)
    }
}
impl<'track: 'this, 'this> CTrack<'track, 'this> {
    pub unsafe fn from_ptr(f: *const crate::ffi::tTrack) -> Self {
        CTrack(unsafe { &*f }, PhantomData)
    }
}
impl<'track: 'this, 'this> CTrackSeg<'track, 'this> {
    pub unsafe fn from_ptr(f: *const crate::ffi::tTrackSeg) -> Self {
        CTrackSeg(unsafe { &*f }, PhantomData)
    }
}

pub trait Surface<'track> {
    fn material(&self) -> &'track CStr;
    fn friction(&self) -> f32;
    fn rebound(&self) -> f32;
    fn roll_res(&self) -> f32;
    fn roughness(&self) -> Length;
    fn rough_wave_len(&self) -> Length;
    fn dammage(&self) -> f32;
}

pub trait TrackSeg<'track>: Sized {
    fn name(&self) -> &'track CStr;
    fn id(&self) -> i32;
    fn seg_type(&self) -> TrackSegType;
    fn style(&self) -> BorderStyle;
    fn length(&self) -> Length;
    fn width(&self) -> Length;
    fn start_width(&self) -> Length;
    fn end_width(&self) -> Length;
    fn length_from_start(&self) -> Length;
    fn radius(&self) -> Length;
    fn radius_right(&self) -> Length;
    fn radius_left(&self) -> Length;
    fn arc(&self) -> Angle;
    fn center(&self) -> Point3<Length>;
    fn vertex(&self, corner: SegmentCorner) -> Point3<Length>;
    fn kz_long_constant(&self) -> Length;
    fn kz_width_constant(&self) -> Length;
    fn kyl(&self) -> Length;
    fn right_side_normal(&self) -> Vector3<Length>;
    fn env_index(&self) -> i32;
    fn race_info(&self) -> RaceInfo;
    fn surface(&self) -> impl Surface<'track>;

    fn next_trackseg(&self) -> Option<Self>;
    fn prev_trackseg(&self) -> Option<Self>;
    fn left_trackseg(&self) -> Option<Self>;
    fn right_trackseg(&self) -> Option<Self>;
}

pub trait Track<'track> {
    fn name(&self) -> &'track CStr;
    fn author(&self) -> &'track CStr;
    fn filename(&self) -> &'track CStr;
    //fn params(&self) -> &'track CXmlHandle;
    fn internalname(&self) -> &'track CStr;
    fn caterogy(&self) -> &'track CStr;

    fn nseg(&self) -> i32;
    fn version(&self) -> i32;
    fn length(&self) -> f32;
    fn width(&self) -> f32;
    //fn pits(&self) -> f32;
    fn seg(&self) -> impl TrackSeg<'track>;
    //fn surfaces(&self) -> List<impl Surface<'track>>

    fn min(&self) -> Point3<Length>;
    fn max(&self) -> Point3<Length>;
    //fn graphic(*self) -> impl GraphicInfo<'track>;
    //fn track_georeference(&self) -> impl GeoRefference<'track>;
}

impl<'track: 'this, 'this> TrackSeg<'track> for CTrackSeg<'track, 'this> {
    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.name) }
    }

    fn id(&self) -> i32 {
        self.0.id
    }

    fn seg_type(&self) -> TrackSegType {
        TrackSegType::try_from(self.0.type_).expect("segment type out of range")
    }

    fn style(&self) -> BorderStyle {
        BorderStyle::try_from(self.0.type_).expect("border style out of range")
    }

    fn length(&self) -> Length {
        Length::new::<meter>(self.0.length)
    }

    fn width(&self) -> Length {
        Length::new::<meter>(self.0.width)
    }

    fn start_width(&self) -> Length {
        Length::new::<meter>(self.0.startWidth)
    }

    fn end_width(&self) -> Length {
        Length::new::<meter>(self.0.endWidth)
    }

    fn length_from_start(&self) -> Length {
        Length::new::<meter>(self.0.lgfromstart)
    }

    fn radius(&self) -> Length {
        Length::new::<meter>(self.0.radius)
    }

    fn radius_right(&self) -> Length {
        Length::new::<meter>(self.0.radiusr)
    }

    fn radius_left(&self) -> Length {
        Length::new::<meter>(self.0.radiusl)
    }

    fn arc(&self) -> Angle {
        Angle::new::<radian>(self.0.arc)
    }

    fn center(&self) -> Point3<Length> {
        Point3::new(
            Length::new::<meter>(self.0.center.x),
            Length::new::<meter>(self.0.center.y),
            Length::new::<meter>(self.0.center.z),
        )
    }

    fn vertex(&self, corner: SegmentCorner) -> Point3<Length> {
        Point3::new(
            Length::new::<meter>(self.0.vertex[corner as i32 as usize].x),
            Length::new::<meter>(self.0.vertex[corner as i32 as usize].y),
            Length::new::<meter>(self.0.vertex[corner as i32 as usize].z),
        )
    }

    fn kz_long_constant(&self) -> Length {
        Length::new::<meter>(self.0.Kzl)
    }

    fn kz_width_constant(&self) -> Length {
        Length::new::<meter>(self.0.Kzw)
    }

    fn kyl(&self) -> Length {
        Length::new::<meter>(self.0.Kyl)
    }

    fn right_side_normal(&self) -> Vector3<Length> {
        Vector3::new(
            Length::new::<meter>(self.0.rgtSideNormal.x),
            Length::new::<meter>(self.0.rgtSideNormal.y),
            Length::new::<meter>(self.0.rgtSideNormal.z),
        )
    }

    fn env_index(&self) -> i32 {
        self.0.envIndex
    }

    fn race_info(&self) -> RaceInfo {
        RaceInfo::from_bits_truncate(self.0.raceInfo)
    }

    fn surface(&self) -> impl Surface<'track> {
        CSurface::from(unsafe {
            std::mem::transmute::<_, CSurface<'track, 'this>>(
                self.0
                    .surface
                    .as_ref()
                    .expect("Track segment always has a surface"),
            )
        })
    }

    fn next_trackseg(&self) -> Option<Self> {
        unsafe {
            self.0
                .next
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }

    fn prev_trackseg(&self) -> Option<Self> {
        unsafe {
            self.0
                .prev
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }

    fn left_trackseg(&self) -> Option<Self> {
        unsafe {
            self.0.__bindgen_anon_1.side[crate::ffi::LEFT as usize]
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }

    fn right_trackseg(&self) -> Option<Self> {
        unsafe {
            self.0.__bindgen_anon_1.side[crate::ffi::RIGHT as usize]
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }
}

impl<'track: 'this, 'this> Surface<'track> for CSurface<'track, 'this> {
    fn material(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.material) }
    }

    fn friction(&self) -> f32 {
        self.0.kFriction
    }

    fn rebound(&self) -> f32 {
        self.0.kRebound
    }

    fn roll_res(&self) -> f32 {
        self.0.kRollRes
    }

    fn roughness(&self) -> Length {
        Length::new::<meter>(self.0.kRoughness)
    }

    fn rough_wave_len(&self) -> Length {
        Length::new::<meter>(self.0.kRoughWaveLen)
    }

    fn dammage(&self) -> f32 {
        self.0.kDammage
    }
}

impl<'track: 'this, 'this> Track<'track> for CTrack<'track, 'this> {
    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.name) }
    }

    fn author(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.author) }
    }

    fn filename(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.filename) }
    }

    fn internalname(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.internalname) }
    }

    fn caterogy(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.category) }
    }

    fn nseg(&self) -> i32 {
        self.0.nseg
    }

    fn version(&self) -> i32 {
        self.0.version
    }

    fn length(&self) -> f32 {
        self.0.length
    }

    fn width(&self) -> f32 {
        self.0.width
    }

    /*fn pits(&self) -> impl PitInfo<'track> {
        self.0.pits
    }*/

    fn seg(&self) -> impl TrackSeg<'track> {
        unsafe { CTrackSeg::from_ptr(self.0.seg) }
    }

    fn min(&self) -> Point3<Length> {
        self.0.min.point()
    }

    fn max(&self) -> Point3<Length> {
        self.0.max.point()
    }
}
