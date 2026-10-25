use crate::{c_api::tgf::Pt3D, prelude::*};
use bitflags::bitflags;
use derive_more::TryFrom;
use std::{ffi::CStr, marker::PhantomData};
use strum::EnumIter;

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
#[try_from(repr)]
#[repr(i32)]
pub enum TrackSegTypeDiscriminant {
    Right = crate::ffi::TR_RGT as i32,
    Left = crate::ffi::TR_LFT as i32,
    Straight = crate::ffi::TR_STR as i32,
}

pub enum TrackSegType<Corner, Straight> {
    Corner(Corner),
    Straight(Straight),
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
#[try_from(repr)]
#[repr(i32)]
pub enum TrackSegType2 {
    Main = crate::ffi::TR_MAIN as i32,
    LeftSide = crate::ffi::TR_LSIDE as i32,
    RightSide = crate::ffi::TR_RSIDE as i32,
    LeftBorder = crate::ffi::TR_LBORDER as i32,
    RightBorder = crate::ffi::TR_RBORDER as i32,
}
#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
#[try_from(repr)]
#[repr(i32)]
pub enum BorderStyle {
    Plan = crate::ffi::TR_PLAN as i32,
    Curb = crate::ffi::TR_CURB as i32,
    Wall = crate::ffi::TR_WALL as i32,
    Fence = crate::ffi::TR_FENCE as i32,
    Pitbuilding = crate::ffi::TR_PITBUILDING as i32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
#[try_from(repr)]
#[repr(i32)]
pub enum SegmentCorner {
    StartLeft = crate::ffi::TR_SL as i32,
    StartRight = crate::ffi::TR_SR as i32,
    EndLeft = crate::ffi::TR_EL as i32,
    EndRight = crate::ffi::TR_ER as i32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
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
#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
#[try_from(repr)]
#[repr(i32)]
pub enum TrackRelativeSide {
    ToLeft = crate::ffi::TR_TOLEFT as i32,
    ToRight = crate::ffi::TR_TORIGHT as i32,
    ToMiddle = crate::ffi::TR_TOMIDDLE as i32,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, TryFrom, EnumIter)]
#[try_from(repr)]
#[repr(i32)]
pub enum LocPosType {
    Main = crate::ffi::TR_LPOS_MAIN as i32, //< Relative to the main segment
    Segment = crate::ffi::TR_LPOS_SEGMENT as i32, //< If the point is on a side, relative to this side
    Track = crate::ffi::TR_LPOS_TRACK as i32,     //< Local pos includes all the track width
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

//struct CTrackTypes<'track: 'this, 'this>(PhantomData<(&'track (), &'this ())>);
pub(crate) struct CTrackTypes<'this>(PhantomData<&'this ()>);

impl<'track: 'this, 'this> TrackTypes<'track> for CTrackTypes<'this> {
    type SegmentUnknown = CTrackSeg<'track, 'this>;

    type SegmentStraight = CTrackSeg<'track, 'this>;

    type SegmentCorner = CTrackSeg<'track, 'this>;

    type TrkLocPosUnknown = CTrkLocPos<'track, 'this>;

    type TrkLocPosStraight = CTrkLocPos<'track, 'this>;

    type TrkLocPosCorner = CTrkLocPos<'track, 'this>;
}

#[derive(Copy, Clone)]
pub(crate) struct CTrack<'track: 'this, 'this>(&'this crate::ffi::tTrack, PhantomData<&'track ()>);

#[derive(Copy, Clone)]
pub(crate) struct CTrackSeg<'track: 'this, 'this>(
    &'this crate::ffi::tTrackSeg,
    PhantomData<&'track ()>,
);

#[derive(Copy, Clone, Debug)]
pub(crate) struct CTrkLocPos<'track: 'this, 'this>(
    &'this crate::ffi::tTrkLocPos,
    PhantomData<&'track ()>,
);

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

pub trait TrackTypes<'track>: Sized {
    type SegmentUnknown: TrackSeg<'track, TrackTypes = Self>;
    type SegmentStraight: TrackSegStraight<'track, TrackTypes = Self>;
    type SegmentCorner: TrackSegCorner<'track, TrackTypes = Self>;
    type TrkLocPosUnknown: TrkLocPos<'track, TrackTypes = Self>;
    type TrkLocPosStraight: TrkLocPosStraight<'track, TrackTypes = Self>;
    type TrkLocPosCorner: TrkLocPosCorner<'track, TrackTypes = Self>;
}

pub trait HasTrackTypes<'track> {
    type TrackTypes: TrackTypes<'track>;
}

macro_rules! tracktype {
    ($id:ident :: $tt:ident) => {
        <<$id as $crate::c_api::track::HasTrackTypes<'track>>::TrackTypes as $crate::c_api::track::TrackTypes<'track>>::$tt
    };
    ($id:ident : $tt:ident) => {
        <$id as $crate::c_api::track::TrackTypes<'track>>::$tt
    };
}

