use std::sync::LazyLock;

use torcs_sd_bindings::algtools::{AngleExt as _, RatioExt as _};
use torcs_sd_bindings::c_api::car::{Car as _, CarControl, CarInit, CarPrivate, CarWithPrivate};
use torcs_sd_bindings::c_api::raceman::TrackSituation as _;
use torcs_sd_bindings::c_api::track::Track;
use torcs_sd_bindings::c_api::track::TrackSeg as _;
use torcs_sd_bindings::c_api::track::TrackSegCorner as _;
use torcs_sd_bindings::c_api::track::TrackSegType;
use torcs_sd_bindings::c_api::track::{Surface as _, TrkLocPos as _};
use torcs_sd_bindings::prelude::*;
use torcs_sd_bindings::robot::RobotTypesTrack;
use torcs_sd_bindings::robottools::{SegmentLineFromStart, TrkLocPosExt as _};
use tutorial3::Speed as Speed3;

use tutorial3::braking::{Braking, BrakingModel};
use tutorial3::speed::AERO_CORNERS;
use tutorial3::speed::BRAKE_MARGIN;
use tutorial3::speed::BRAKE_USAGE;
use tutorial3::speed::BRAKING_MODEL;
use tutorial3::speed::CORNER_MARGIN;
pub use tutorial3::speed::FUEL_DENSITY;
pub use tutorial3::speed::GRIP_RESERVE;
use tutorial3::speed::RESPONSE_TIME;
use uom::ConstZero as _;

use crate::steering::Steering;
use crate::Tutorial4Module;

#[derive(Debug, Default)]
pub struct Speed {
    parent: Speed3,
}

const USE_SHORT_TURN_HEURISTIC: bool = false;

pub struct Consts {
    speed_threshold: Velocity<f64>,
    default_brake_limit: Ratio<f64>,
}

impl Default for Consts {
    fn default() -> Self {
        Consts {
            speed_threshold: Velocity::new::<meter_per_second>(0.3f64),
            default_brake_limit: Ratio::new::<ratio>(1.0f64),
        }
    }
}

