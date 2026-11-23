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

pub struct CSurface<'track>(*const crate::ffi::tTrackSurface, PhantomData<&'track ()>);

#[derive(Copy, Clone)]
pub struct CTrack<'track>(*const crate::ffi::tTrack, PhantomData<&'track ()>);

#[derive(Copy, Clone)]
pub struct CTrackSeg<'track>(*const crate::ffi::tTrackSeg, PhantomData<&'track ()>);

#[derive(Copy, Clone, Debug)]
pub struct CTrkLocPos<'track>(crate::ffi::tTrkLocPos, PhantomData<&'track ()>);

impl<'track> CTrack<'track> {
    pub unsafe fn from_ptr(f: *const crate::ffi::tTrack) -> Self {
        CTrack(f, PhantomData)
    }
}
unsafe impl<'track> Send for CTrack<'track> {}
impl<'track> CTrackSeg<'track> {
    pub unsafe fn from_ptr(f: *const crate::ffi::tTrackSeg) -> Self {
        CTrackSeg(f, PhantomData)
    }
}
impl<'track> CTrkLocPos<'track> {
    pub fn new(val: crate::ffi::tTrkLocPos) -> Self {
        CTrkLocPos(val, PhantomData)
    }
}

pub trait Surface<'track>: HasTrack<'track> {
    fn material(&self) -> &'track CStr;
    fn friction(&self) -> f32;
    fn rebound(&self) -> f32;
    fn roll_res(&self) -> f32;
    fn roughness(&self) -> Length<f32>;
    fn rough_wave_len(&self) -> Length<f32>;
    fn dammage(&self) -> f32;
}

pub trait HasTrack<'track> {
    type Track: Track<'track> + 'track;
}

macro_rules! tracktype {
    ($id:ty ;; $tt:ident) => {
        <<$id as $crate::c_api::track::HasTrack<'track>>::Track as $crate::c_api::track::Track<
            'track,
        >>::$tt
    };
    ($id:ty ; $tt:ident) => {
        <$id as $crate::c_api::track::Track<'track>>::$tt
    };
}

pub(crate) use tracktype;

pub trait TrackSeg<'track>: HasTrack<'track> + Sized {
    fn name(&self) -> &'track CStr;
    fn id(&self) -> i32;
    fn seg_type_discriminant(&self) -> TrackSegTypeDiscriminant;
    fn seg_type(
        &self,
    ) -> TrackSegType<tracktype!(Self;;SegmentCorner), tracktype!(Self;;SegmentStraight)>;
    fn seg_type2(&self) -> TrackSegType2;
    fn style(&self) -> BorderStyle;
    fn length(&self) -> Length<f32>;
    fn width(&self) -> Length<f32>;
    fn start_width(&self) -> Length<f32>;
    fn end_width(&self) -> Length<f32>;
    fn length_from_start(&self) -> Length<f32>;
    fn vertex(&self, corner: SegmentCorner) -> LengthPoint3<f32>;
    fn angle(&self, corner: SegmentAngle) -> Angle<f32>;
    fn kz_long_constant(&self) -> Length<f32>;
    fn kz_width_constant(&self) -> Length<f32>;
    fn kyl(&self) -> Length<f32>;
    fn right_side_normal(&self) -> AccelerationVector3<f32>;
    fn env_index(&self) -> i32;
    fn race_info(&self) -> RaceInfo;
    fn surface(&self) -> tracktype!(Self;;Surface);

    fn next_trackseg(&self) -> Option<tracktype!(Self;;SegmentUnknown)>;
    fn prev_trackseg(&self) -> Option<tracktype!(Self;;SegmentUnknown)>;
    fn left_trackseg(&self) -> Option<Self>;
    fn right_trackseg(&self) -> Option<Self>;
}

pub trait TrackSegCorner<'track>: HasTrack<'track> + TrackSeg<'track> {
    fn radius(&self) -> Length<f32>;
    fn radius_right(&self) -> Length<f32>;
    fn radius_left(&self) -> Length<f32>;
    fn arc(&self) -> Angle<f32>;
    fn center(&self) -> LengthPoint3<f32>;
}

pub trait TrackSegStraight<'track>: TrackSeg<'track> + HasTrack<'track> {}

