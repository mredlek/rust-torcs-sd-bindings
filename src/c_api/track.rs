use crate::{c_api::tgf::Pt3D, prelude::*};
use bitflags::bitflags;
use derive_more::{From, TryFrom};
use std::ffi::CStr;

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

#[derive(From)]
#[from(&'track crate::ffi::tTrackSurface)]
pub(crate) struct CSurface<'track>(&'track crate::ffi::tTrackSurface);

#[derive(From)]
#[from(&'track crate::ffi::tTrack)]
pub(crate) struct CTrack<'track>(&'track crate::ffi::tTrack);

#[derive(From)]
#[from(&'track crate::ffi::tTrackSeg)]
pub(crate) struct CTrackSeg<'track>(&'track crate::ffi::tTrackSeg);

pub trait Surface<'track> {
    fn material(&self) -> &'track CStr;
    fn friction(&self) -> f32;
    fn rebound(&self) -> f32;
    fn roll_res(&self) -> f32;
    fn roughness(&self) -> Length;
    fn rough_wave_len(&self) -> Length;
    fn dammage(&self) -> f32;
}

pub trait TrackSeg<'track> {
    type Sibling: TrackSeg<'track>;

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

    fn next_trackseg(&self) -> Option<Self::Sibling>;
    fn prev_trackseg(&self) -> Option<Self::Sibling>;
    fn left_trackseg(&self) -> Option<Self::Sibling>;
    fn right_trackseg(&self) -> Option<Self::Sibling>;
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

