use std::{cell::LazyCell, cmp::Ordering, marker::PhantomData};

use getset::{CopyGetters, Getters};
use uom::{si::angle::degree, ConstZero};

use crate::{
    algtools::{AngleExt as _, LengthLocalIsometry2, LengthVector2},
    c_api::track::{
        tracktype, HasTrack, LocPosType, SegmentAngle, SegmentCorner, Track, TrackRelativeSide,
        TrackSeg, TrackSegCorner, TrackSegStraight, TrackSegType, TrackSegType2, TrkLocPos,
        TrkLocPosCorner, TrkLocPosStraight,
    },
    prelude::*,
    robot::RobotTypesRace,
};

pub trait TrkLocPosExt<'track>: TrkLocPos<'track> {
    fn into_segment_line_from_start(
        &self,
    ) -> SegmentLineFromStart<'track, <Self as HasTrack<'track>>::Track>;
}

pub trait RobotToolsTrackSegCornerExt<'track>: HasTrack<'track> {}
pub trait RobotToolsTrackSegStraightExt<'track>: HasTrack<'track> {}
pub trait RobotToolsTrackSegExt<'track>: HasTrack<'track> {
    fn rt_width(&self, to_start: Length<f32>) -> Length<f32>;
    fn width_at_fraction(&self, fraction: Ratio<f32>) -> Length<f32>;
    fn vector_start_middle_to_end_middle(&self) -> LengthLocalIsometry2<f32>;
    fn vector_from_start_middle(&self, corner: SegmentCorner) -> LengthLocalIsometry2<f32>;
    fn track_direction<TTrack: Track<'track, SegmentUnknown = Self>>(
        self,
        global_pos: &LengthPoint2<f32>,
    ) -> SegmentLookup<'track, TTrack>;
}

enum SegmentLookup<'track, TTrack: Track<'track>> {
    Less(TTrack::SegmentUnknown, PhantomData<&'track ()>),
    Equal(SegmentLineFromStart<'track, TTrack>),
    Greater(TTrack::SegmentUnknown),
}

#[derive(Copy, Clone, Getters, CopyGetters)]
pub struct SegmentLineFromStart<'track, TTrack: Track<'track>> {
    #[getset(get = "pub")]
    segment: TTrack::SegmentUnknown,
    #[getset(get_copy = "pub")]
    loc_pos_type: LocPosType,
    #[getset(get_copy = "pub")]
    fraction: Ratio<f32>,
    #[getset(get_copy = "pub")]
    to_middle: Length<f32>,
    #[getset(get_copy = "pub")]
    to_left: Length<f32>,
    #[getset(get_copy = "pub")]
    to_right: Length<f32>,
}

impl<'track, TTrack: Track<'track>> std::fmt::Debug for SegmentLineFromStart<'track, TTrack> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SegmentLineFromStart")
            .field("segment id", &self.segment.id())
            .field("segment type", &self.segment.seg_type_discriminant())
            .field("loc_pos_type", &self.loc_pos_type)
            .field("fraction", &self.fraction)
            .field("to_middle", &self.to_middle)
            .field("to_left", &self.to_left)
            .field("to_right", &self.to_right)
            .finish()
    }
}

impl<'track, T: TrkLocPos<'track>> TrkLocPosExt<'track> for T {
    fn into_segment_line_from_start(
        &self,
    ) -> SegmentLineFromStart<'track, <Self as HasTrack<'track>>::Track> {
        SegmentLineFromStart {
            segment: self.seg(),
            loc_pos_type: self.type_(),
            fraction: match self.seg().seg_type() {
                TrackSegType::Corner(seg) => Angle::new::<radian>(self.raw_to_start()) / seg.arc(),
                TrackSegType::Straight(seg) => {
                    Length::new::<meter>(self.raw_to_start()) / seg.length()
                }
            },
            to_middle: self.to_middle(),
            to_left: self.to_left(),
            to_right: self.to_right(),
        }
    }
}

impl<'track, TTrack: Track<'track> + 'track> SegmentLineFromStart<'track, TTrack> {
    pub fn angle(&self) -> Angle<f32> {
        let start_angle = self.segment.angle(SegmentAngle::ZStart);
        let sign = -self.segment.seg_type_discriminant().sign_f32();
        match self.segment.seg_type() {
            TrackSegType::Corner(seg) => {
                start_angle + Angle::from(sign * self.fraction * seg.arc())
            }
            TrackSegType::Straight(_) => start_angle,
        }
    }

