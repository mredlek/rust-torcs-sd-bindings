use std::{borrow::Borrow as _, marker::PhantomData, ops::Deref as _, sync::LazyLock};
use strum::IntoEnumIterator;
use torcs_sd_bindings::algtools::AngleExt;

use torcs_sd_bindings::c_api::car::CarInit;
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
use uom::ConstZero;

static STUCK_DELAY: LazyLock<Time64> = LazyLock::new(|| Time64::new::<second>(2f64));
static SLOW_SPEED: LazyLock<Velocity> = LazyLock::new(|| Velocity::new::<meter_per_second>(2f32));
static ENTRY_ANGLE: LazyLock<Angle> = LazyLock::new(|| Angle::new::<uom::si::angle::degree>(2f32));
static EXIT_ANGLE: LazyLock<Angle> = LazyLock::new(|| Angle::new::<uom::si::angle::degree>(2f32));
static NEAR_BARRIER: LazyLock<Length> = LazyLock::new(|| Length::new::<meter>(2f32));
static TURNING_SPACE: LazyLock<Length> = LazyLock::new(|| Length::new::<meter>(2f32));

struct BarrierClearance {
    left: Length,
    right: Length,
    front: Length,
    rear: Length,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum RecoveryMode {
    Driving,
    Backing,
    Forward,
}
struct Recovery {
    mode: RecoveryMode,
    stuckTime: Time64,
    previousTime: Time64,
}

impl BarrierClearance {
    fn new() -> Self {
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
    fn measure_clearance<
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
        for corner_item in CarCorner::iter() {
            let corner = car.corner(corner_item);
            let corner_point = LengthPoint2::from_meter(corner.xyz().0, corner.xyz().1);
            if let Some(local) = get_robottools(_types).track_global_to_local(
                corner_point,
                car.trkpos().seg(),
                LocPosType::Track,
            ) {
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
    fn new() -> Self {
        Self {
            mode: RecoveryMode::Driving,
            stuckTime: Time64::new::<second>(0f64),
            previousTime: Time64::new::<second>(0f64),
        }
    }
    fn reset(&mut self, time: Time64) {
        self.mode = RecoveryMode::Driving;
        self.stuckTime = Time64::ZERO;
        self.previousTime = time;
    }
    fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'this,
        'this,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        &mut self,
        _types: &'this RT,
        car: &RT::PrivateCar,
        situation: &RT::RaceSituation,
    ) {
        let elapsed = (situation.current_time() - self.previousTime).max(Time64::ZERO);
        self.previousTime = situation.current_time();
        let track_angle = SegmentLineFromStart::<
            '_,
            <<RT as RobotTypesTrack<'module, 'track>>::Track as HasTrackTypes<'track>>::TrackTypes,
        >::from_loc_pos(car.trkpos())
        .angle();
        let angle = (track_angle - car.yaw()).norm_pi_pi();
        let clearance = BarrierClearance::measure_clearance(_types, car);
        let speed = car.speed().xy().speed();

        if self.mode == RecoveryMode::Driving {
            let misplaced = angle.abs() > *ENTRY_ANGLE || clearance.minimum() < *NEAR_BARRIER;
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
                Self::move_slowly::<'module, 'track, 'race, 'this, RT>(
                    car,
                    direction,
                    steer as f64,
                );
                return;
            }
        }
    }
    fn move_slowly<
        'module: 'track,
        'track: 'race,
        'race: 'this,
        'this,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        car: &RT::PrivateCar,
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

/*
#include <cmath>
#include <tgf.h>
#include <robottools.h>
#include "recovery.h"

// Change one setting at a time for the chapter's experiments.
static constexpr double STUCK_DELAY = 2.0;       // seconds
static constexpr double SLOW_SPEED = 1.0;        // meters per second
static constexpr double ENTRY_ANGLE = 15.0;      // degrees
static constexpr double EXIT_ANGLE = 10.0;       // degrees
static constexpr double NEAR_BARRIER = 0.25;    // meters
static constexpr double TURNING_SPACE = 0.8;    // meters, teaching margin

BarrierClearance
measureClearance(tCarElt* car)
{
    BarrierClearance clearance;
    for (int i = 0; i < 4; ++i) {
        tTrkLocPos corner{};
        RtTrackGlobal2Local(car->_trkPos.seg, car->_corner_x(i),
            car->_corner_y(i), &corner, TR_LPOS_TRACK);
        clearance.left = std::min(clearance.left, double(corner.toLeft));
        clearance.right = std::min(clearance.right, double(corner.toRight));
        const double space = std::min(corner.toLeft, corner.toRight);
        if (i == FRNT_LFT || i == FRNT_RGT) {
            clearance.front = std::min(clearance.front, space);
        } else {
            clearance.rear = std::min(clearance.rear, space);
        }
    }
    return clearance;
}

static tdble
limitedSteering(double value)
{
    return static_cast<tdble>(std::max(-1.0, std::min(1.0, value)));
}

// Brake with straight wheels before changing direction; recover at low speed.
void
moveSlowly(tCarElt* car, int direction, double steer)
{
    car->ctrl = tCarCtrl{};
    if (direction * car->_speed_x < -0.3) {
        car->ctrl.gear = car->_gear;
        car->ctrl.brakeCmd = 0.8f;
        return;
    }
    car->ctrl.steer = limitedSteering(steer);
    car->ctrl.gear = direction;
    if (std::hypot(car->_speed_x, car->_speed_y) > 3.0) {
        car->ctrl.brakeCmd = 0.3f;
    } else {
        car->ctrl.accelCmd = 0.3f;
    }
}

// The normal driving rule from Chapter 1; Chapter 3 will build on this function.
static void
driveNormally(tCarElt* car, double angle)
{
    car->ctrl = tCarCtrl{};
    angle -= car->_trkPos.toMiddle / car->_trkPos.seg->width;
    car->ctrl.steer = limitedSteering(angle / car->_steerLock);
    car->ctrl.gear = 1;
    car->ctrl.accelCmd = 0.3f;
}

void
Recovery::reset(double time)
{
    mode = Mode::Driving;
    stuckTime = 0.0;
    previousTime = time;
}

void
Recovery::drive(tCarElt* car, tSituation* situation)
{
    const double elapsed = std::max(0.0, situation->currentTime - previousTime);
    previousTime = situation->currentTime;
    double angle = RtTrackSideTgAngleL(&car->_trkPos) - car->_yaw;
    NORM_PI_PI(angle);
    const BarrierClearance clearance = measureClearance(car);
    const double speed = std::hypot(car->_speed_x, car->_speed_y);

    if (mode == Mode::Driving) {
        const bool misplaced = std::fabs(angle) > ENTRY_ANGLE * PI / 180.0 ||
            clearance.minimum() < NEAR_BARRIER;
        if (situation->currentTime >= 0.0 && speed < SLOW_SPEED && misplaced) {
            stuckTime += elapsed;
        } else {
            stuckTime = 0.0;
        }
        if (stuckTime >= STUCK_DELAY) {
            const bool leftBarrier = clearance.left < clearance.right;
            const bool pointsOut = leftBarrier ? std::sin(angle) < 0.0 : std::sin(angle) > 0.0;
            mode = pointsOut ? Mode::Backing : Mode::MovingForward;
        }
    }

    if (mode != Mode::Driving) {
        // Do not keep pushing a blocked end when the other end has space.
        if (mode == Mode::Backing && clearance.rear < 0.1 && clearance.front > clearance.rear + 0.2) {
            mode = Mode::MovingForward;
        } else if (mode == Mode::MovingForward && clearance.front < 0.1 && clearance.rear > clearance.front + 0.2) {
            mode = Mode::Backing;
        }

        const bool roomToTurn = clearance.minimum() >= TURNING_SPACE;
        const bool aligned = std::fabs(angle) < EXIT_ANGLE * PI / 180.0;
        if (roomToTurn && aligned) {
            mode = Mode::MovingForward;
            if (car->_speed_x >= -0.3) {
                mode = Mode::Driving;
                stuckTime = 0.0;
            }
        }

        if (mode != Mode::Driving) {
            int direction = mode == Mode::Backing ? -1 : 1;
            double steer = direction * angle / car->_steerLock;
            if (!roomToTurn) {
                steer = 0.0;
                if (std::fabs(std::sin(angle)) < 0.15) {
                    const bool leftBarrier = clearance.left < clearance.right;
                    const bool reverseSeparates = leftBarrier ? std::sin(angle) < -0.01 : std::sin(angle) > 0.01;
                    if (mode == Mode::Backing && !reverseSeparates) {
                        mode = Mode::MovingForward;
                    }
                    if (mode == Mode::MovingForward) {
                        // A gentle forward turn; never reverse this sign blindly.
                        // A car facing against the road needs the opposite wheel angle.
                        const double away = leftBarrier ? -0.1 : 0.1;
                        steer = std::cos(angle) >= 0.0 ? away : -away;
                    }
                    // When backing already separates the car, keep the wheels straight.
                }
                direction = mode == Mode::Backing ? -1 : 1;
            }
            moveSlowly(car, direction, steer);
            return;
        }
    }

    driveNormally(car, angle);
}
*/
