use std::{cell::LazyCell, cmp::Ordering, f32::consts::PI, marker::PhantomData, ops::Mul};

use uom::ConstZero;

use crate::{
    algtools::{LengthGlobalIsometry2, LengthLocalIsometry2, LengthVector2},
    c_api::track::{
        SegmentAngle, SegmentCorner, TrackRelativeSide, TrackSeg, TrackSegCorner, TrackSegStraight,
        TrackSegType, TrkLocPos, TrkLocPosCorner, TrkLocPosStraight,
    },
    prelude::*,
};

pub struct RobotTools;

pub trait RobotToolsTrackSegExt {
    fn rt_width(&self, to_start: Length) -> Length;
}
enum SegmentLookup<
    'track,
    TTrackSeg: TrackSeg<'track>,
    TTrackCorner: TrackSegCorner<'track>,
    TTrackStraight: TrackSegStraight<'track>,
> {
    Less(TTrackSeg, PhantomData<&'track ()>),
    Equal {
        relative_to_ref: TrackSegType<
            (TTrackCorner, LengthLocalIsometry2, Angle),
            (TTrackStraight, LengthLocalIsometry2),
        >,
    },
    Greater(TTrackSeg),
}

impl RobotTools {
    pub fn track_get_width_corner<'track>(
        this: &impl TrackSegCorner<'track>,
        arc_to_start: Angle,
    ) -> Length {
        this.start_width() + arc_to_start.value * this.kyl()
    }
    pub fn track_get_width_straight<'track>(
        this: &impl TrackSegStraight<'track>,
        to_start: Length,
    ) -> Length {
        this.start_width() + to_start * this.kyl().value
    }

    fn track_get_width_location<'track>(pos: &impl TrkLocPos<'track>) -> Length {
        match pos.seg_type() {
            crate::c_api::track::TrackSegType::Corner(pos) => {
                Self::track_get_width_corner(&pos.seg_corner(), pos.arc_to_start())
            }
            crate::c_api::track::TrackSegType::Straight(pos) => {
                Self::track_get_width_straight(&pos.seg_straight(), pos.to_start())
            }
        }
    }

    pub fn track_local_to_global<'track>(
        pos: &impl TrkLocPos<'track>,
        flag: TrackRelativeSide,
    ) -> LengthPoint2 {
        let width = LazyCell::new(|| Self::track_get_width_location(pos));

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

    pub fn track_global_to_local<'track>(
        this: LengthPoint2,
        nearby_seg: impl TrackSeg<'track>,
    ) -> Option<LengthLocalIsometry2> {
        let segtype = Self::find_track_segment(this, nearby_seg)?;
        match segtype {
            TrackSegType::Corner((segment, from_center, arc_from_start)) => {
                todo!()
            }
            TrackSegType::Straight((segment, from_start_right)) => {
                let x_from_main_right = from_start_right.to_vector().right()
                    - (Self::track_get_width_straight(
                        &segment,
                        from_start_right.to_vector().forward(),
                    ) - segment.start_width())
                        / 2.0;
                todo!()
            }
        }
    }

    fn find_track_segment<'track, TTrackSeg: TrackSeg<'track>>(
        this: LengthPoint2,
        mut nearby_seg: TTrackSeg,
    ) -> Option<
        TrackSegType<
            (impl TrackSegCorner<'track>, LengthLocalIsometry2, Angle),
            (impl TrackSegStraight<'track>, LengthLocalIsometry2),
        >,
    > {
        let mut direction = Ordering::Equal;
        let seg_id = nearby_seg.id();
        loop {
            match Self::track_direction(nearby_seg, &this) {
                SegmentLookup::Less(seg, PhantomData) => {
                    if std::mem::replace(&mut direction, Ordering::Less) == Ordering::Greater {
                        return None;
                    }
                    nearby_seg = seg.prev_trackseg().expect("Track is a loop");
                    if seg_id == nearby_seg.id() {
                        return None;
                    }
                }
                SegmentLookup::Equal { relative_to_ref } => {
                    return Some(relative_to_ref);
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

    fn most_probable_radian(angle: f32, arc: f32) -> Ordering {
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

    fn track_direction<'track, 'this, TTrack: TrackSeg<'track>>(
        seg: TTrack,
        global_pos: &LengthPoint2,
    ) -> SegmentLookup<
        'track,
        TTrack,
        impl TrackSegCorner<'track> + use<'track, TTrack>,
        impl TrackSegStraight<'track> + use<'track, TTrack>,
    > {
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
                match Self::most_probable_radian(relative_angle, seg_corner.arc().get::<radian>()) {
                    Ordering::Less => SegmentLookup::Less(seg, PhantomData),
                    Ordering::Equal => SegmentLookup::Equal {
                        relative_to_ref: TrackSegType::Corner((
                            seg_corner,
                            relative_to_center,
                            Angle::new::<radian>(relative_angle),
                        )),
                    },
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
                    x @ _ if x < seg_straight.length() => SegmentLookup::Equal {
                        relative_to_ref: TrackSegType::Straight((
                            seg_straight,
                            relative_to_start_right,
                        )),
                    },
                    _ => SegmentLookup::Greater(seg),
                }
            }
        }
    }
}