    fn to_localpoint_from_start_segment(&self) -> LengthLocalIsometry2<f32> {
        match self.segment.seg_type() {
            TrackSegType::Corner(segment) => {
                let sign = segment.seg_type_discriminant().sign_f32();
                let arc = segment.arc() * self.fraction;
                let start_to_center =
                    LengthVector2::from_length(Length::ZERO, segment.radius() * -sign);
                let center_to_point = LengthVector2::from_length(
                    Length::ZERO,
                    segment.radius() * sign + self.to_middle,
                );
                start_to_center.with_rotation_angle(Angle::ZERO)
                    << Angle::from(sign * arc * sign)
                    << center_to_point
            }
            TrackSegType::Straight(segment) => {
                let vector =
                    LengthVector2::from_length(segment.length() * self.fraction, self.to_middle);
                vector.with_rotation_angle(Angle::ZERO)
            }
        }
    }

    pub fn new_on_centerline(
        &self,
        segment: TTrack::SegmentUnknown,
        distance: Length<f32>,
    ) -> Self {
        let fraction = distance / segment.length();
        let width = segment.width_at_fraction(fraction);

        Self {
            segment,
            loc_pos_type: LocPosType::Segment,
            fraction,
            to_middle: Length::ZERO,
            to_left: width / 2.0f32,
            to_right: width / 2.0f32,
        }
    }

    pub fn distance_from_segment_start(&self) -> Length<f32> {
        self.fraction * self.segment.length()
    }

    pub fn width(&self) -> Length<f32> {
        self.segment.start_width() * (RATIO_ONE_32 - self.fraction)
            + self.segment.end_width() * self.fraction
    }

    fn extend_left(&mut self, segment: &tracktype!(TTrack;SegmentUnknown)) {
        self.to_left += segment.width_at_fraction(self.fraction);
    }

    fn reduce_left(&mut self, segment: &tracktype!(TTrack;SegmentUnknown)) {
        self.to_left -= segment.width_at_fraction(self.fraction);
    }
    fn extend_right(&mut self, segment: &tracktype!(TTrack;SegmentUnknown)) {
        self.to_right += segment.width_at_fraction(self.fraction);
    }

    fn reduce_right(&mut self, segment: &tracktype!(TTrack;SegmentUnknown)) {
        self.to_right -= segment.width_at_fraction(self.fraction);
    }

    fn move_left(&mut self) -> bool {
        let Some(next_seg) = self.segment.left_trackseg() else {
            return false;
        };
        let current_width = self.segment.width_at_fraction(self.fraction);
        let next_width = next_seg.width_at_fraction(self.fraction);

        self.to_right += current_width;
        self.to_middle += (current_width + next_width) / 2.0f32;
        self.to_left -= next_width;
        self.segment = next_seg;
        true
    }
    fn move_right(&mut self) -> bool {
        let Some(next_seg) = self.segment.right_trackseg() else {
            return false;
        };
        let current_width = self.segment.width_at_fraction(self.fraction);
        let next_width = next_seg.width_at_fraction(self.fraction);

        self.to_right -= current_width;
        self.to_middle -= (current_width + next_width) / 2.0f32;
        self.to_left += next_width;
        self.segment = next_seg;
        true
    }

    fn move_to_main(&mut self) -> bool {
        while self.segment.seg_type2().to_side() == TrackRelativeSide::ToRight {
            if !self.move_left() {
                break;
            }
        }
        while self.segment.seg_type2().to_side() == TrackRelativeSide::ToLeft {
            if !self.move_right() {
                break;
            }
        }
        self.segment.seg_type2() == TrackSegType2::Main
    }