pub trait Track<'track> {
    type SegmentUnknown: TrackSeg<'track, Track = Self> + Clone;
    type SegmentStraight: TrackSegStraight<'track, Track = Self> + Clone;
    type SegmentCorner: TrackSegCorner<'track, Track = Self> + Clone;
    type TrkLocPosUnknown: TrkLocPos<'track, Track = Self>;
    type TrkLocPosStraight: TrkLocPosStraight<'track, Track = Self>;
    type TrkLocPosCorner: TrkLocPosCorner<'track, Track = Self>;
    type Surface: Surface<'track, Track = Self>;

    fn name(&self) -> &'track CStr;
    fn author(&self) -> &'track CStr;
    fn filename(&self) -> &'track CStr;
    //fn params(&self) -> &'track CXmlHandle;
    fn internalname(&self) -> &'track CStr;
    fn caterogy(&self) -> &'track CStr;

    fn nseg(&self) -> i32;
    fn version(&self) -> i32;
    fn length(&self) -> Length<f32>;
    fn width(&self) -> Length<f32>;
    //fn pits(&self) -> f32;
    fn seg(&self) -> Self::SegmentUnknown;
    //fn surfaces(&self) -> List<impl Surface<'track>>
    fn seg_iter(&self) -> impl Iterator<Item = Self::SegmentUnknown>;

    fn min(&self) -> LengthPoint3<f32>;
    fn max(&self) -> LengthPoint3<f32>;
    //fn graphic(*self) -> impl GraphicInfo<'track>;
    //fn track_georeference(&self) -> impl GeoRefference<'track>;
}

pub trait TrkLocPos<'track>: HasTrack<'track> {
    fn seg(&self) -> tracktype!(Self;;SegmentUnknown);
    fn type_(&self) -> LocPosType;
    fn raw_to_start(&self) -> f32; //< Distance to right side of segment (+ to inside of track - to outside)
    fn to_right(&self) -> Length<f32>; //< Distance to right side of segment (+ to inside of track - to outside)
    fn to_middle(&self) -> Length<f32>; //< Distance to middle of segment (+ to left - to right)
    fn to_left(&self) -> Length<f32>; //< Distance to left side of segment (+ to inside of track - to outside)

    fn seg_type(
        &self,
    ) -> TrackSegType<tracktype!(Self;;TrkLocPosCorner), tracktype!(Self;;TrkLocPosStraight)>;
}

pub trait TrkLocPosStraight<'track>: TrkLocPos<'track> + HasTrack<'track> {
    fn to_start(&self) -> Length<f32> {
        Length::new::<meter>(self.raw_to_start())
    }
    fn seg_straight(&self) -> tracktype!(Self;;SegmentStraight);
}

pub trait TrkLocPosCorner<'track>: TrkLocPos<'track> + HasTrack<'track> {
    fn arc_to_start(&self) -> Angle<f32> {
        Angle::new::<radian>(self.raw_to_start())
    }
    fn seg_corner(&self) -> tracktype!(Self;;SegmentCorner);
}

impl<'track> HasTrack<'track> for CTrackSeg<'track> {
    type Track = CTrack<'track>;
}
impl<'track> HasTrack<'track> for CTrkLocPos<'track> {
    type Track = CTrack<'track>;
}

impl<'track> HasTrack<'track> for CTrack<'track> {
    type Track = CTrack<'track>;
}

