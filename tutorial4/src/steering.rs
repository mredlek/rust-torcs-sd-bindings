use std::{mem::MaybeUninit, sync::LazyLock};

use torcs_sd_bindings::{
    algtools::Length64Vector2,
    c_api::{
        car::CarWithPrivate,
        track::{
            SegmentCorner, TrackRelativeSide, TrackSeg, TrackSegCorner, TrackSegType, TrkLocPos,
        },
    },
    prelude::*,
    robottools::{SegmentLineFromStart, TrkLocPosExt as _},
};
use uom::ConstZero as _;

pub static CONSTS: LazyLock<Consts> = LazyLock::<Consts>::new(|| Consts::default());

const USE_LOOKAHEAD: bool = true;
const ENABLE_EDGE_FEEDBACK: bool = true;
pub struct Consts {
    lookahead_base: Length64,
    lookahaed_time: Time64,
    edge_margin: Length64,
    rejoin_speed: Velocity64,
}

impl Default for Consts {
    fn default() -> Self {
        Self {
            lookahead_base: Length64::new::<meter>(8.0),
            lookahaed_time: Time64::new::<second>(0.33),
            edge_margin: Length64::new::<meter>(1.0), // metres from the car's corners
            rejoin_speed: Velocity64::new::<meter_per_second>(5.0), // m/s at or beyond a road edge
        }
    }
}

pub struct Steering {}

impl Steering {
    /*
        centerlinePoint(const tTrackSeg* segment, double distance)
            2 {
        >>  3     const Vector2 start{(segment->vertex[TR_SL].x + segment->vertex[TR_SR].x) / 2.0,
        >>  4         (segment->vertex[TR_SL].y + segment->vertex[TR_SR].y) / 2.0};
            5     const double along = std::max(0.0, std::min(double(segment->length), distance));
        >>  6     if (segment->type == TR_STR) {
        >>  7         const Vector2 end{(segment->vertex[TR_EL].x + segment->vertex[TR_ER].x) / 2.0,
        >>  8             (segment->vertex[TR_EL].y + segment->vertex[TR_ER].y) / 2.0};
            9         return segment->length > 0.0 ? start + (end - start) * (along / segment->length) : start;
           10     }
           11     const Vector2 center{segment->center.x, segment->center.y};
        >> 12     const double sign = segment->type == TR_LFT ? 1.0 : -1.0;
           13     return segment->radius > 0.0 ? start.rotated(center, sign * along / segment->radius) : start;
           14 }
           15

    7
        6 bool
    >>  5 targetAhead(const tTrkLocPos& position, double distance, int segmentCount, Vector2& target)
        4 {
    >>  3     const tTrackSeg* segment = position.seg;
        2     if (!segment || !std::isfinite(distance) || distance < 0.0) {
        1         return false;
      61      }
        1     double along = segmentProgress(position) + distance;
        2     // One complete lap may finish in the starting segment: allow nseg + 1 visits.
        3     for (int visited = 0; visited <= segmentCount && segment; ++visited) {
        4         if (segment->length > 0.0 && along <= segment->length) {
        5             target = centerlinePoint(segment, along);
        6             return true;
        7         }
        8         along -= std::max(0.0, double(segment->length));
        9         segment = segment->next;
       10     }
       11     return false;
       12 }
       13
             */

    fn target_ahead<'track>(
        car: &impl CarWithPrivate<'track>,
        distance: Length64,
        segment_count: usize,
    ) -> Option<Length64Vector2> {
        let position = car.trkpos();
        let mut next_segment = [Some(position.seg()), Some(position.seg())];
        let pos = position.into_segment_line_from_start();
        if !distance.is_finite() || distance < Length64::ZERO {
            return None;
        }
        let mut along = pos.distance_from_segment_start().to_64() + distance;
        for _visited in 0..=segment_count {
            let [Some(segment), Some(segment2)] = next_segment else {
                break;
            };
            if segment.length() > Length::ZERO && along <= segment.length().to_64() {
                let target_local = pos.new_on_centerline(segment, along.from_64());
                let target_global = target_local.track_local_to_global(TrackRelativeSide::ToMiddle);
                let car_global = pos
                    .track_local_to_global(TrackRelativeSide::ToMiddle)
                    .with_rotation_angle(car.yaw());
                return Some(target_global.localize(&car_global).to_64());
            }
            along -= segment2.length().to_64();
            next_segment = [segment2.next_trackseg(), segment2.next_trackseg()];
        }
        return None;
    }

    pub fn experimental_radius<'track>(
        segment: &impl TrackSegCorner<'track>,
        progress: Length64,
        segment_count: usize,
    ) -> Length64 {
        let mut arc: Angle64 = Angle64::ZERO
            .max(segment.arc().to_64() - Angle64::from(progress / segment.radius().to_64()));
        let mut next = segment.next_trackseg();
        for _i in 1..segment_count {
            let Some(nextseg) = next else {
                break;
            };
            if nextseg.id() == segment.id()
                || nextseg.seg_type_discriminant() != segment.seg_type_discriminant()
                || arc > Angle64::new::<radian>(std::f64::consts::PI / 2.0f64)
            {
                break;
            }
            let TrackSegType::Corner(next_corner) = nextseg.seg_type() else {
                unreachable!("Seg type discriminant checked above");
            };
            arc += Angle64::ZERO.max(next_corner.arc().to_64());
            next = nextseg.next_trackseg();
        }
        let fraction: f64 =
            0.05f64.max(1.0f64.min(arc.get::<radian>() / std::f64::consts::PI / 2.0));
        let estimate: Length64 =
            (segment.radius().to_64() + segment.width().to_64() / 2.0) / f64::sqrt(fraction);
        estimate.min(1.5 * segment.radius().to_64())
    }
}