    fn set_type(&mut self, new_type: LocPosType) {
        if self.loc_pos_type == new_type {
            return;
        }
        match self.loc_pos_type {
            LocPosType::Main => {}
            LocPosType::Segment => {
                self.move_to_main();
            }
            LocPosType::Track => {
                self.move_to_main();
                let mut next = self.segment.left_trackseg();
                while let Some(next_segment) = next {
                    self.reduce_left(&next_segment);
                    next = next_segment.left_trackseg();
                }
                next = self.segment.right_trackseg();
                while let Some(next_segment) = next {
                    self.reduce_right(&next_segment);
                    next = next_segment.right_trackseg();
                }
            }
        }
        self.loc_pos_type = new_type;
        match self.loc_pos_type {
            LocPosType::Main => {}
            LocPosType::Segment => {
                while self.to_left < Length::ZERO {
                    if !self.move_right() {
                        break;
                    }
                }
                while self.to_right < Length::ZERO {
                    if !self.move_left() {
                        break;
                    }
                }
            }
            LocPosType::Track => {
                let mut next = self.segment.left_trackseg();
                while let Some(next_segment) = next {
                    self.extend_left(&next_segment);
                    next = next_segment.left_trackseg();
                }
                next = self.segment.right_trackseg();
                while let Some(next_segment) = next {
                    self.extend_right(&next_segment);
                    next = next_segment.right_trackseg();
                }
            }
        }
    }
    pub fn track_local_to_global(&self, flag: TrackRelativeSide) -> LengthPoint2<f32> {
        let width = self.segment().width_at_fraction(self.fraction);

        let to_right = match flag {
            TrackRelativeSide::ToLeft => width - self.to_left(),
            TrackRelativeSide::ToRight => self.to_right(),
            TrackRelativeSide::ToMiddle => width / 2.0f32 + self.to_middle(),
        };

        match self.segment().seg_type() {
            crate::c_api::track::TrackSegType::Corner(seg) => {
                let sign = seg.seg_type_discriminant().sign_f32();
                let angle = seg.angle(SegmentAngle::ZStart)
                    + Angle::from(sign * seg.arc() * self.fraction());
                let r: Length<f32> = match seg.seg_type2() {
                    crate::c_api::track::TrackSegType2::Main
                    | crate::c_api::track::TrackSegType2::LeftSide
                    | crate::c_api::track::TrackSegType2::LeftBorder => {
                        seg.radius_right() + sign * self.to_right()
                    }
                    crate::c_api::track::TrackSegType2::RightSide
                    | crate::c_api::track::TrackSegType2::RightBorder => {
                        seg.radius_left() + sign * (seg.start_width() - width) - self.to_right()
                    }
                };
                (seg.center().xy().with_rotation_angle(angle)
                    << LengthVector2::from_length(Length::ZERO, sign * r))
                .to_point()
            }
            crate::c_api::track::TrackSegType::Straight(seg) => {
                let tr: Length<f32> = match seg.seg_type2() {
                    crate::c_api::track::TrackSegType2::Main
                    | crate::c_api::track::TrackSegType2::LeftSide
                    | crate::c_api::track::TrackSegType2::LeftBorder => to_right,
                    crate::c_api::track::TrackSegType2::RightSide
                    | crate::c_api::track::TrackSegType2::RightBorder => {
                        // width = start_width + pos.seg.kyl().value * pos.to_start
                        to_right + seg.start_width() - width
                    }
                };

                let vector = LengthVector2::from_length(seg.length_from_start(), -tr);
                seg.vertex(crate::c_api::track::SegmentCorner::StartRight)
                    .xy()
                    + vector
            }
        }
    }
    fn find_track_segment(
        this: &LengthPoint2<f32>,
        mut nearby_seg: TTrack::SegmentUnknown,
    ) -> Option<Self> {
        let mut direction = Ordering::Equal;
        let seg_id = nearby_seg.id();
        loop {
            match nearby_seg.track_direction::<TTrack>(&this) {
                SegmentLookup::Less(seg, PhantomData) => {
                    if std::mem::replace(&mut direction, Ordering::Less) == Ordering::Greater {
                        return None;
                    }
                    nearby_seg = seg.prev_trackseg().expect("Track is a loop");
                    if seg_id == nearby_seg.id() {
                        return None;
                    }
                }
                SegmentLookup::Equal(res) => {
                    return Some(res);
                }
                SegmentLookup::Greater(seg) => {
                    if std::mem::replace(&mut direction, Ordering::Greater) == Ordering::Less {
                        return None;
                    }
                    nearby_seg = seg.next_trackseg().expect("Track is a loop");
                    if seg_id == nearby_seg.id() {
                        return None;
                    }
                }
            }
        }
    }
    pub fn track_global_to_local(
        this: LengthPoint2<f32>,
        nearby_seg: TTrack::SegmentUnknown,
        loc_pos_type: LocPosType,
    ) -> Option<SegmentLineFromStart<'track, TTrack>> {
        let mut found_seg = SegmentLineFromStart::find_track_segment(&this, nearby_seg)?;
        found_seg.set_type(loc_pos_type);
        Some(found_seg)
    }
}

impl TrackSegType2 {
    pub fn to_side(&self) -> TrackRelativeSide {
        match self {
            TrackSegType2::Main => TrackRelativeSide::ToMiddle,
            TrackSegType2::LeftBorder | TrackSegType2::LeftSide => TrackRelativeSide::ToLeft,
            TrackSegType2::RightBorder | TrackSegType2::RightSide => TrackRelativeSide::ToRight,
        }
    }
}

