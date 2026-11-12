use std::{borrow::Borrow as _, marker::PhantomData, ops::Deref as _, sync::LazyLock};
use strum::IntoEnumIterator;
use torcs_sd_bindings::algtools::AngleExt;

use torcs_sd_bindings::c_api::car::CarInit;
use torcs_sd_bindings::c_api::tgf::PosLocalGlobal;
use torcs_sd_bindings::{
    c_api::{
        car::{Car, CarControl, CarCorner, CarPrivate, CarWithPrivate as _},
        raceman::TrackSituation,
        tgf::Posd,
        track::{HasTrackTypes, LocPosType, TrkLocPos as _},
    },
    prelude::*,
    robot::{RobotTypesRace, RobotTypesTrack},
    robottools::{self, get_robottools, RobotTools, SegmentLineFromStart},
};
use uom::si::angle::degree;
use uom::si::f32::Ratio;
use uom::si::ratio;
use uom::ConstZero;

static STUCK_DELAY: LazyLock<Time64> = LazyLock::new(|| Time64::new::<second>(2f64));
static SLOW_SPEED: LazyLock<Velocity> = LazyLock::new(|| Velocity::new::<meter_per_second>(2f32));
static ENTRY_ANGLE: LazyLock<Angle> = LazyLock::new(|| Angle::new::<uom::si::angle::degree>(2f32));
static EXIT_ANGLE: LazyLock<Angle> = LazyLock::new(|| Angle::new::<uom::si::angle::degree>(2f32));
static NEAR_BARRIER: LazyLock<Length> = LazyLock::new(|| Length::new::<meter>(2f32));
static TURNING_SPACE: LazyLock<Length> = LazyLock::new(|| Length::new::<meter>(2f32));

#[derive(getset::CopyGetters)]
pub(crate) struct BarrierClearance {
    #[getset(get_copy = "pub")]
    left: Length,
    #[getset(get_copy = "pub")]
    right: Length,
    #[getset(get_copy = "pub")]
    front: Length,
    #[getset(get_copy = "pub")]
    rear: Length,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum RecoveryMode {
    Driving,
    Backing,
    Forward,
}
pub(crate) struct Recovery {
    mode: RecoveryMode,
    stuckTime: Time64,
    previousTime: Time64,
}

impl BarrierClearance {
    pub(crate) fn new() -> Self {
        BarrierClearance {
            left: Length::new::<meter>(f32::MAX),
            right: Length::new::<meter>(f32::MAX),
            front: Length::new::<meter>(f32::MAX),
            rear: Length::new::<meter>(f32::MAX),
        }
    }

    fn minimum(&self) -> Length {
        Length::min(self.left, self.right)
    }
    pub(crate) fn measure_clearance<
        'module: 'track,
        'track: 'race,
        'race: 'this,
        'this,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        _types: &'this RT,
        car: &'this RT::PrivateCar,
    ) -> BarrierClearance {
        let mut res = Self::new();
        println!("Carcorner");
        for corner_item in CarCorner::iter() {
            let corner_point = car.corner(corner_item).global_pos().xy();
            if let Some(local) = get_robottools(_types).track_global_to_local(
                corner_point,
                car.trkpos().seg(),
                LocPosType::Track,
            ) {
                println!("local point {:?}", local);
                res.left = res.left.min(local.to_left());
                res.right = res.left.min(local.to_right());
                let space = local.to_left().min(local.to_right());
                match corner_item {
                    CarCorner::FrontRight | CarCorner::FrontLeft => {
                        res.front = res.front.min(space);
                    }
                    CarCorner::RearRight | CarCorner::RearLeft => {
                        res.rear = res.rear.min(space);
                    }
                }
            }
        }
        res
    }
}