impl Speed {
    pub(crate) fn configure<'track>(
        &mut self,
        track: &impl Track<'track>,
        car: &impl CarWithPrivate<'track>,
    ) {
        self.parent.configure(track, car);
    }
    pub fn drive<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track>>(
        &mut self,
        car: &RT::PrivateCar,
        track: &RT::Track,
        situation: &RT::TrackSituation,
        module_data: &Tutorial4Module,
    ) -> CarControl {
        let mut car_control = CarControl::default();
        if car.speed().x().to_f() < -module_data.speed_consts.speed_threshold {
            car_control.gear = car.private().gear() as i8;
            car_control.brake_cmd = 0.8f32;
            self.parent.set_target_speed(Velocity::ZERO);
            return car_control;
        }
        car_control.steer = Steering::choose_steering(
            car,
            track.nseg() as usize,
            track.length().to_f(),
            &module_data.steering_consts,
        )
        .clamp_m1_1()
        .to_f()
        .value;

        self.parent.apply_speed_target(
            car,
            Steering::edge_speed_limit(
                car,
                self.choose_target_speed(car),
                &module_data.steering_consts,
            ),
            module_data.speed_consts.default_brake_limit,
            &mut car_control,
        );
        car_control.gear = self.parent.choose_gear(car, situation.current_time()) as i8;
        car_control
    }
    fn speed_for_segment<'track, Car: CarWithPrivate<'track>>(
        &self,
        car: &Car,
        segment: &<Car::Track as Track<'track>>::SegmentUnknown,
    ) -> Velocity<f64> {
        let mass: Mass<f64> = (self.parent.dry_mass()
            + car.private().fuel().to_f::<f64>() * *FUEL_DENSITY)
            .max(Mass::new::<kilogram>(1.0f64));
        let grip = 0.0f64
            .max(segment.surface().friction() as f64 * self.parent.tyre_grip() * GRIP_RESERVE);
        let lift = if AERO_CORNERS {
            self.parent.downforce()
        } else {
            0.0f64
        };
        let mut cap = self.parent.speed_bound().max(car.speed().x().to_f::<f64>());
        if lift < f64::ZERO {
            cap = cap.min(Velocity::new::<meter_per_second>(
                0.9f64 * (mass.get::<kilogram>() * 9.81 / -lift).sqrt(),
            ));
        }

        /*
                 * +	const double progress = segment == car->_trkPos.seg ? segmentProgress(car->_trkPos) : 0.0;
        +	const double radius = USE_SHORT_TURN_HEURISTIC ? experimentalRadius(segment, progress, segmentCount) : segment->radius;
        +	return std::min(cap, CORNER_MARGIN * cornerSpeed(radius, grip, mass, lift, cap / CORNER_MARGIN));

                 */

        match segment.seg_type() {
            TrackSegType::Corner(corner) => {
                let progress: Length<f64> = if segment.id() == car.trkpos().seg().id() {
                    car.trkpos()
                        .into_segment_line_from_start()
                        .distance_from_segment_start()
                } else {
                    Length::ZERO
                }
                .to_f::<f64>();
                let radius: Length<f64> = if USE_SHORT_TURN_HEURISTIC {
                    crate::steering::Steering::experimental_radius(
                        &corner,
                        progress,
                        self.parent.segment_count(),
                    )
                } else {
                    corner.radius().to_f::<f64>()
                };
                cap.min(
                    CORNER_MARGIN
                        * Braking::corner_speed(radius, grip, mass, lift, cap / CORNER_MARGIN),
                )
            }
            TrackSegType::Straight(_) => cap,
        }
    }

    fn choose_target_speed<'track, Car: CarWithPrivate<'track>>(&self, car: &Car) -> Velocity<f64> {
        let segment = car.trkpos().seg();
        let grip = self.parent.minimum_surface_grip() * self.parent.tyre_grip() * GRIP_RESERVE;
        let mass = Mass::new::<kilogram>(1.0f64)
            .max(self.parent.dry_mass() + car.private().fuel().to_f::<f64>() * *FUEL_DENSITY);
        let a0 = BRAKE_USAGE * grip * 9.81;
        let b = if BRAKING_MODEL == BrakingModel::Basic {
            0.064
        } else {
            BRAKE_USAGE * (grip + self.parent.downforce() + self.parent.drag())
                / mass.get::<kilogram>()
        };
        let speed = Velocity::ZERO.max(car.speed().x().to_f::<f64>());
        let margin = *BRAKE_MARGIN + (*RESPONSE_TIME * speed);
        let fastest = speed.max(self.parent.speed_bound());
        let weakest =
            a0.min(a0 + b * fastest.get::<meter_per_second>() * fastest.get::<meter_per_second>());
        let horizon = if weakest > f64::ZERO {
            self.parent.track_length().min(
                Length::new::<meter>(
                    fastest.get::<meter_per_second>() * fastest.get::<meter_per_second>()
                        / (2.0f64 * weakest),
                ) + margin,
            )
        } else {
            self.parent.track_length()
        };
        let mut target = self.speed_for_segment(car, &segment);
        let mut distance: Length<f64> = segment.length().to_f::<f64>()
            - car
                .trkpos()
                .into_segment_line_from_start()
                .distance_from_segment_start()
                .to_f::<f64>();
        let start_segid = segment.id();
        let mut next_segment = segment.next_trackseg();
        for _ in 1..self.parent.segment_count() {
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
            distance += Length::ZERO.max(segment.length().to_f::<f64>());
            next_segment = segment.next_trackseg();
        }
        target
    }

    pub(crate) fn resume_after_recovery(&mut self, time: Time<f64>) {
        self.parent.resume_after_recovery(time);
    }
}
