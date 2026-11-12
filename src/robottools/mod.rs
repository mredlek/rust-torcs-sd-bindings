use std::{
    cell::LazyCell,
    cmp::Ordering,
    f32::consts::PI,
    fmt::{Debug, Formatter},
    marker::PhantomData,
    ops::{Mul, Range},
};

use getset::{CopyGetters, Getters};
use uom::{si::angle::degree, ConstZero};

use crate::{
    algtools::{LengthGlobalIsometry2, LengthLocalIsometry2, LengthVector2},
    c_api::{
        car::DriverType::Robot,
        track::{
            tracktype, HasTrackTypes, LocPosType, SegmentAngle, SegmentCorner, Track,
            TrackRelativeSide, TrackSeg, TrackSegCorner, TrackSegStraight, TrackSegType,
            TrackSegType2, TrackTypes, TrkLocPos, TrkLocPosCorner, TrkLocPosStraight,
        },
    },
    ffi::tTrkLocPos,
    prelude::*,
    robot::{RobotTypesRace, RobotTypesTrack},
};

pub struct RobotTools<'track, TTrackTypes: TrackTypes<'track>>(PhantomData<&'track TTrackTypes>);

pub trait RobotToolsTrackSegExt {
    fn rt_width(&self, to_start: Length) -> Length;
}
enum SegmentLookup<'track, TTrackTypes: TrackTypes<'track>> {
    Less(TTrackTypes::SegmentUnknown, PhantomData<&'track ()>),
    Equal(SegmentLineFromStart<'track, TTrackTypes>),
    Greater(TTrackTypes::SegmentUnknown),
}

#[derive(Copy, Clone, Getters, CopyGetters)]
pub struct SegmentLineFromStart<'track, TTrackTypes: TrackTypes<'track>> {
    #[getset(get = "pub")]
    segment: TTrackTypes::SegmentUnknown,
    #[getset(get_copy = "pub")]
    loc_pos_type: LocPosType,
    #[getset(get_copy = "pub")]
    fraction: f32,
    #[getset(get_copy = "pub")]
    to_middle: Length,
    #[getset(get_copy = "pub")]
    to_left: Length,
    #[getset(get_copy = "pub")]
    to_right: Length,
}

impl<'track, TTrackTypes: TrackTypes<'track>> std::fmt::Debug
    for SegmentLineFromStart<'track, TTrackTypes>
{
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

pub fn get_robottools<
    'module: 'track,
    'track: 'race,
    'race,
    RT: RobotTypesRace<'module, 'track, 'race>,
>(
    _types: &RT,
) -> RobotTools<'track, <RT::Track as HasTrackTypes<'track>>::TrackTypes> {
    RobotTools(PhantomData)
}

impl<'track: 'this, 'this, TTrackTypes: TrackTypes<'track>> RobotTools<'track, TTrackTypes> {
    pub fn new(_track: impl Track<'track>) -> Self {
        RobotTools(PhantomData)
    }

    pub fn width_at_fraction(this: &TTrackTypes::SegmentUnknown, fraction: f32) -> Length {
        this.start_width() * (1.0f32 - fraction) + this.end_width()
    }

    pub fn track_get_width_corner(
        &self,
        this: &TTrackTypes::SegmentCorner,
        arc_to_start: Angle,
    ) -> Length {
        this.start_width() + arc_to_start.value * this.kyl()
    }
    pub fn track_get_width_straight(
        &self,
        this: &TTrackTypes::SegmentStraight,
        to_start: Length,
    ) -> Length {
        this.start_width() + to_start * this.kyl().value
    }

    fn track_get_width_location(&self, pos: &TTrackTypes::TrkLocPosUnknown) -> Length {
        match pos.seg_type() {
            crate::c_api::track::TrackSegType::Corner(pos) => {
                self.track_get_width_corner(&pos.seg_corner(), pos.arc_to_start())
            }
            crate::c_api::track::TrackSegType::Straight(pos) => {
                self.track_get_width_straight(&pos.seg_straight(), pos.to_start())
            }
        }
    }

    pub fn track_local_to_global(
        &self,
        pos: &TTrackTypes::TrkLocPosUnknown,
        flag: TrackRelativeSide,
    ) -> LengthPoint2 {
        let width = LazyCell::new(|| self.track_get_width_location(pos));

        let to_right = match flag {
            TrackRelativeSide::ToLeft => *width - pos.to_left(),
            TrackRelativeSide::ToRight => pos.to_right(),
            TrackRelativeSide::ToMiddle => *width / 2.0f32 + pos.to_middle(),
        };

        match pos.seg_type() {
            crate::c_api::track::TrackSegType::Corner(pos) => {
                let seg = pos.seg_corner();
                let sign = seg.seg_type_discriminant().sign_f32();
                let angle = seg.angle(SegmentAngle::ZStart) + sign * pos.arc_to_start();
                let r: Length = match seg.seg_type2() {
                    crate::c_api::track::TrackSegType2::Main
                    | crate::c_api::track::TrackSegType2::LeftSide
                    | crate::c_api::track::TrackSegType2::LeftBorder => {
                        seg.radius_right() + sign * pos.to_right()
                    }
                    crate::c_api::track::TrackSegType2::RightSide
                    | crate::c_api::track::TrackSegType2::RightBorder => {
                        seg.radius_left() + sign * (seg.start_width() - *width) - pos.to_right()
                    }
                };
                (seg.center().xy().with_rotation_angle(angle)
                    << LengthVector2::from_length(Length::ZERO, sign * r))
                .to_point()
            }
            crate::c_api::track::TrackSegType::Straight(pos) => {
                let seg = pos.seg_straight();
                let tr: Length = match seg.seg_type2() {
                    crate::c_api::track::TrackSegType2::Main
                    | crate::c_api::track::TrackSegType2::LeftSide
                    | crate::c_api::track::TrackSegType2::LeftBorder => to_right,
                    crate::c_api::track::TrackSegType2::RightSide
                    | crate::c_api::track::TrackSegType2::RightBorder => {
                        // width = start_width + pos.seg.kyl().value * pos.to_start
                        to_right + seg.start_width() - *width
                    }
                };

                let vector = LengthVector2::from_length(seg.length_from_start(), -tr);
                seg.vertex(crate::c_api::track::SegmentCorner::StartRight)
                    .xy()
                    + vector
            }
        }
    }

    pub fn track_global_to_local(
        &self,
        this: LengthPoint2,
        nearby_seg: TTrackTypes::SegmentUnknown,
        loc_pos_type: LocPosType,
    ) -> Option<SegmentLineFromStart<'track, TTrackTypes>> {
        println!("track_global_to_local");
        let mut found_seg = self.find_track_segment(&this, nearby_seg)?;
        found_seg.set_type(loc_pos_type);
        Some(found_seg)
    }

    fn find_track_segment(
        &self,
        this: &LengthPoint2,
        mut nearby_seg: TTrackTypes::SegmentUnknown,
    ) -> Option<SegmentLineFromStart<'track, TTrackTypes>> {
        let mut direction = Ordering::Equal;
        let seg_id = nearby_seg.id();
        loop {
            match self.track_direction(nearby_seg, &this) {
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

    fn closest_angle_to_range(angle: Angle, best_range: Range<Angle>) -> Angle {
        let min_angle = best_range.start - (best_range.end - best_range.start) / 2.0;
        Angle::new::<radian>(
            (angle + min_angle)
                .get::<radian>()
                .rem_euclid(std::f32::consts::TAU),
        ) - angle
    }

    fn track_direction(
        &self,
        seg: TTrackTypes::SegmentUnknown,
        global_pos: &LengthPoint2,
    ) -> SegmentLookup<'track, TTrackTypes> {
        println!(
            "Track direction of segment {} and {:?}",
            seg.id(),
            global_pos
        );
        let global_pos = global_pos.with_rotation_angle(Angle::ZERO);
        println!("global_pos: {:?}", global_pos);

        let (fraction, to_middle) = match seg.seg_type() {
            crate::c_api::track::TrackSegType::Corner(seg_corner) => {
                println!("Corner");
                let center = seg_corner
                    .center()
                    .xy()
                    .with_rotation_angle(seg_corner.angle(SegmentAngle::ZStart));
                println!("center: {:?}", center);
                let relative_to_center = global_pos.localize(&center);
                println!("relative_to_center: {:?}", relative_to_center);
                let relative_angle = relative_to_center.angle(
                    seg_corner
                        .seg_type_discriminant()
                        .try_into()
                        .expect("Corner is not straight"),
                );
                println!("relative_angle: {:?}", relative_angle.get::<degree>());
                let fraction =
                    Self::closest_angle_to_range(relative_angle, Angle::ZERO..seg_corner.arc())
                        .value
                        / seg_corner.arc().value;
                println!("fraction: {:?}", fraction);
                let to_middle = relative_to_center.norm()
                    - Length::new::<meter>(f32::midpoint(
                        seg_corner.radius_left().get::<meter>(),
                        seg_corner.radius_right().get::<meter>(),
                    ));
                println!("to_middle: {:?}", to_middle);
                (fraction, to_middle)
            }
            crate::c_api::track::TrackSegType::Straight(seg_straight) => {
                println!("Straight");
                let global_pos_start_middle = LengthPoint3::midpoint(
                    &seg_straight.vertex(SegmentCorner::StartLeft),
                    &seg_straight.vertex(SegmentCorner::StartRight),
                )
                .xy()
                .with_rotation_angle(seg_straight.angle(SegmentAngle::ZStart));
                let relative_to_start_middle = global_pos.localize(&global_pos_start_middle);
                let fraction = relative_to_start_middle.to_vector().forward().value
                    / seg_straight.length().value;
                (fraction, relative_to_start_middle.to_vector().left())
            }
        };
        if fraction < f32::ZERO {
            SegmentLookup::Less(seg, PhantomData)
        } else if fraction > 1f32 {
            SegmentLookup::Greater(seg)
        } else {
            let width = Self::width_at_fraction(&seg, fraction);
            SegmentLookup::Equal(SegmentLineFromStart {
                segment: seg,
                loc_pos_type: LocPosType::Main,
                fraction,
                to_right: to_middle - width / 2.0f32,
                to_middle,
                to_left: to_middle + width / 2.0f32,
            })
        }
    }
}

impl<'track, TTrackTypes: TrackTypes<'track> + 'track> SegmentLineFromStart<'track, TTrackTypes> {
    pub fn angle(&self) -> Angle {
        let start_angle = self.segment.angle(SegmentAngle::ZStart);
        let sign = -self.segment.seg_type_discriminant().sign_f32();
        match self.segment.seg_type() {
            TrackSegType::Corner(seg) => start_angle + sign * seg.arc() * self.fraction,
            TrackSegType::Straight(_) => start_angle,
        }
    }

    pub fn width(&self) -> Length {
        self.segment.start_width() * (1.0f32 - self.fraction)
            + self.segment.end_width() * self.fraction
    }

    pub fn from_loc_pos(locpos: <TTrackTypes as TrackTypes<'track>>::TrkLocPosUnknown) -> Self {
        Self {
            segment: locpos.seg(),
            loc_pos_type: locpos.type_(),
            fraction: match locpos.seg().seg_type() {
                TrackSegType::Corner(seg) => locpos.raw_to_start() / seg.arc().get::<radian>(),
                TrackSegType::Straight(seg) => locpos.raw_to_start() / seg.length().get::<meter>(),
            },
            to_middle: locpos.to_middle(),
            to_left: locpos.to_left(),
            to_right: locpos.to_right(),
        }
    }

    fn extend_left(&mut self, segment: &tracktype!(TTrackTypes;SegmentUnknown)) {
        self.to_left -=
            RobotTools::<'track, TTrackTypes>::width_at_fraction(segment, self.fraction);
    }

    fn reduce_left(&mut self, segment: &tracktype!(TTrackTypes;SegmentUnknown)) {
        self.to_left +=
            RobotTools::<'track, TTrackTypes>::width_at_fraction(segment, self.fraction);
    }
    fn extend_right(&mut self, segment: &tracktype!(TTrackTypes;SegmentUnknown)) {
        self.to_right -=
            RobotTools::<'track, TTrackTypes>::width_at_fraction(segment, self.fraction);
    }

    fn reduce_right(&mut self, segment: &tracktype!(TTrackTypes;SegmentUnknown)) {
        self.to_right +=
            RobotTools::<'track, TTrackTypes>::width_at_fraction(segment, self.fraction);
    }

    fn move_left(&mut self) -> bool {
        let Some(next_seg) = self.segment.left_trackseg() else {
            return false;
        };
        let current_width =
            RobotTools::<'track, TTrackTypes>::width_at_fraction(&self.segment, self.fraction);
        let next_width =
            RobotTools::<'track, TTrackTypes>::width_at_fraction(&next_seg, self.fraction);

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
        let current_width =
            RobotTools::<'track, TTrackTypes>::width_at_fraction(&self.segment, self.fraction);
        let next_width =
            RobotTools::<'track, TTrackTypes>::width_at_fraction(&next_seg, self.fraction);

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