impl Recovery {
    pub(crate) fn new() -> Self {
        Self {
            mode: RecoveryMode::Driving,
            stuckTime: Time64::ZERO,
            previousTime: Time64::ZERO,
        }
    }
    pub(crate) fn reset(&mut self, time: Time64) {
        self.mode = RecoveryMode::Driving;
        self.stuckTime = Time64::ZERO;
        self.previousTime = time;
    }
    pub(crate) fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'this,
        'this,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        &mut self,
        types: &'this RT,
        car: &RT::PrivateCar,
        situation: &RT::RaceSituation,
    ) -> CarControl {
        let elapsed = (situation.current_time() - self.previousTime).max(Time64::ZERO);
        self.previousTime = situation.current_time();
        let local_pos = SegmentLineFromStart::<
            '_,
            <<RT as RobotTypesTrack<'module, 'track>>::Track as HasTrackTypes<'track>>::TrackTypes,
        >::from_loc_pos(car.trkpos());
        let track_angle = local_pos.angle();
        println!("track_angle {}", track_angle.get::<degree>());
        let angle = (track_angle - car.yaw()).norm_pi_pi();
        let clearance = BarrierClearance::measure_clearance(types, car);
        let speed = car.speed().xy().speed();

        if self.mode == RecoveryMode::Driving {
            let misplaced = angle.abs() > *ENTRY_ANGLE || clearance.minimum() < *NEAR_BARRIER;
            println!(
                "misplaced: {}, stuckTime: {}",
                misplaced,
                self.stuckTime.get::<second>()
            );
            if situation.current_time() >= Time64::ZERO && speed < *SLOW_SPEED && misplaced {
                self.stuckTime += elapsed;
            } else {
                self.stuckTime = Time64::ZERO;
            }
            if self.stuckTime >= *STUCK_DELAY {
                let leftBarrier = clearance.left < clearance.right;
                let pointsOut = if leftBarrier {
                    angle < Angle::ZERO
                } else {
                    angle > Angle::ZERO
                };
                println!(
                    "Clearance: {} {}, angle: {}",
                    clearance.left.get::<meter>(),
                    clearance.right.get::<meter>(),
                    angle.get::<degree>()
                );
                self.mode = if pointsOut {
                    RecoveryMode::Backing
                } else {
                    RecoveryMode::Forward
                };
            }
        }
        if self.mode != RecoveryMode::Driving {
            // Do not keep pushing a blocked end when the other end has space.
            if self.mode == RecoveryMode::Backing
                && clearance.rear < Length::new::<meter>(0.1)
                && clearance.front > clearance.rear + Length::new::<meter>(0.2)
            {
                self.mode = RecoveryMode::Forward;
            } else if self.mode == RecoveryMode::Forward
                && clearance.front < Length::new::<meter>(0.1)
                && clearance.rear > clearance.front + Length::new::<meter>(0.2)
            {
                self.mode = RecoveryMode::Backing;
            }

            let roomToTurn = clearance.minimum() >= *TURNING_SPACE;
            let aligned = angle.abs() < *EXIT_ANGLE;
            if roomToTurn && aligned {
                self.mode = RecoveryMode::Forward;
                if car.speed().x() >= Velocity::new::<meter_per_second>(-0.3f32) {
                    self.mode = RecoveryMode::Driving;
                    self.stuckTime = Time64::ZERO;
                }
            }

            if self.mode != RecoveryMode::Driving {
                let mut direction = if self.mode == RecoveryMode::Backing {
                    -1
                } else {
                    1
                };
                let mut steer = (direction as f32) * (angle / car.init().steer_lock()).value;
                let sin_angle = angle.get::<radian>().sin();
                if !roomToTurn {
                    steer = 0.0f32;
                    if sin_angle.abs() < 0.15 {
                        let leftBarrier = clearance.left < clearance.right;
                        let reverseSeparates = if leftBarrier {
                            sin_angle < -0.01
                        } else {
                            sin_angle > 0.01
                        };
                        if self.mode == RecoveryMode::Backing && !reverseSeparates {
                            self.mode = RecoveryMode::Forward;
                        }
                        if self.mode == RecoveryMode::Forward {
                            // A gentle forward turn; never reverse this sign blindly.
                            // A car facing against the road needs the opposite wheel angle.
                            let away = if leftBarrier { -0.1 } else { 0.1 };
                            steer = if angle.get::<radian>().cos() >= 0.0 {
                                away
                            } else {
                                -away
                            };
                        }
                        // When backing already separates the car, keep the wheels straight.
                    }
                    direction = if self.mode == RecoveryMode::Backing {
                        -1
                    } else {
                        1
                    };
                }
                println!("Move slowly {}, {}", direction, steer);
                return Self::move_slowly::<'module, 'track, 'race, '_, RT>(
                    car,
                    direction,
                    steer as f64,
                );
            }
        }
        println!("drive normally angle {}", angle.get::<degree>());
        return drive_normally(types, car, situation, angle, local_pos);
    }
    pub(crate) fn move_slowly<
        'module: 'track,
        'track: 'race,
        'race: 'this,
        'this,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        car: &'this RT::PrivateCar,
        direction: i32,
        steer: f64,
    ) -> CarControl {
        let mut control = CarControl::default();
        if (direction as f32 * car.speed().x()) < Velocity::new::<meter_per_second>(-0.3) {
            control.brake_cmd = 0.8f32;
            control.gear = car.private().deref().gear() as i8;
            return control;
        }
        control.steer = steer.clamp(-1f64, 1f64) as f32;
        control.gear = direction as i8;
        if car.speed().xy().speed() > Velocity::new::<meter_per_second>(3.0f32) {
            control.brake_cmd = 0.3f32;
        } else {
            control.accel_cmd = 0.3f32;
        }
        control
    }
}

pub(crate) fn drive_normally<
    'module: 'track,
    'track: 'race,
    'race: 'this,
    'this,
    RT: RobotTypesRace<'module, 'track, 'race>,
>(
    _types: &RT,
    car: &'this RT::PrivateCar,
    _situation: &'this RT::RaceSituation,
    mut angle: Angle,
    pos: SegmentLineFromStart<'track, <RT::Track as HasTrackTypes<'track>>::TrackTypes>,
) -> CarControl {
    let mut control = CarControl::default();
    angle -= Angle::new::<radian>((pos.to_middle() / pos.width()).get::<uom::si::ratio::ratio>());
    control.steer = (angle / car.init().steer_lock())
        .value
        .clamp(-1.0f32, 1.0f32);
    control.gear = 1;
    control.accel_cmd = 0.3f32;
    control
}
