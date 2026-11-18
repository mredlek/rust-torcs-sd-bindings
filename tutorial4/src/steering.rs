use std::sync::LazyLock;

use torcs_sd_bindings::{
    c_api::track::{SegmentCorner, TrackSeg, TrackSegCorner, TrackSegType},
    prelude::*,
};
use uom::ConstZero as _;

const USE_LOOKAHEAD: bool = true;
static LOOKAHEAD_BASE: LazyLock<Length64> = LazyLock::new(|| Length64::new::<meter>(8.0)); // metres
static LOOKAHEAD_TIME: LazyLock<Time64> = LazyLock::new(|| Time64::new::<second>(0.33)); // seconds
const ENABLE_EDGE_FEEDBACK: bool = true;
static EDGE_MARGIN: LazyLock<Length64> = LazyLock::new(|| Length64::new::<meter>(1.0)); // metres from the car's corners
static REJOIN_SPEED: LazyLock<Velocity64> =
    LazyLock::new(|| Velocity64::new::<meter_per_second>(5.0)); // m/s at or beyond a road edge

pub struct Steering {}

impl Steering {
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
    /*
     9     const double fraction = std::max(0.05, std::min(1.0, arc / (PI / 2.0)));
    10     const double estimate = (segment->radius + segment->width / 2.0) / std::sqrt(fraction);
    11     // An experiment, not a measured path radius. Limit its optimistic speed boost.
    12     return std::min(1.5 * segment->radius, estimate);

      */
}