impl<'track> TrackSeg<'track> for crate::ffi::tTrackSeg {
    type Sibling = &'track crate::ffi::tTrackSeg;

    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.name) }
    }

    fn id(&self) -> i32 {
        self.id
    }

    fn seg_type(&self) -> TrackSegType {
        TrackSegType::try_from(self.type_).expect("segment type out of range")
    }

    fn style(&self) -> BorderStyle {
        BorderStyle::try_from(self.type_).expect("border style out of range")
    }

    fn length(&self) -> Length {
        Length::new::<meter>(self.length)
    }

    fn width(&self) -> Length {
        Length::new::<meter>(self.width)
    }

    fn start_width(&self) -> Length {
        Length::new::<meter>(self.startWidth)
    }

    fn end_width(&self) -> Length {
        Length::new::<meter>(self.endWidth)
    }

    fn length_from_start(&self) -> Length {
        Length::new::<meter>(self.lgfromstart)
    }

    fn radius(&self) -> Length {
        Length::new::<meter>(self.radius)
    }

    fn radius_right(&self) -> Length {
        Length::new::<meter>(self.radiusr)
    }

    fn radius_left(&self) -> Length {
        Length::new::<meter>(self.radiusl)
    }

    fn arc(&self) -> Angle {
        Angle::new::<radian>(self.arc)
    }

    fn center(&self) -> Point3<Length> {
        Point3::new(
            Length::new::<meter>(self.center.x),
            Length::new::<meter>(self.center.y),
            Length::new::<meter>(self.center.z),
        )
    }

    fn vertex(&self, corner: SegmentCorner) -> Point3<Length> {
        Point3::new(
            Length::new::<meter>(self.vertex[corner as i32 as usize].x),
            Length::new::<meter>(self.vertex[corner as i32 as usize].y),
            Length::new::<meter>(self.vertex[corner as i32 as usize].z),
        )
    }

    fn kz_long_constant(&self) -> Length {
        Length::new::<meter>(self.Kzl)
    }

    fn kz_width_constant(&self) -> Length {
        Length::new::<meter>(self.Kzw)
    }

    fn kyl(&self) -> Length {
        Length::new::<meter>(self.Kyl)
    }

    fn right_side_normal(&self) -> Vector3<Length> {
        Vector3::new(
            Length::new::<meter>(self.rgtSideNormal.x),
            Length::new::<meter>(self.rgtSideNormal.y),
            Length::new::<meter>(self.rgtSideNormal.z),
        )
    }

    fn env_index(&self) -> i32 {
        self.envIndex
    }

    fn race_info(&self) -> RaceInfo {
        RaceInfo::from_bits_truncate(self.raceInfo)
    }

    fn surface(&self) -> impl Surface<'track> {
        CSurface::from(unsafe {
            std::mem::transmute::<_, CSurface<'track>>(
                self.surface
                    .as_ref()
                    .expect("Track segment always has a surface"),
            )
        })
    }

    fn next_trackseg(&self) -> Option<Self::Sibling> {
        unsafe { self.next.as_ref() }
    }

    fn prev_trackseg(&self) -> Option<Self::Sibling> {
        unsafe { self.prev.as_ref() }
    }

    fn left_trackseg(&self) -> Option<Self::Sibling> {
        unsafe { self.__bindgen_anon_1.side[crate::ffi::LEFT as usize].as_ref() }
    }

    fn right_trackseg(&self) -> Option<Self::Sibling> {
        unsafe { self.__bindgen_anon_1.side[crate::ffi::RIGHT as usize].as_ref() }
    }
}
impl<'track> TrackSeg<'track> for &'track crate::ffi::tTrackSeg {
    type Sibling = &'track crate::ffi::tTrackSeg;
    fn name(&self) -> &'track CStr {
        (*self).name()
    }

    fn id(&self) -> i32 {
        (*self).id()
    }

    fn seg_type(&self) -> TrackSegType {
        (*self).seg_type()
    }

    fn style(&self) -> BorderStyle {
        (*self).style()
    }

    fn length(&self) -> Length {
        (*self).length()
    }

    fn width(&self) -> Length {
        (*self).width()
    }

    fn start_width(&self) -> Length {
        (*self).start_width()
    }

    fn end_width(&self) -> Length {
        (*self).end_width()
    }

    fn length_from_start(&self) -> Length {
        (*self).length_from_start()
    }

    fn radius(&self) -> Length {
        (*self).radius()
    }

    fn radius_right(&self) -> Length {
        (*self).radius_right()
    }

    fn radius_left(&self) -> Length {
        (*self).radius_left()
    }

    fn arc(&self) -> Angle {
        (*self).arc()
    }

    fn center(&self) -> Point3<Length> {
        (*self).center()
    }

    fn vertex(&self, corner: SegmentCorner) -> Point3<Length> {
        (*self).vertex(corner)
    }

    fn kz_long_constant(&self) -> Length {
        (*self).kz_long_constant()
    }

    fn kz_width_constant(&self) -> Length {
        (*self).kz_width_constant()
    }

    fn kyl(&self) -> Length {
        (*self).kyl()
    }

    fn right_side_normal(&self) -> Vector3<Length> {
        (*self).right_side_normal()
    }

    fn env_index(&self) -> i32 {
        (*self).env_index()
    }

    fn race_info(&self) -> RaceInfo {
        (*self).race_info()
    }

    fn surface(&self) -> impl Surface<'track> {
        (*self).surface()
    }

    fn next_trackseg(&self) -> Option<Self::Sibling> {
        (*self).next_trackseg()
    }

    fn prev_trackseg(&self) -> Option<Self::Sibling> {
        (*self).prev_trackseg()
    }

    fn left_trackseg(&self) -> Option<Self::Sibling> {
        (*self).left_trackseg()
    }

    fn right_trackseg(&self) -> Option<Self::Sibling> {
        (*self).right_trackseg()
    }
}