impl<'track> TrackSeg<'track> for CTrackSeg<'track> {
    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).name) }
    }

    fn id(&self) -> i32 {
        unsafe { *self.0 }.id
    }

    fn seg_type_discriminant(&self) -> TrackSegTypeDiscriminant {
        TrackSegTypeDiscriminant::try_from(unsafe { *self.0 }.type_)
            .expect("segment type out of range")
    }

    fn seg_type(
        &self,
    ) -> TrackSegType<
        tracktype!(CTrack<'track>;SegmentCorner),
        tracktype!(CTrack<'track>;SegmentStraight),
    > {
        match self.seg_type_discriminant() {
            TrackSegTypeDiscriminant::Left => TrackSegType::Corner(self.clone()),
            TrackSegTypeDiscriminant::Straight => TrackSegType::Straight(self.clone()),
            TrackSegTypeDiscriminant::Right => TrackSegType::Corner(self.clone()),
        }
    }
    fn seg_type2(&self) -> TrackSegType2 {
        TrackSegType2::try_from(unsafe { *self.0 }.type2).expect("segment type2 out of range")
    }

    fn style(&self) -> BorderStyle {
        BorderStyle::try_from(unsafe { *self.0 }.type_).expect("border style out of range")
    }

    fn length(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.length)
    }

    fn width(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.width)
    }

    fn start_width(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.startWidth)
    }

    fn end_width(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.endWidth)
    }

    fn length_from_start(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.lgfromstart)
    }

    fn vertex(&self, corner: SegmentCorner) -> LengthPoint3<f32> {
        LengthPoint3::from_meter(
            unsafe { *self.0 }.vertex[corner as i32 as usize].x,
            unsafe { *self.0 }.vertex[corner as i32 as usize].y,
            unsafe { *self.0 }.vertex[corner as i32 as usize].z,
        )
    }

    fn angle(&self, corner: SegmentAngle) -> Angle<f32> {
        Angle::new::<radian>(unsafe { *self.0 }.angle[corner as i32 as usize])
    }

    fn kz_long_constant(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.Kzl)
    }

    fn kz_width_constant(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.Kzw)
    }

    fn kyl(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.Kyl)
    }

    fn right_side_normal(&self) -> AccelerationVector3<f32> {
        AccelerationVector3::from_meter_per_second_squared(
            unsafe { *self.0 }.rgtSideNormal.x,
            unsafe { *self.0 }.rgtSideNormal.y,
            unsafe { *self.0 }.rgtSideNormal.z,
        )
    }

    fn env_index(&self) -> i32 {
        unsafe { *self.0 }.envIndex
    }

    fn race_info(&self) -> RaceInfo {
        RaceInfo::from_bits_truncate(unsafe { *self.0 }.raceInfo)
    }

    fn surface(&self) -> tracktype!(Self;;Surface) {
        CSurface::from(unsafe {
            std::mem::transmute::<_, CSurface<'track>>(
                (*self.0)
                    .surface
                    .as_ref()
                    .expect("Track segment always has a surface"),
            )
        })
    }

    fn next_trackseg(&self) -> Option<<CTrack<'track> as Track<'track>>::SegmentUnknown> {
        unsafe {
            (*self.0)
                .next
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }

    fn prev_trackseg(&self) -> Option<<CTrack<'track> as Track<'track>>::SegmentUnknown> {
        unsafe {
            (*self.0)
                .prev
                .as_ref()
                .map(|next| CTrackSeg(next, PhantomData))
        }
    }

    fn left_trackseg(&self) -> Option<Self> {
        Some(unsafe { (*self.0).__bindgen_anon_1.side[crate::ffi::LEFT as usize] })
            .filter(|p| !p.is_null())
            .map(|next| CTrackSeg(next, PhantomData))
    }

    fn right_trackseg(&self) -> Option<Self> {
        Some(unsafe { (*self.0).__bindgen_anon_1.side[crate::ffi::RIGHT as usize] })
            .filter(|p| !p.is_null())
            .map(|next| CTrackSeg(next, PhantomData))
    }
}

impl<'track> TrackSegStraight<'track> for CTrackSeg<'track> {}
impl<'track> TrackSegCorner<'track> for CTrackSeg<'track> {
    fn center(&self) -> LengthPoint3<f32> {
        LengthPoint3::from_meter(
            unsafe { *self.0 }.center.x,
            unsafe { *self.0 }.center.y,
            unsafe { *self.0 }.center.z,
        )
    }

    fn radius(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.radius)
    }

    fn radius_right(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.radiusr)
    }

    fn radius_left(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.radiusl)
    }

    fn arc(&self) -> Angle<f32> {
        Angle::new::<radian>(unsafe { *self.0 }.arc)
    }
}

impl<'track> HasTrack<'track> for CSurface<'track> {
    type Track = CTrack<'track>;
}

impl<'track> Surface<'track> for CSurface<'track> {
    fn material(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).material) }
    }

    fn friction(&self) -> f32 {
        unsafe { *self.0 }.kFriction
    }

    fn rebound(&self) -> f32 {
        unsafe { *self.0 }.kRebound
    }

    fn roll_res(&self) -> f32 {
        unsafe { *self.0 }.kRollRes
    }

    fn roughness(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.kRoughness)
    }

    fn rough_wave_len(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.kRoughWaveLen)
    }

    fn dammage(&self) -> f32 {
        unsafe { *self.0 }.kDammage
    }
}

