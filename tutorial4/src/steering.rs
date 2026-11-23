use std::{mem::MaybeUninit, sync::LazyLock};

use strum::IntoEnumIterator as _;
use torcs_sd_bindings::{
    algtools::{AngleDirection, AngleExt, LengthVector2, RatioExt as _},
    c_api::{
        car::{Car, CarCorner, CarInit, CarWithPrivate},
        tgf::PosLocalGlobal as _,
        track::{
            HasTrack, SegmentAngle, SegmentCorner, TrackRelativeSide, TrackSeg, TrackSegCorner,
            TrackSegType, TrkLocPos,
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
    lookahead_base: Length<f64>,
    lookahaed_time: Time<f64>,
    edge_margin: Length<f64>,
    rejoin_speed: Velocity<f64>,
}

impl Default for Consts {
    fn default() -> Self {
        Self {
            lookahead_base: Length::new::<meter>(8.0),
            lookahaed_time: Time::new::<second>(0.33),
            edge_margin: Length::new::<meter>(1.0), // metres from the car's corners
            rejoin_speed: Velocity::new::<meter_per_second>(5.0), // m/s at or beyond a road edge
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
        distance: Length<f64>,
        segment_count: usize,
    ) -> Option<LengthVector2<f64>> {
        let position = car.trkpos();
        let mut next_segment = [Some(position.seg()), Some(position.seg())];
        let pos = position.into_segment_line_from_start();
        if !distance.is_finite() || distance < Length::ZERO {
            return None;
        }
        let mut along = pos.distance_from_segment_start().to_f::<f64>() + distance;
        for _visited in 0..=segment_count {
            let [Some(segment), Some(segment2)] = next_segment else {
                break;
            };
            if segment.length() > Length::ZERO && along <= segment.length().to_f::<f64>() {
                let target_local = pos.new_on_centerline(segment, along.to_f::<f32>());
                let target_global = target_local.track_local_to_global(TrackRelativeSide::ToMiddle);
                let car_global = pos
                    .track_local_to_global(TrackRelativeSide::ToMiddle)
                    .with_rotation_angle(car.yaw());
                let target_carlocal = target_global.localize(&car_global).to_f();
                return Some(target_carlocal);
            }
            along -= segment2.length().to_f::<f64>();
            next_segment = [segment2.next_trackseg(), segment2.next_trackseg()];
        }
        return None;
    }

    fn steer_toward<'track>(
        car: &impl CarWithPrivate<'track>,
        relative_target_vector: LengthVector2<f64>,
    ) -> Ratio<f64> {
        let angle = relative_target_vector
            .angle(AngleDirection::AntiClockwise)
            .norm_pi_pi();
        Ratio::new::<ratio>(
            (angle / car.init().steer_lock().to_f())
                .get::<ratio>()
                .clamp(-1.0f64, 1.0f64),
        )
    }

    pub fn choose_steering<'track>(
        car: &impl CarWithPrivate<'track>,
        nsegs: usize,
        track_length: Length<f64>,
        consts: &Consts,
    ) -> Ratio<f64> {
        let requested = consts.lookahead_base
            + consts.lookahaed_time * Velocity::ZERO.max(car.speed().x().to_f());
        let lookahead = Length::ZERO
            .max(requested)
            .min(Length::ZERO.max(track_length / 2.0f64));
        if USE_LOOKAHEAD {
            if let Some(target) = Self::target_ahead(car, lookahead, nsegs) {
                return Self::steer_toward(car, target);
            }
        }
        let carpos = car.trkpos().into_segment_line_from_start();
        let mut angle = (carpos.angle().to_f() - car.yaw().to_f()).norm_pi_pi();
        angle -= Angle::from(
            carpos.to_middle().to_f() / Length::new::<meter>(1.0f64).max(carpos.width().to_f()),
        );
        if car.init().steer_lock() > Angle::ZERO {
            Ratio::new::<ratio>(
                (angle / car.init().steer_lock().to_f())
                    .get::<ratio>()
                    .clamp(-1.0f64, 1.0f64),
            )
        } else {
            Ratio::ZERO
        }
    }

    fn road_clearance<'track, TCar: CarWithPrivate<'track>>(car: &TCar) -> Length<f64> {
        let mut clearance = Length::new::<meter>(f64::INFINITY);
        for corner in CarCorner::iter() {
            let corner = car.corner(corner).global_pos().xy();
            let Some(local_corner) =
                SegmentLineFromStart::<<TCar as HasTrack<'track>>::Track>::track_global_to_local(
                    corner,
                    car.trkpos().seg(),
                    torcs_sd_bindings::c_api::track::LocPosType::Main,
                )
            else {
                continue;
            };
            clearance = clearance
                .min(local_corner.to_left().to_f())
                .min(local_corner.to_right().to_f());
        }
        clearance
    }

    pub fn edge_speed_limit<'track>(
        car: &impl CarWithPrivate<'track>,
        target_speed: Velocity<f64>,
        consts: &Consts,
    ) -> Velocity<f64> {
        if !ENABLE_EDGE_FEEDBACK {
            return target_speed;
        }
        let fraction = (Self::road_clearance(car) / consts.edge_margin).clamp_0_1();
        let slow = target_speed.min(consts.rejoin_speed);
        slow + fraction * (target_speed - slow)
    }

    pub fn experimental_radius<'track>(
        segment: &impl TrackSegCorner<'track>,
        progress: Length<f64>,
        segment_count: usize,
    ) -> Length<f64> {
        let mut arc: Angle<f64> = Angle::ZERO.max(
            segment.arc().to_f::<f64>() - Angle::from(progress / segment.radius().to_f::<f64>()),
        );
        let mut next = segment.next_trackseg();
        for _i in 1..segment_count {
            let Some(nextseg) = next else {
                break;
            };
            if nextseg.id() == segment.id()
                || nextseg.seg_type_discriminant() != segment.seg_type_discriminant()
                || arc > Angle::new::<radian>(std::f64::consts::PI / 2.0f64)
            {
                break;
            }
            let TrackSegType::Corner(next_corner) = nextseg.seg_type() else {
                unreachable!("Seg type discriminant checked above");
            };
            arc += Angle::ZERO.max(next_corner.arc().to_f::<f64>());
            next = nextseg.next_trackseg();
        }
        let fraction: f64 =
            0.05f64.max(1.0f64.min(arc.get::<radian>() / std::f64::consts::PI / 2.0));
        let estimate: Length<f64> = (segment.radius().to_f::<f64>()
            + segment.width().to_f::<f64>() / 2.0)
            / f64::sqrt(fraction);
        estimate.min(1.5 * segment.radius().to_f::<f64>())
    }
}
