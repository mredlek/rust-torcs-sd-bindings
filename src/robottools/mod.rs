use std::{cell::LazyCell, cmp::Ordering, f32::consts::PI, marker::PhantomData, ops::Mul};

use uom::ConstZero;

use crate::{
    algtools::{LengthGlobalIsometry2, LengthLocalIsometry2, LengthVector2},
    c_api::{
        car::DriverType::Robot,
        track::{
            SegmentAngle, SegmentCorner, Track, TrackRelativeSide, TrackSeg, TrackSegCorner,
            TrackSegStraight, TrackSegType, TrackTypes, TrkLocPos, TrkLocPosCorner,
            TrkLocPosStraight,
        },
    },
    prelude::*,
};

pub struct RobotTools<'track, TTrackTypes: TrackTypes<'track>>(PhantomData<&'track TTrackTypes>);

pub trait RobotToolsTrackSegExt {
    fn rt_width(&self, to_start: Length) -> Length;
}
enum SegmentLookup<'track, TTrackTypes: TrackTypes<'track>> {
    Less(TTrackTypes::SegmentUnknown, PhantomData<&'track ()>),
    Equal {
        segment: TTrackTypes::SegmentUnknown,
        segment_right_point: LengthGlobalIsometry2,
        fraction: f32,
    },
    Greater(TTrackTypes::SegmentUnknown),
}

struct FoundTrackSegment<'track, TTrackTypes: TrackTypes<'track>> {
    segment: TTrackTypes::SegmentUnknown,
    segment_right_point: LengthGlobalIsometry2,
    fraction: f32,
}

impl<'track, TTrackTypes: TrackTypes<'track>> RobotTools<'track, TTrackTypes> {
    pub fn new(_track: impl Track<'track>) -> Self {
        RobotTools(PhantomData)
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
                    << LengthVector2::from_length(sign * r, Length::ZERO))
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
                let vector = LengthVector2::from_length(tr, seg.length_from_start());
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
    ) -> Option<LengthLocalIsometry2> {
        let found_seg = self.find_track_segment(&this, nearby_seg)?;
        let mut side_segment = found_seg.segment;
        let mut target_to_right = this
            .with_rotation_angle(Angle::ZERO)
            .localize(&found_seg.segment_right_point)
            .to_vector()
            .right();
        if target_to_right < Length::ZERO {
            while target_to_right < Length::ZERO {
                let Some(next) = side_segment.right_trackseg() else {
                    return None;
                };
                target_to_right += next.end_width() * found_seg.fraction
                    + next.start_width() * (1.0f32 - found_seg.fraction);
                side_segment = next;
            }
        } else {
            loop {
                let segment_width = side_segment.end_width() * found_seg.fraction
                    + side_segment.start_width() * (1.0f32 - found_seg.fraction);
                if target_to_right > segment_width {
                    target_to_right -= segment_width;
                }
                let Some(next) = side_segment.left_trackseg() else {
                    return None;
                };
                side_segment = next;
            }
        }
        // We found the exact Vector
        todo!()
    }

    fn find_track_segment(
        &self,
        this: &LengthPoint2,
        mut nearby_seg: TTrackTypes::SegmentUnknown,
    ) -> Option<FoundTrackSegment<'track, TTrackTypes>> {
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
                SegmentLookup::Equal {
                    segment,
                    segment_right_point,
                    fraction,
                } => {
                    return Some(FoundTrackSegment {
                        segment,
                        segment_right_point,
                        fraction,
                    });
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

    fn most_probable_radian(&self, angle: f32, arc: f32) -> Ordering {
        if angle < f32::ZERO {
            if angle > -std::f32::consts::PI + arc / 2.0f32 {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        } else {
            if angle < arc {
                Ordering::Equal
            } else {
                Ordering::Greater
            }
        }
    }

    fn track_direction(
        &self,
        seg: TTrackTypes::SegmentUnknown,
        global_pos: &LengthPoint2,
    ) -> SegmentLookup<'track, TTrackTypes> {
        let global_pos = global_pos.with_rotation_angle(Angle::ZERO);

        match seg.seg_type() {
            crate::c_api::track::TrackSegType::Corner(seg_corner) => {
                let center = seg_corner
                    .center()
                    .xy()
                    .with_rotation_angle(seg_corner.angle(SegmentAngle::ZStart));
                let relative_to_center = global_pos.localize(&center);
                let relative_angle = f32::atan2(
                    relative_to_center.to_vector().forward().get::<meter>(),
                    relative_to_center.to_vector().right().get::<meter>(),
                );
                match self.most_probable_radian(relative_angle, seg_corner.arc().get::<radian>()) {
                    Ordering::Less => SegmentLookup::Less(seg, PhantomData),
                    Ordering::Equal => {
                        let fraction = relative_angle / seg_corner.arc().get::<radian>();
                        let rotated_center = center
                            << seg_corner.seg_type_discriminant().sign_f32()
                                * Angle::new::<radian>(relative_angle);
                        let width_at_fraction = fraction * seg_corner.start_width()
                            + (1.0 - fraction) * seg_corner.end_width();
                        let to_segment_right_vector = LengthVector2::from_length(
                            -seg_corner.seg_type_discriminant().sign_f32()
                                * seg_corner.radius_right()
                                + (width_at_fraction - seg_corner.start_width()) / 2.0,
                            Length::ZERO,
                        );
                        let segment_right_point = rotated_center << to_segment_right_vector;
                        SegmentLookup::Equal {
                            segment: seg,
                            segment_right_point,
                            fraction,
                        }
                    }
                    Ordering::Greater => SegmentLookup::Greater(seg),
                }
            }
            crate::c_api::track::TrackSegType::Straight(seg_straight) => {
                let global_pos_start_right = seg_straight
                    .vertex(SegmentCorner::StartRight)
                    .xy()
                    .with_rotation_angle(seg_straight.angle(SegmentAngle::ZStart));
                let relative_to_start_right = global_pos.localize(&global_pos_start_right);
                match relative_to_start_right.to_vector().forward() {
                    x @ _ if x < <Length as ConstZero>::ZERO => {
                        SegmentLookup::Less(seg, PhantomData)
                    }
                    x @ _ if x < seg_straight.length() => {
                        let fraction = x.value / seg_straight.length().value;
                        let width_at_fraction = fraction * seg_straight.start_width()
                            + (1.0 - fraction) * seg_straight.end_width();
                        let width_correction =
                            (width_at_fraction - seg_straight.start_width()) / 2.0;
                        let to_right_vector = LengthVector2::from_length(width_correction, x);
                        SegmentLookup::Equal {
                            segment: seg,
                            segment_right_point: global_pos_start_right << to_right_vector,
                            fraction,
                        }
                    }
                    _ => SegmentLookup::Greater(seg),
                }
            }
        }
    }
}