impl<'track> TrackSeg<'track> for CTrackSeg<'track> {
    type Sibling = CTrackSeg<'track>;
    fn name(&self) -> &'track CStr {
        self.0.name()
    }

    fn id(&self) -> i32 {
        self.0.id()
    }

    fn seg_type(&self) -> TrackSegType {
        self.0.seg_type()
    }

    fn style(&self) -> BorderStyle {
        self.0.style()
    }

    fn length(&self) -> Length {
        self.0.length()
    }

    fn width(&self) -> Length {
        self.0.width()
    }

    fn start_width(&self) -> Length {
        self.0.start_width()
    }

    fn end_width(&self) -> Length {
        self.0.end_width()
    }

    fn length_from_start(&self) -> Length {
        self.0.length_from_start()
    }

    fn radius(&self) -> Length {
        self.0.radius()
    }

    fn radius_right(&self) -> Length {
        self.0.radius_right()
    }

    fn radius_left(&self) -> Length {
        self.0.radius_left()
    }

    fn arc(&self) -> Angle {
        self.0.arc()
    }

    fn center(&self) -> Point3<Length> {
        self.0.center()
    }

    fn vertex(&self, corner: SegmentCorner) -> Point3<Length> {
        self.0.vertex(corner)
    }

    fn kz_long_constant(&self) -> Length {
        self.0.kz_long_constant()
    }

    fn kz_width_constant(&self) -> Length {
        self.0.kz_width_constant()
    }

    fn kyl(&self) -> Length {
        self.0.kyl()
    }

    fn right_side_normal(&self) -> Vector3<Length> {
        self.0.right_side_normal()
    }

    fn env_index(&self) -> i32 {
        self.0.env_index()
    }

    fn race_info(&self) -> RaceInfo {
        self.0.race_info()
    }

    fn surface(&self) -> impl Surface<'track> {
        self.0.surface()
    }

    fn next_trackseg(&self) -> Option<Self::Sibling> {
        self.0.next_trackseg().map(|seg| CTrackSeg(seg))
    }

    fn prev_trackseg(&self) -> Option<Self::Sibling> {
        self.0.prev_trackseg().map(|seg| CTrackSeg(seg))
    }

    fn left_trackseg(&self) -> Option<Self::Sibling> {
        self.0.left_trackseg().map(|seg| CTrackSeg(seg))
    }

    fn right_trackseg(&self) -> Option<Self::Sibling> {
        self.0.right_trackseg().map(|seg| CTrackSeg(seg))
    }
}

impl<'track> Surface<'track> for crate::ffi::tTrackSurface {
    fn material(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.material) }
    }

    fn friction(&self) -> f32 {
        self.kFriction
    }

    fn rebound(&self) -> f32 {
        self.kRebound
    }

    fn roll_res(&self) -> f32 {
        self.kRollRes
    }

    fn roughness(&self) -> Length {
        Length::new::<meter>(self.kRoughness)
    }

    fn rough_wave_len(&self) -> Length {
        Length::new::<meter>(self.kRoughWaveLen)
    }

    fn dammage(&self) -> f32 {
        self.kDammage
    }
}

impl<'track> Surface<'track> for CSurface<'track> {
    fn material(&self) -> &'track CStr {
        self.0.material()
    }

    fn friction(&self) -> f32 {
        self.0.friction()
    }

    fn rebound(&self) -> f32 {
        self.0.rebound()
    }

    fn roll_res(&self) -> f32 {
        self.0.roll_res()
    }

    fn roughness(&self) -> Length {
        self.0.roughness()
    }

    fn rough_wave_len(&self) -> Length {
        self.0.rough_wave_len()
    }

    fn dammage(&self) -> f32 {
        self.0.dammage()
    }
}

impl<'track> Track<'track> for crate::ffi::tTrack {
    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.name) }
    }

    fn author(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.author) }
    }

    fn filename(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.filename) }
    }

    fn internalname(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.internalname) }
    }

    fn caterogy(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.category) }
    }

    fn nseg(&self) -> i32 {
        self.nseg
    }

    fn version(&self) -> i32 {
        self.version
    }

    fn length(&self) -> f32 {
        self.length
    }

    fn width(&self) -> f32 {
        self.width
    }

    /*fn pits(&self) -> impl PitInfo<'track> {
        self.pits
    }*/

    fn seg(&self) -> impl TrackSeg<'track> {
        CTrackSeg::from(unsafe {
            std::mem::transmute::<_, &crate::ffi::tTrackSeg>(
                self.seg
                    .as_ref()
                    .expect("Track segment always has a surface"),
            )
        })
    }

    fn min(&self) -> Point3<Length> {
        self.min.point()
    }

    fn max(&self) -> Point3<Length> {
        self.max.point()
    }
}