pub(crate) use tracktype;

pub trait TrackSeg<'track>: HasTrackTypes<'track> + Sized {
    fn name(&self) -> &'track CStr;
    fn id(&self) -> i32;
    fn seg_type_discriminant(&self) -> TrackSegTypeDiscriminant;
    fn seg_type(
        &self,
    ) -> TrackSegType<tracktype!(Self::SegmentCorner), tracktype!(Self::SegmentStraight)>;
    fn seg_type2(&self) -> TrackSegType2;
    fn style(&self) -> BorderStyle;
    fn length(&self) -> Length;
    fn width(&self) -> Length;
    fn start_width(&self) -> Length;
    fn end_width(&self) -> Length;
    fn length_from_start(&self) -> Length;
    fn vertex(&self, corner: SegmentCorner) -> LengthPoint3;
    fn angle(&self, corner: SegmentAngle) -> Angle;
    fn kz_long_constant(&self) -> Length;
    fn kz_width_constant(&self) -> Length;
    fn kyl(&self) -> Length;
    fn right_side_normal(&self) -> AccelerationVector3;
    fn env_index(&self) -> i32;
    fn race_info(&self) -> RaceInfo;
    fn surface(&self) -> impl Surface<'track>;

    fn next_trackseg(&self) -> Option<tracktype!(Self::SegmentUnknown)>;
    fn prev_trackseg(&self) -> Option<tracktype!(Self::SegmentUnknown)>;
    fn left_trackseg(&self) -> Option<Self>;
    fn right_trackseg(&self) -> Option<Self>;
}

pub trait TrackSegCorner<'track>: HasTrackTypes<'track> + TrackSeg<'track> {
    fn radius(&self) -> Length;
    fn radius_right(&self) -> Length;
    fn radius_left(&self) -> Length;
    fn arc(&self) -> Angle;
    fn center(&self) -> LengthPoint3;
}

pub trait TrackSegStraight<'track>: TrackSeg<'track> + HasTrackTypes<'track> {}

pub trait Track<'track>: HasTrackTypes<'track> {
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
    fn seg(&self) -> tracktype!(Self::SegmentUnknown);
    //fn surfaces(&self) -> List<impl Surface<'track>>

    fn min(&self) -> LengthPoint3;
    fn max(&self) -> LengthPoint3;
    //fn graphic(*self) -> impl GraphicInfo<'track>;
    //fn track_georeference(&self) -> impl GeoRefference<'track>;
}

pub trait TrkLocPos<'track>: HasTrackTypes<'track> {
    fn seg(&self) -> tracktype!(Self::SegmentUnknown);
    fn type_(&self) -> LocPosType;
    fn raw_to_start(&self) -> f32; //< Distance to right side of segment (+ to inside of track - to outside)
    fn to_right(&self) -> Length; //< Distance to right side of segment (+ to inside of track - to outside)
    fn to_middle(&self) -> Length; //< Distance to middle of segment (+ to left - to right)
    fn to_left(&self) -> Length; //< Distance to left side of segment (+ to inside of track - to outside)

    fn seg_type(
        &self,
    ) -> TrackSegType<tracktype!(Self::TrkLocPosCorner), tracktype!(Self::TrkLocPosStraight)>;
}

pub trait TrkLocPosStraight<'track>: TrkLocPos<'track> + HasTrackTypes<'track> {
    fn to_start(&self) -> Length {
        Length::new::<meter>(self.raw_to_start())
    }
    fn seg_straight(&self) -> tracktype!(Self::SegmentStraight);
}

pub trait TrkLocPosCorner<'track>: TrkLocPos<'track> + HasTrackTypes<'track> {
    fn arc_to_start(&self) -> Angle {
        Angle::new::<radian>(self.raw_to_start())
    }
    fn seg_corner(&self) -> tracktype!(Self::SegmentCorner);
}

impl<'track: 'this, 'this> HasTrackTypes<'track> for CTrackSeg<'track, 'this> {
    type TrackTypes = CTrackTypes<'this>;
}
impl<'track: 'this, 'this> HasTrackTypes<'track> for CTrkLocPos<'track, 'this> {
    type TrackTypes = CTrackTypes<'this>;
}

impl<'track: 'this, 'this> HasTrackTypes<'track> for CTrack<'track, 'this> {
    type TrackTypes = CTrackTypes<'this>;
}

