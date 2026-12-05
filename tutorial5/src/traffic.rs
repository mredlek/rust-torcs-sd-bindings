use std::marker::PhantomData;

use torcs_sd_bindings::algtools::{LengthVector2, QuantityNumExt as _};
use torcs_sd_bindings::c_api::car::{Car, CarInit};
use torcs_sd_bindings::c_api::track::{TrackSeg, TrackSegType, TrkLocPos as _};
use torcs_sd_bindings::prelude::{Acceleration, Velocity};
use uom::ConstZero as _;

static ENABLE_PASSING: bool = true;
use torcs_sd_bindings::prelude::*;
use torcs_sd_bindings::robottools::TrkLocPosExt;

const MIN_GAP: Length<f64> = Length::new_const::<meter>(5.0f64);
const FOLLOW_TIME: Time<f64> = Time::new_const::<second>(1.0f64);
const SIDE_GAP: Length<f64> = Length::new_const::<meter>(1.2f64);
const ROAD_MARGIN: Length<f64> = Length::new_const::<meter>(1.2f64);
const OFFSET_RATE: Velocity<f64> = Velocity::new_const::<meter_per_second>(0.8f64);
const PREDICTION_TIME: Time<f64> = Time::new_const::<second>(3.0f64);
const FOLLOW_DECELERATION: Acceleration<f64> =
    Acceleration::new_const::<meter_per_second_squared>(3.0f64);
const LATERAL_RESPONSE: Time<f64> = Time::new_const::<second>(0.6f64);
const HOLD_TIME: Time<f64> = Time::new_const::<second>(1.0f64);
const CLEAR_REJOIN_SPEED: Velocity<f64> = Velocity::new_const::<meter_per_second>(2.0f64);

pub enum Mode {
    Cruising,
    Following,
    Passing,
    Returning,
    Holding,
}

struct Traffic;

struct TrafficCar<'track, TCar: Car<'track>> {
    car: TCar,
    along: Length<f64>,           // signed center distance from our car, metres
    lateral: Length<f64>,         // center offset from road centerline, positive left
    speed: Velocity<f64>,         // world velocity projected along the road, m/s
    lateral_speed: Velocity<f64>, // world velocity projected onto the left normal, m/s
    half_length: Length<f64>,     // footprint projection onto the road tangent
    half_width: Length<f64>,      // footprint projection onto the left normal
    _data: PhantomData<&'track ()>,
}

impl<'track, TCar: Car<'track>> TrafficCar<'track, TCar> {
    fn new(car: TCar) -> Self {
        let trkpos = car.trkpos().into_segment_line_from_start();
        let angle = (car.yaw() - trkpos.angle()).to_f::<f64>();
        let (s, c) = angle.sin_cos();
        let (s_abs, c_abs) = (s.abs(), c.abs());
        let along =
            (trkpos.segment().length_from_start() + trkpos.distance_from_segment_start()).to_f();
        let lateral = trkpos.to_middle().to_f();
        let speed = car.speed_global().x().to_f() * c + car.speed_global().y().to_f() * s;
        let lateral_speed = -car.speed_global().x().to_f() * s + car.speed_global().y().to_f() * c;
        let half_length = (car.init().dimension().x().to_f() * c_abs
            + car.init().dimension().y().to_f() * s_abs)
            * 0.5f64;
        let half_width = (car.init().dimension().x().to_f() * s_abs
            + car.init().dimension().y().to_f() * c_abs)
            * 0.5f64;

        Self {
            car,
            along,
            lateral,
            speed,
            lateral_speed,
            half_length,
            half_width,
            _data: PhantomData,
        }
    }
}

impl Traffic {
    fn approach(
        value: Length<f64>,
        target: Length<f64>,
        maximum_change: Length<f64>,
    ) -> Length<f64> {
        let change = maximum_change.max(Length::ZERO);
        value + (target - value).clamp(-change, change)
    }

    fn offset_target<'track>(
        car: &impl Car<'track>,
        offset: f64,
        count: i32,
        length: Length<f64>,
    ) -> Option<LengthVector2<f64>> {
        let mut segment = car.trkpos().seg();
        let trkpos = car.trkpos().into_segment_line_from_start();
        let mut along: Length<f64> = trkpos.distance_from_segment_start().to_f::<f64>()
            + Length::new_const::<meter>(8.0f64)
            + (Velocity::<f64>::ZERO.max(car.speed().x().to_f())
                * Time::new_const::<second>(0.33f64))
            .min(length * 0.5f64);
        for _ in 0..=count {
            if segment.length() > Length::ZERO && along <= segment.length().to_f() {
                let mut tangent =
                    segment.angle(torcs_sd_bindings::c_api::track::SegmentAngle::ZStart);
                if let TrackSegType::Corner(corner) = segment.seg_type() {
                    tangent += Angle::<f64>::from(
                        (corner.seg_type_discriminant().sign_f32() * corner.arc()
                            / corner.length())
                        .to_f(),
                    );
                    Some(Self::centerline_point(segment, along))
                        + LengthVector2::from_length(Length::ZERO, offset)
                            .with_rotation_angle(tangent)
                }
            }
            along -= segment.length().to_f().max(Length::ZERO);
            segment = segment.next_trackseg()?;
        }
        /*const tTrackSeg* segment = car->_trkPos.seg;
        for (int visited = 0; visited <= count && segment; ++visited) {
        if (segment->length > 0.0 && along <= segment->length) {
        double tangent = segment->angle[TR_ZS];
        if (segment->type != TR_STR && segment->radius > 0.0) {
        tangent += (segment->type == TR_LFT ? 1.0 : -1.0) * along / segment->radius;
        }
        target = centerlinePoint(segment, along) + Vector2{-std::sin(tangent), std::cos(tangent)} * offset;
        return true;
        }
        along -= std::max(0.0, double(segment->length));
        segment = segment->next;
        }
        return false;*/
        None
    }
}
