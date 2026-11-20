use std::sync::LazyLock;

use strum::IntoEnumIterator;
use torcs_sd_bindings::algtools::AngleExt as _;
use torcs_sd_bindings::c_api::car::{
    Car as _, CarControl, CarCorner, CarEnd, CarInit as _, CarPrivate, CarWheelSpec, CarWheelState,
    CarWithPrivate,
};
use torcs_sd_bindings::c_api::parm::{XmlCarModel, XmlCarModelTrans};
use torcs_sd_bindings::c_api::raceman::TrackSituation;
use torcs_sd_bindings::c_api::track::{
    Surface as _, Track, TrackSeg as _, TrackSegCorner as _, TrackSegType, TrkLocPos,
    TrkLocPosCorner as _, TrkLocPosStraight,
};
use torcs_sd_bindings::ffi::MAX_GEARS;
use torcs_sd_bindings::prelude::*;
use torcs_sd_bindings::robot::{RobotTypesRace, RobotTypesTrack};
use torcs_sd_bindings::robottools::{SegmentLineFromStart, TrkLocPosExt as _};
use uom::si::area::square_meter;
use uom::ConstZero;

use crate::braking::{Braking, BrakingModel};

// Main chapter: change one setting at a time.
pub const CORNER_MARGIN: f64 = 0.90; // allowance for path/model error
pub const GRIP_RESERVE: f64 = 0.85; // allowance for the simplified tyre model
pub const BRAKE_USAGE: f64 = 0.70; // fraction of model deceleration used for planning
pub static BRAKE_MARGIN: LazyLock<Length<f64>> = LazyLock::new(|| Length::new::<meter>(5.0)); // meters
pub static RESPONSE_TIME: LazyLock<Time<f64>> = LazyLock::new(|| Time::new::<second>(0.4)); // seconds
pub const SHIFT_UP: f64 = 0.88; // fraction of engine red line
pub const SHIFT_DOWN: f64 = 0.75; // maximum predicted fraction in the lower gear
pub static SHIFT_DELAY: LazyLock<Time<f64>> = LazyLock::new(|| Time::new::<second>(0.7)); // seconds between gear requests
pub static FUEL_DENSITY: LazyLock<uom::si::f64::MassConcentration> = LazyLock::new(|| {
    uom::si::f64::MassConcentration::new::<uom::si::mass_concentration::kilogram_per_liter>(1.0f64)
});

// Optional readings: change these to compare the supplied implementations.
pub const AERO_CORNERS: bool = true;
pub const BRAKING_MODEL: BrakingModel = BrakingModel::AeroAnalytical;
pub const ENABLE_ABS: bool = true;
pub const ENABLE_TRACTION_CONTROL: bool = true;

#[derive(Copy, Clone, Debug, PartialEq)]
enum DrivenWheels {
    Front,
    Rear,
    All,
}

impl From<XmlCarModelTrans> for DrivenWheels {
    fn from(value: XmlCarModelTrans) -> Self {
        match value {
            XmlCarModelTrans::Front => DrivenWheels::Front,
            XmlCarModelTrans::Rear => DrivenWheels::Rear,
            XmlCarModelTrans::All => DrivenWheels::All,
        }
    }
}

impl DrivenWheels {
    fn is_driven(&self, value: impl Into<CarEnd>) -> bool {
        match self {
            DrivenWheels::Front => value.into() == CarEnd::Front,
            DrivenWheels::Rear => value.into() == CarEnd::Rear,
            DrivenWheels::All => true,
        }
    }
}

#[derive(Debug, getset::CopyGetters)]
pub struct Speed {
    #[getset(get_copy = "pub")]
    driven_wheels: DrivenWheels,
    #[getset(get_copy = "pub")]
    dry_mass: Mass<f64>,
    #[getset(get_copy = "pub")]
    tyre_grip: f64,
    #[getset(get_copy = "pub")]
    minimum_surface_grip: f64,
    #[getset(get_copy = "pub")]
    downforce: f64,
    #[getset(get_copy = "pub")]
    drag: f64,
    #[getset(get_copy = "pub")]
    track_length: Length<f64>,
    #[getset(get_copy = "pub")]
    segment_count: usize,
    #[getset(get_copy = "pub")]
    last_shift_time: Time<f64>,
    #[getset(get_copy = "pub")]
    requested_gear: i32,
    #[getset(get_copy = "pub")]
    target_speed: Velocity<f64>,
    #[getset(get_copy = "pub")]
    speed_bound: Velocity<f64>, // gearing/redline bound for the finite braking search
}