impl<'track, T> RobotToolsTrackSegExt<'track> for T
where
    T: TrackSeg<'track>,
{
    fn rt_width(&self, to_start: Length<f32>) -> Length<f32> {
        self.width_at_fraction(to_start / self.length())
    }
    fn width_at_fraction(&self, fraction: Ratio<f32>) -> Length<f32> {
        self.start_width() * (Ratio::new::<ratio>(1.0f32) - fraction) + self.end_width()
    }

    fn vector_start_middle_to_end_middle(&self) -> LengthLocalIsometry2<f32> {
        match self.seg_type() {
            TrackSegType::Corner(segment) => {
                let sign = self.seg_type_discriminant().sign_f32(); // left is +
                let (sin, cos) = (segment.arc() * sign).sin_cos();
                LengthVector2::from_length(segment.length() * cos, segment.length() * sin)
                    .with_rotation_angle(segment.arc() * sign)
            }
            TrackSegType::Straight(segment) => {
                LengthVector2::from_length(segment.length(), Length::ZERO)
                    .with_rotation_angle(Angle::ZERO)
            }
        }
    }

    fn vector_from_start_middle(&self, corner: SegmentCorner) -> LengthLocalIsometry2<f32> {
        match corner {
            SegmentCorner::StartLeft => {
                LengthVector2::from_length(Length::ZERO, self.start_width() / 2.0f32)
                    .with_rotation_angle(Angle::ZERO)
            }
            SegmentCorner::StartRight => {
                LengthVector2::from_length(Length::ZERO, -self.start_width() / 2.0f32)
                    .with_rotation_angle(Angle::ZERO)
            }
            SegmentCorner::EndLeft => {
                self.vector_start_middle_to_end_middle()
                    << LengthVector2::from_length(Length::ZERO, self.end_width() / 2.0)
            }
            SegmentCorner::EndRight => {
                self.vector_start_middle_to_end_middle()
                    << LengthVector2::from_length(Length::ZERO, -self.end_width() / 2.0)
            }
        }
    }
    fn track_direction<TTrack: Track<'track, SegmentUnknown = Self>>(
        self,
        global_pos: &LengthPoint2<f32>,
    ) -> SegmentLookup<'track, TTrack> {
        let (fraction, to_middle) = match self.seg_type() {
            crate::c_api::track::TrackSegType::Corner(seg_corner) => {
                let center = seg_corner
                    .center()
                    .xy()
                    .with_rotation_angle(seg_corner.angle(SegmentAngle::ZStart));
                let relative_to_center = global_pos.localize(&center);
                let relative_angle = Angle::new::<radian>(std::f32::consts::PI / 2.0f32)
                    - relative_to_center.angle(
                        seg_corner
                            .seg_type_discriminant()
                            .try_into()
                            .expect("Not a straight"),
                    );
                let fraction: Ratio<f32> = (relative_angle
                    .closest_angle_to_range(Angle::ZERO..seg_corner.arc())
                    / seg_corner.arc());
                let to_middle = relative_to_center.norm()
                    - Length::new::<meter>(f32::midpoint(
                        seg_corner.radius_left().get::<meter>(),
                        seg_corner.radius_right().get::<meter>(),
                    ));
                (fraction, to_middle)
            }
            crate::c_api::track::TrackSegType::Straight(seg_straight) => {
                let global_pos_start_middle = LengthPoint3::midpoint(
                    &seg_straight.vertex(SegmentCorner::StartLeft),
                    &seg_straight.vertex(SegmentCorner::StartRight),
                )
                .xy()
                .with_rotation_angle(seg_straight.angle(SegmentAngle::ZStart));
                let relative_to_start_middle = global_pos.localize(&global_pos_start_middle);
                let fraction: Ratio<f32> =
                    relative_to_start_middle.forward() / seg_straight.length();
                (fraction, relative_to_start_middle.left())
            }
        };
        if fraction < Ratio::ZERO {
            SegmentLookup::Less(self, PhantomData)
        } else if fraction > Ratio::new::<ratio>(1f32) {
            SegmentLookup::Greater(self)
        } else {
            let width = self.width_at_fraction(fraction);
            SegmentLookup::Equal(SegmentLineFromStart::<'track, TTrack> {
                segment: self,
                loc_pos_type: LocPosType::Main,
                fraction,
                to_right: to_middle - width / 2.0f32,
                to_middle,
                to_left: width / 2.0f32 - to_middle,
            })
        }
    }
}
