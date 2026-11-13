use torcs_sd_bindings::prelude::*;
use uom::ConstZero;

pub struct Braking;
#[derive(Copy, Clone, PartialEq)]
pub enum BrakingModel {
    Basic,
    AeroBound,
    AeroNumerical,
}

const NUMERICAL_INTERVALS: usize = 8;

impl Braking {
    fn braking_distance(
        initial_speed: Velocity64,
        final_speed: Velocity64,
        a0: f64,
        b: f64,
        model: BrakingModel,
        intervals: usize,
    ) -> Length64 {
        todo!()
    }

    fn allowed_approach_speed(
        final_speed: Velocity64,
        distance: Length64,
        a0: f64,
        b: f64,
        model: BrakingModel,
        speed_cap: Velocity64,
    ) -> Velocity64 {
        let target = final_speed.min(speed_cap).max(Velocity64::ZERO);
        if distance <= Length64::ZERO || target >= speed_cap {
            return target;
        }
        if model == BrakingModel::Basic {
            return Velocity64::new::<meter_per_second>(
                (target.get::<meter_per_second>() * target.get::<meter_per_second>()
                    + 2.0f64 * a0.max(0.0f64) * distance.get::<meter>())
                .sqrt(),
            )
            .min(speed_cap);
        }
        // The same bounded search works for all three aerodynamic distance models.
        let mut low = target;
        let mut high = speed_cap;
        for i in 0..24 {
            let candidate = (low + high) * 0.5;
            if Self::braking_distance(candidate, target, a0, b, model, NUMERICAL_INTERVALS)
                <= distance
            {
                low = candidate;
            } else {
                high = candidate;
            }
        }
        return low;
    }

    pub fn corner_speed(
        radius: Length64,
        grip: f64,
        mass: Mass64,
        downforce: f64,
        speed_cap: Velocity64,
    ) -> Velocity64 {
        if radius <= Length64::ZERO || grip <= 0.0 || mass <= Mass64::ZERO {
            return Velocity64::ZERO;
        }
        let denominator = 1.0 - grip * downforce * radius.get::<meter>() / mass.get::<kilogram>();
        if denominator <= 0.0f64 {
            // This model supplies no finite cornering bound; the driving cap still applies.
            return speed_cap;
        }
        Velocity64::new::<meter_per_second>(
            (grip * 9.81f64 * radius.get::<meter>() / denominator).sqrt(),
        )
        .min(speed_cap)
    }
}