impl Default for Speed {
    fn default() -> Self {
        Speed {
            driven_wheels: DrivenWheels::Rear,
            dry_mass: Mass::new::<kilogram>(1000.0f64),
            tyre_grip: 1.0f64,
            minimum_surface_grip: 1.0f64,
            downforce: 0.0f64,
            drag: 0.0f64,
            track_length: Length::ZERO,
            segment_count: 1,
            last_shift_time: Time::new::<second>(-10.0f64),
            requested_gear: 1,
            target_speed: Velocity::ZERO,
            speed_bound: Velocity::ZERO, // gearing/redline bound for the finite braking search
        }
    }
}

impl Speed {
    fn clamp_unit(value: Ratio<f64>) -> Ratio<f64> {
        Ratio::new::<ratio>(value.get::<ratio>().clamp(0.0f64, 1.0f64))
    }

    fn distance_to_segment_end<'track>(position: &impl TrkLocPos<'track>) -> Length<f64> {
        let remaining: Length<f32> = match position.seg_type() {
            TrackSegType::Straight(position) => {
                position.seg_straight().length() - position.to_start()
            }
            TrackSegType::Corner(position) => {
                (position.seg_corner().arc() - position.arc_to_start())
                    * position.seg_corner().radius()
            }
        };
        return position
            .seg()
            .length()
            .min(remaining)
            .to_f()
            .max(Length::ZERO);
    }

    pub fn configure<'track>(
        &mut self,
        track: &impl Track<'track>,
        car: &impl CarWithPrivate<'track>,
    ) {
        self.segment_count = track.nseg().max(1) as usize;
        self.track_length = track.length().to_f();
        self.last_shift_time = Time::new::<second>(-10.0f64);
        self.requested_gear = 1;
        self.target_speed = Velocity::ZERO;
        self.dry_mass = car
            .private()
            .car_handle()
            .with_path()
            .car()
            .mass()
            .get(Mass::new::<kilogram>(1000f32))
            .to_f();
        self.tyre_grip = 100f64;
        let mut height_sum: Length<f64> = Length::ZERO;
        for corner in CarCorner::iter() {
            self.tyre_grip = self.tyre_grip.min(
                car.private()
                    .car_handle()
                    .with_path()
                    .wheel(corner)
                    .mu()
                    .get(1.0f32) as f64,
            );
            height_sum += car
                .private()
                .car_handle()
                .with_path()
                .wheel(corner)
                .ride_height()
                .get(Length::new::<meter>(0.2f32))
                .to_f();
        }
        self.tyre_grip = self.tyre_grip.max(0.0f64);
        self.minimum_surface_grip = track.seg_iter().fold(
            f64::ZERO.max(track.seg().surface().friction() as f64),
            |cur, seg| cur.min(seg.surface().friction().max(f32::ZERO) as f64),
        );
        let cx = car
            .private()
            .car_handle()
            .with_path()
            .aerodynamics()
            .cx()
            .get(0.4f32) as f64;
        let area: Area<f64> = car
            .private()
            .car_handle()
            .with_path()
            .aerodynamics()
            .front_area()
            .get(Area::new::<square_meter>(2.5f32))
            .to_f();
        let lift = car
            .private()
            .car_handle()
            .with_path()
            .aerodynamics()
            .front_clift()
            .get(0.0f32) as f64
            + car
                .private()
                .car_handle()
                .with_path()
                .aerodynamics()
                .rear_clift()
                .get(f32::ZERO) as f64;
        let heightfactor = 2.0f64 * (-3.0f64 * (1.5f64 * height_sum.get::<meter>()).powi(4)).exp();
        let mut downforce = heightfactor * lift;
        let mut drag = 0.645f64 * cx * area.get::<square_meter>();

        for carend in CarEnd::iter() {
            let wing_area = car
                .private()
                .car_handle()
                .with_path()
                .wing(carend)
                .area()
                .get(Area::ZERO)
                .get::<square_meter>() as f64;
            let wing_angle = car
                .private()
                .car_handle()
                .with_path()
                .wing(carend)
                .angle()
                .get(Angle::ZERO)
                .to_f::<f64>();
            let contribution = 1.23 * wing_area * wing_angle.sin().get::<ratio>();
            downforce += 4.0 * contribution;
            drag += contribution;
        }
        drag = drag.max(0.0f64);
        self.driven_wheels = car
            .private()
            .car_handle()
            .with_path()
            .drivetrain()
            ._type()
            .get(XmlCarModelTrans::Rear)
            .into();
        self.speed_bound = Velocity::ZERO;
        let radius = car
            .private()
            .car()
            .init()
            .wheel(if self.driven_wheels == DrivenWheels::Front {
                CarCorner::FrontRight
            } else {
                CarCorner::RearRight
            })
            .wheel_radius()
            .to_f();
        self.speed_bound = car
            .private()
            .gear_ratio()
            .iter()
            .map(|rat| Ratio::new::<ratio>(*rat).to_f())
            .filter(|rat| *rat > Ratio::ZERO)
            .map(|c| {
                println!(
                    "redline: {:?}, radius: {:?}, rat: {:?}",
                    car.private().engine_rpm_redline(),
                    radius,
                    c
                );
                c
            })
            .map(|rat| Velocity::from(car.private().engine_rpm_redline().to_f() * radius) / rat)
            .fold(Velocity::ZERO, |cur, next| {
                println!("Gear max speed: {:?}", next);
                cur.max(next)
            });
    }

    fn resume_after_recovery(&mut self, time: Time<f64>) {
        self.requested_gear = 1;
        self.last_shift_time = time;
    }

    fn speed_for_segment<'track, Car: CarWithPrivate<'track>>(
        &self,
        car: &Car,
        segment: &<Car::Track as Track<'track>>::SegmentUnknown,
    ) -> Velocity<f64> {
        let mass: Mass<f64> = (self.dry_mass + car.private().fuel().to_f() * *FUEL_DENSITY)
            .max(Mass::new::<kilogram>(1.0f64));
        let grip = 0.0f64.max(segment.surface().friction() as f64 * self.tyre_grip * GRIP_RESERVE);
        let lift = if AERO_CORNERS { self.downforce } else { 0.0f64 };
        let mut cap = self.speed_bound.max(car.speed().x().to_f());
        if lift < f64::ZERO {
            cap = cap.min(Velocity::new::<meter_per_second>(
                0.9f64 * (mass.get::<kilogram>() * 9.81 / -lift).sqrt(),
            ));
        }
        match segment.seg_type() {
            TrackSegType::Corner(corner) => {
                CORNER_MARGIN
                    * Braking::corner_speed(
                        corner.radius().to_f(),
                        grip,
                        mass,
                        lift,
                        cap / CORNER_MARGIN,
                    )
            }
            TrackSegType::Straight(_) => cap,
        }
    }

    fn choose_target_speed<'track>(&self, car: &impl CarWithPrivate<'track>) -> Velocity<f64> {
        let segment = car.trkpos().seg();
        let grip = self.minimum_surface_grip * self.tyre_grip * GRIP_RESERVE;
        let mass = Mass::new::<kilogram>(1.0f64)
            .max(self.dry_mass + car.private().fuel().to_f() * *FUEL_DENSITY);
        let a0 = BRAKE_USAGE * grip * 9.81;
        let b = if BRAKING_MODEL == BrakingModel::Basic {
            0.064
        } else {
            BRAKE_USAGE * (grip + self.downforce + self.drag) / mass.get::<kilogram>()
        };
        let speed = Velocity::ZERO.max(car.speed().x().to_f());
        let margin = *BRAKE_MARGIN + (*RESPONSE_TIME * speed);
        let fastest = speed.max(self.speed_bound);
        let weakest =
            a0.min(a0 + b * fastest.get::<meter_per_second>() * fastest.get::<meter_per_second>());
        let horizon = if weakest > f64::ZERO {
            self.track_length.min(
                Length::new::<meter>(
                    fastest.get::<meter_per_second>() * fastest.get::<meter_per_second>()
                        / (2.0f64 * weakest),
                ) + margin,
            )
        } else {
            self.track_length
        };
        let mut target = self.speed_for_segment(car, &segment);
        let mut distance: Length<f64> = Self::distance_to_segment_end(&car.trkpos());
        let start_segid = segment.id();
        let mut next_segment = segment.next_trackseg();
        for _ in 1..self.segment_count {
            let Some(segment) = next_segment else {
                break;
            };
            if segment.id() == start_segid || distance > horizon {
                break;
            }
            let upcoming = self.speed_for_segment(car, &segment);
            let allowed = Braking::allowed_approach_speed(
                upcoming,
                Length::ZERO.max(distance - margin),
                a0,
                b,
                BRAKING_MODEL,
                fastest,
            );
            target = target.min(allowed);
            distance += Length::ZERO.max(segment.length().to_f());
            next_segment = segment.next_trackseg();
        }
        target
    }

    fn gear_ratio<'track>(car: &impl CarWithPrivate<'track>, gear: i32) -> Ratio<f64> {
        let index = gear as usize + car.private().gear_offset();
        if gear < 1
            || gear > car.private().gear_nb() as i32
            || index < 0
            || index >= MAX_GEARS as usize
        {
            Ratio::ZERO
        } else {
            Ratio::new::<ratio>(car.private().gear_ratio()[index] as f64)
        }
    }

    fn choose_gear<'track>(&mut self, car: &impl CarWithPrivate<'track>, time: Time<f64>) -> i32 {
        if car.private().gear() < 1 {
            self.requested_gear = 1;
            return self.requested_gear;
        }
        if car.private().gear() != self.requested_gear || time - self.last_shift_time < *SHIFT_DELAY
        {
            return self.requested_gear;
        }
        let gear = car.private().gear();
        let gratio = Self::gear_ratio(car, gear);
        let radius = car
            .init()
            .wheel(if self.driven_wheels == DrivenWheels::Front {
                CarCorner::FrontRight
            } else {
                CarCorner::RearRight
            })
            .wheel_radius()
            .to_f();
        if gratio < Ratio::ZERO
            || radius < Length::ZERO
            || car.private().engine_rpm_redline() <= AngularVelocity::ZERO
        {
            return gear;
        }
        let wheelspeed: AngularVelocity<f64> =
            AngularVelocity::ZERO.max((car.speed().x().to_f() / radius).into());
        let redline = car.private().engine_rpm_redline().to_f();
        if Self::gear_ratio(car, gear + 1) > Ratio::ZERO
            && car.private().engine_rpm().to_f() > SHIFT_UP * redline
            && wheelspeed * gratio.get::<ratio>() > 0.80f64 * redline
        {
            self.requested_gear = gear + 1;
        } else if gear > 1
            && Self::gear_ratio(car, gear - 1) > Ratio::ZERO
            && car.private().engine_rpm().to_f() < 0.55f64 * redline
            && wheelspeed * Self::gear_ratio(car, gear - 1).get::<ratio>() < SHIFT_DOWN * redline
        {
            self.requested_gear = gear - 1;
        }
        if self.requested_gear != gear {
            self.last_shift_time = time;
        }
        self.requested_gear
    }

    fn filter_abs<'track>(
        &self,
        car: &impl CarWithPrivate<'track>,
        brake: Ratio<f64>,
    ) -> Ratio<f64> {
        if !ENABLE_ABS || car.speed().x() < Velocity::new::<meter_per_second>(3.0f32) {
            return brake;
        }
        let mut rolling_ratio = Ratio::ZERO;
        for corner in CarCorner::iter() {
            let wheel_velocity: Velocity<f64> = (car.private().wheel(corner).spin_vel().to_f()
                * car.init().wheel(corner).wheel_radius().to_f())
            .into();
            rolling_ratio += wheel_velocity / car.speed().x().to_f()
        }
        rolling_ratio = rolling_ratio / 4.0f64;
        if rolling_ratio < Ratio::new::<ratio>(0.9f64) {
            Self::clamp_unit(rolling_ratio)
        } else {
            brake
        }
    }

    fn filter_traction<'track>(
        &self,
        car: &impl CarWithPrivate<'track>,
        throttle: Ratio<f64>,
    ) -> Ratio<f64> {
        static SLIP_MARGIN: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(2.0f64));
        if !ENABLE_TRACTION_CONTROL || car.speed().x() < Velocity::ZERO {
            return throttle;
        }
        let (driven_speeds, count) = CarCorner::iter()
            .filter(|corner| self.driven_wheels.is_driven(*corner))
            .map(|corner| {
                Velocity::from(
                    car.private().wheel(corner).spin_vel()
                        * car.init().wheel(corner).wheel_radius(),
                )
                .to_f()
            })
            .fold((Velocity::ZERO, 0), |(cur, count), next| {
                (cur + next, count + 1)
            });
        let driven_speed = driven_speeds / count as f64;
        let slip = driven_speed - car.speed().x().to_f();
        Ratio::ZERO.max(
            throttle
                - Ratio::new::<ratio>(
                    Velocity::ZERO
                        .max(slip - *SLIP_MARGIN)
                        .get::<meter_per_second>(),
                ) / 10.0,
        )
    }

    fn apply_speed_target<'track>(
        &self,
        car: &impl CarWithPrivate<'track>,
        target: Velocity<f64>,
        brake_limit: Ratio<f64>,
        car_control: &mut CarControl,
    ) {
        static SPEED_TO_RATIO: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(0.18f64));
        static THROTTLE_ERROR_THRESHOLD: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(0.3f64));
        static BRAKE_ERROR_TRESHOLD: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(0.35f64));
        static TARGET_SPEED_TRESHOLD: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(0.1));
        static CAR_SPEED_TRESHOLD: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(1.0));
        static THROTTLE_CONST: LazyLock<Ratio<f64>> =
            LazyLock::new(|| Ratio::new::<ratio>(0.12f64));
        static MAX_BRAKE_ON_LOW_SPEEDS: LazyLock<Ratio<f64>> =
            LazyLock::new(|| Ratio::new::<ratio>(0.4f64));
        let target_speed: Velocity<f64> = Velocity::ZERO.max(target);
        let error: Velocity<f64> = target_speed - car.speed().x().to_f();
        let throttle: Ratio<f64> = if error > *THROTTLE_ERROR_THRESHOLD {
            Self::clamp_unit(*THROTTLE_CONST + error / *SPEED_TO_RATIO)
        } else {
            Ratio::ZERO
        };
        let mut brake = if error < *BRAKE_ERROR_TRESHOLD {
            Self::clamp_unit(brake_limit).min((-error - *BRAKE_ERROR_TRESHOLD) / *SPEED_TO_RATIO)
        } else {
            Ratio::ZERO
        };
        if target_speed < *TARGET_SPEED_TRESHOLD
            && car.speed().x().abs().to_f() < *CAR_SPEED_TRESHOLD
        {
            brake = brake.max(*MAX_BRAKE_ON_LOW_SPEEDS);
        }
        car_control.accel_cmd =
            Self::clamp_unit(self.filter_traction(car, throttle)).get::<ratio>() as f32;
        car_control.brake_cmd = Self::clamp_unit(self.filter_abs(car, brake)).get::<ratio>() as f32;
    }

    pub fn drive<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track>>(
        &mut self,
        car: &RT::PrivateCar,
        situation: &RT::TrackSituation,
    ) -> CarControl {
        static SPEED_THRESHOLD: LazyLock<Velocity<f64>> =
            LazyLock::new(|| Velocity::new::<meter_per_second>(0.3f64));
        static DEFAULT_BRAKE_LIMIT: LazyLock<Ratio<f64>> =
            LazyLock::new(|| Ratio::new::<ratio>(1.0f64));
        let mut car_control = CarControl::default();
        if car.speed().x().to_f() < -*SPEED_THRESHOLD {
            car_control.gear = car.private().gear() as i8;
            car_control.brake_cmd = 0.8f32;
            self.target_speed = Velocity::ZERO;
            return car_control;
        }
        let local_pos = car.trkpos().into_segment_line_from_start();
        let track_angle = local_pos.angle();
        let mut angle = (track_angle - car.yaw()).norm_pi_pi();
        angle -= Angle::from(local_pos.to_middle() / local_pos.width());
        car_control.steer = (angle / car.init().steer_lock())
            .value
            .clamp(-1.0f32, 1.0f32);

        self.apply_speed_target(
            car,
            self.choose_target_speed(car),
            *DEFAULT_BRAKE_LIMIT,
            &mut car_control,
        );
        car_control.gear = self.choose_gear(car, situation.current_time()) as i8;
        println!("Car control: {:?}", car_control);
        car_control
    }
}
