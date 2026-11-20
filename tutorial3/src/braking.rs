use torcs_sd_bindings::prelude::*;
use uom::ConstZero;

pub struct Braking;
#[derive(Copy, Clone, PartialEq)]
pub enum BrakingModel {
    Basic,
    AeroBound,
    AeroAnalytical,
    AeroNumerical,
}

const NUMERICAL_INTERVALS: usize = 8;

impl Braking {
    fn braking_distance(
        initial_speed: Velocity<f64>,
        final_speed: Velocity<f64>,
        a0: f64,
        mut b: f64,
        model: BrakingModel,
        intervals: usize,
    ) -> Length<f64> {
        if !initial_speed.is_finite()
            || !final_speed.is_finite()
            || initial_speed < Velocity::ZERO
            || final_speed < Velocity::ZERO
        {
            return Length::new::<meter>(f64::INFINITY);
        }
        if initial_speed <= final_speed {
            return Length::ZERO;
        }
        let initial_squared =
            initial_speed.get::<meter_per_second>() * initial_speed.get::<meter_per_second>();
        let final_squared =
            final_speed.get::<meter_per_second>() * final_speed.get::<meter_per_second>();
        let difference = (initial_speed - final_speed).get::<meter_per_second>()
            * (initial_speed - final_speed).get::<meter_per_second>();
        if model == BrakingModel::Basic {
            b = 0.0;
        }
        if a0 <= 0.0
            || !initial_squared.is_finite()
            || !a0.is_finite()
            || !b.is_finite()
            || (a0 + b * initial_squared).min(a0 + b * final_squared) <= 0.0f64
        {
            return Length::new::<meter>(f64::INFINITY);
        }
        if b == 0.0f64 {
            return Length::new::<meter>(difference / (2.0 * a0));
        }
        if model == BrakingModel::AeroBound {
            let weakest = (a0 + b * initial_squared).min(a0 + b * final_squared);
            return Length::new::<meter>(difference / (2.0 * weakest));
        }
        if model == BrakingModel::AeroNumerical {
            // Rectangle sums in u = v^2. Use the weaker endpoint in each interval.
            let count = intervals.max(1);
            let step = difference / count as f64;
            let mut distance = Length::ZERO;
            for i in 0..count {
                let low = initial_squared.min(final_squared + i as f64 * step);
                let high = initial_squared.min(final_squared + (i + 1) as f64 * step);
                let weakest = (a0 + b * low).min(a0 + b * high);
                distance += Length::new::<meter>(step / (2.0 * weakest));
            }
            return distance;
        }

        // log1p avoids loss of precision when the speed change or aero term is small.
        let z = b * difference / (a0 + b * final_squared);
        if z <= -1.0 {
            return Length::new::<meter>(f64::INFINITY);
        }
        if z.abs() < 1e-8f64 {
            // log(1+z)/z = 1-z/2+z^2/3...; also covers underflow to zero.
            return Length::new::<meter>(
                difference / (2.0 * (a0 + b * final_squared)) * (1.0 - z / 2.0),
            );
        }
        return Length::new::<meter>(z.ln_1p() / (2.0 * b));
    }

    pub fn allowed_approach_speed(
        final_speed: Velocity<f64>,
        distance: Length<f64>,
        a0: f64,
        b: f64,
        model: BrakingModel,
        speed_cap: Velocity<f64>,
    ) -> Velocity<f64> {
        let target = final_speed.min(speed_cap).max(Velocity::ZERO);
        if distance <= Length::ZERO || target >= speed_cap {
            return target;
        }
        if model == BrakingModel::Basic {
            return Velocity::new::<meter_per_second>(
                (target.get::<meter_per_second>() * target.get::<meter_per_second>()
                    + 2.0f64 * a0.max(0.0f64) * distance.get::<meter>())
                .sqrt(),
            )
            .min(speed_cap);
        }
        // The same bounded search works for all three aerodynamic distance models.
        let mut low = target;
        let mut high = speed_cap;
        for _i in 0..24 {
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
        radius: Length<f64>,
        grip: f64,
        mass: Mass<f64>,
        downforce: f64,
        speed_cap: Velocity<f64>,
    ) -> Velocity<f64> {
        if radius <= Length::ZERO || grip <= 0.0 || mass <= Mass::ZERO {
            return Velocity::ZERO;
        }
        let denominator = 1.0 - grip * downforce * radius.get::<meter>() / mass.get::<kilogram>();
        if denominator <= 0.0f64 {
            // This model supplies no finite cornering bound; the driving cap still applies.
            return speed_cap;
        }
        Velocity::new::<meter_per_second>(
            (grip * 9.81f64 * radius.get::<meter>() / denominator).sqrt(),
        )
        .min(speed_cap)
    }
}