impl<'track: 'this, 'this> TrackSeg<'track> for CTrackSeg<'track, 'this> {
    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr(self.0.name) }
    }

    fn id(&self) -> i32 {
        self.0.id
    }

    fn seg_type_discriminant(&self) -> TrackSegTypeDiscriminant {
        TrackSegTypeDiscriminant::try_from(self.0.type_).expect("segment type out of range")
    }

    fn seg_type(
        &self,
    ) -> TrackSegType<
        <CTrackTypes<'this> as TrackTypes<'track>>::SegmentCorner,
        <CTrackTypes<'this> as TrackTypes<'track>>::SegmentStraight,
    > {
        match self.seg_type_discriminant() {
            TrackSegTypeDiscriminant::Left => TrackSegType::Corner(self.clone()),
            TrackSegTypeDiscriminant::Straight => TrackSegType::Straight(self.clone()),
            TrackSegTypeDiscriminant::Right => TrackSegType::Corner(self.clone()),
        }
    }
    fn seg_type2(&self) -> TrackSegType2 {
        TrackSegType2::try_from(self.0.type2).expect("segment type2 out of range")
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

    fn vertex(&self, corner: SegmentCorner) -> LengthPoint3 {
        LengthPoint3::from_meter(
            self.0.vertex[corner as i32 as usize].x,
            self.0.vertex[corner as i32 as usize].y,
            self.0.vertex[corner as i32 as usize].z,
        )
    }

    fn angle(&self, corner: SegmentAngle) -> Angle {
        Angle::new::<radian>(self.0.angle[corner as i32 as usize])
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

    fn right_side_normal(&self) -> AccelerationVector3 {
        AccelerationVector3::from_meter_per_second_squared(
            self.0.rgtSideNormal.x,
            self.0.rgtSideNormal.y,
            self.0.rgtSideNormal.z,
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

    fn next_trackseg(&self) -> Option<<CTrackTypes<'this> as TrackTypes<'track>>::SegmentUnknown> {
        unsafe {
            self.0
                .next
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }

    fn prev_trackseg(&self) -> Option<<CTrackTypes<'this> as TrackTypes<'track>>::SegmentUnknown> {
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

impl<'track: 'this, 'this> TrackSegStraight<'track> for CTrackSeg<'track, 'this> {}
impl<'track: 'this, 'this> TrackSegCorner<'track> for CTrackSeg<'track, 'this> {
    fn center(&self) -> LengthPoint3 {
        LengthPoint3::from_meter(self.0.center.x, self.0.center.y, self.0.center.z)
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

    fn seg(&self) -> <CTrackTypes<'this> as TrackTypes<'track>>::SegmentUnknown {
        unsafe { CTrackSeg::from_ptr(self.0.seg) }
    }

    fn min(&self) -> LengthPoint3 {
        self.0.min.point()
    }

    fn max(&self) -> LengthPoint3 {
        self.0.max.point()
    }
}

impl<'track: 'this, 'this> TrkLocPos<'track> for CTrkLocPos<'track, 'this> {
    fn seg(&self) -> <CTrackTypes<'this> as TrackTypes<'track>>::SegmentUnknown {
        CTrackSeg(unsafe { &*self.0.seg }, PhantomData)
    }

    fn type_(&self) -> LocPosType {
        LocPosType::try_from(self.0.type_).expect("LocPosType out of range")
    }

    fn raw_to_start(&self) -> f32 {
        self.0.toStart
    }

    fn to_right(&self) -> Length {
        Length::new::<meter>(self.0.toRight)
    }

    fn to_middle(&self) -> Length {
        Length::new::<meter>(self.0.toMiddle)
    }

    fn to_left(&self) -> Length {
        Length::new::<meter>(self.0.toLeft)
    }

    fn seg_type(
        &self,
    ) -> TrackSegType<
        <CTrackTypes<'this> as TrackTypes<'track>>::TrkLocPosCorner,
        <CTrackTypes<'this> as TrackTypes<'track>>::TrkLocPosStraight,
    > {
        let disc = self.seg().seg_type_discriminant();
        match disc {
            TrackSegTypeDiscriminant::Right => TrackSegType::Corner(*self),
            TrackSegTypeDiscriminant::Left => TrackSegType::Corner(*self),
            TrackSegTypeDiscriminant::Straight => TrackSegType::Straight(*self),
        }
    }
}

impl<'track: 'this, 'this> TrkLocPosCorner<'track> for CTrkLocPos<'track, 'this> {
    fn seg_corner(&self) -> <CTrackTypes<'this> as TrackTypes<'track>>::SegmentStraight {
        CTrackSeg(unsafe { &*self.0.seg }, PhantomData)
    }
}

impl<'track: 'this, 'this> TrkLocPosStraight<'track> for CTrkLocPos<'track, 'this> {
    fn seg_straight(&self) -> <CTrackTypes<'this> as TrackTypes<'track>>::SegmentStraight {
        CTrackSeg(unsafe { &*self.0.seg }, PhantomData)
    }
}

impl TrackSegTypeDiscriminant {
    pub fn sign_i32(&self) -> i32 {
        match self {
            TrackSegTypeDiscriminant::Right => 1,
            TrackSegTypeDiscriminant::Left => -1,
            TrackSegTypeDiscriminant::Straight => 0,
        }
    }
    pub fn sign_f32(&self) -> f32 {
        match self {
            TrackSegTypeDiscriminant::Right => 1f32,
            TrackSegTypeDiscriminant::Left => -1f32,
            TrackSegTypeDiscriminant::Straight => 0f32,
        }
    }
}