impl<'track> Track<'track> for CTrack<'track> {
    type SegmentUnknown = CTrackSeg<'track>;

    type SegmentStraight = CTrackSeg<'track>;

    type SegmentCorner = CTrackSeg<'track>;

    type TrkLocPosUnknown = CTrkLocPos<'track>;

    type TrkLocPosStraight = CTrkLocPos<'track>;

    type TrkLocPosCorner = CTrkLocPos<'track>;

    type Surface = CSurface<'track>;

    fn name(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).name) }
    }

    fn author(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).author) }
    }

    fn filename(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).filename) }
    }

    fn internalname(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).internalname) }
    }

    fn caterogy(&self) -> &'track CStr {
        &unsafe { CStr::from_ptr((*self.0).category) }
    }

    fn nseg(&self) -> i32 {
        unsafe { *self.0 }.nseg
    }

    fn version(&self) -> i32 {
        unsafe { *self.0 }.version
    }

    fn length(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.length)
    }

    fn width(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.width)
    }

    /*fn pits(&self) -> impl PitInfo<'track> {
        unsafe{*self.0}.pits
    }*/

    fn seg(&self) -> tracktype!(CTrack<'track> ; SegmentUnknown) {
        unsafe { CTrackSeg::from_ptr((*self.0).seg) }
    }

    fn min(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.min.point()
    }

    fn max(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.max.point()
    }

    fn seg_iter(&self) -> impl Iterator<Item = Self::SegmentUnknown> {
        let seg = self.seg();
        TrackSegIter(Some(seg), seg.id())
    }
}

struct TrackSegIter<'track>(Option<CTrackSeg<'track>>, i32);

impl<'track> Iterator for TrackSegIter<'track> {
    type Item = CTrackSeg<'track>;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.0.take();
        self.0 = next
            .and_then(|seg| seg.next_trackseg())
            .filter(|seg| seg.id() != self.1);
        next
    }
}

impl<'track> TrkLocPos<'track> for CTrkLocPos<'track> {
    fn seg(&self) -> tracktype!(CTrack<'track> ; SegmentUnknown) {
        CTrackSeg(self.0.seg, PhantomData)
    }

    fn type_(&self) -> LocPosType {
        LocPosType::try_from(self.0.type_).expect("LocPosType out of range")
    }

    fn raw_to_start(&self) -> f32 {
        self.0.toStart
    }

    fn to_right(&self) -> Length<f32> {
        Length::new::<meter>(self.0.toRight)
    }

    fn to_middle(&self) -> Length<f32> {
        Length::new::<meter>(self.0.toMiddle)
    }

    fn to_left(&self) -> Length<f32> {
        Length::new::<meter>(self.0.toLeft)
    }

    fn seg_type(
        &self,
    ) -> TrackSegType<
        tracktype!(CTrack<'track>;TrkLocPosCorner),
        tracktype!(CTrack<'track>;TrkLocPosStraight),
    > {
        let disc = self.seg().seg_type_discriminant();
        match disc {
            TrackSegTypeDiscriminant::Right => TrackSegType::Corner(*self),
            TrackSegTypeDiscriminant::Left => TrackSegType::Corner(*self),
            TrackSegTypeDiscriminant::Straight => TrackSegType::Straight(*self),
        }
    }
}

impl<'track> TrkLocPosCorner<'track> for CTrkLocPos<'track> {
    fn seg_corner(&self) -> tracktype!(CTrack<'track>;SegmentStraight) {
        CTrackSeg(self.0.seg, PhantomData)
    }
}

impl<'track> TrkLocPosStraight<'track> for CTrkLocPos<'track> {
    fn seg_straight(&self) -> tracktype!(CTrack<'track> ; SegmentStraight) {
        CTrackSeg(self.0.seg, PhantomData)
    }
}

impl TrackSegTypeDiscriminant {
    pub fn sign_i32(&self) -> i32 {
        match self {
            TrackSegTypeDiscriminant::Right => -1,
            TrackSegTypeDiscriminant::Left => 1,
            TrackSegTypeDiscriminant::Straight => 0,
        }
    }
    pub fn sign_f32(&self) -> f32 {
        match self {
            TrackSegTypeDiscriminant::Right => -1f32,
            TrackSegTypeDiscriminant::Left => 1f32,
            TrackSegTypeDiscriminant::Straight => 0f32,
        }
    }
}
