use std::sync::LazyLock;

use strum::IntoEnumIterator;
use torcs_sd_bindings::c_api::car::{
    Car as _, CarCorner, CarEnd, CarInit as _, CarPrivate, CarWheelSpec,
};
use torcs_sd_bindings::c_api::parm::{XmlCarModel, XmlCarModelTrans};
use torcs_sd_bindings::c_api::track::{
    Surface as _, Track, TrackSeg as _, TrackSegCorner as _, TrackSegType, TrkLocPos as _,
    TrkLocPosCorner as _, TrkLocPosStraight,
};
use torcs_sd_bindings::prelude::*;
use uom::si::area::square_meter;
use uom::si::f32::Area;
use uom::ConstZero;

use crate::brake::BrakingModel;

// Main chapter: change one setting at a time.
static CORNER_MARGIN: f64 = 0.90; // allowance for path/model error
static GRIP_RESERVE: f64 = 0.85; // allowance for the simplified tyre model
static BRAKE_USAGE: f64 = 0.70; // fraction of model deceleration used for planning
static BRAKE_MARGIN: LazyLock<Length64> = LazyLock::new(|| Length64::new::<meter>(5.0)); // meters
static RESPONSE_TIME: LazyLock<Time64> = LazyLock::new(|| Time64::new::<second>(0.4)); // seconds
static SHIFT_UP: f64 = 0.88; // fraction of engine red line
static SHIFT_DOWN: f64 = 0.75; // maximum predicted fraction in the lower gear
static SHIFT_DELAY: LazyLock<Time64> = LazyLock::new(|| Time64::new::<second>(0.7)); // seconds between gear requests

// Optional readings: change these to compare the supplied implementations.
static AERO_CORNERS: bool = true;
static BRAKING_MODEL: BrakingModel = BrakingModel::AeroAnalytical;
static ENABLE_ABS: bool = true;
static ENABLE_TRACTION_CONTROL: bool = true;

#[derive(Copy, Clone, PartialEq)]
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

struct Speed {
    driven_wheels: DrivenWheels,
    dry_mass: Mass64,
    tyre_grip: f64,
    minimum_surface_grip: f64,
    downforce: f64,
    drag: f64,
    track_length: Length64,
    segment_count: usize,
    last_shift_time: Time64,
    requested_gear: i32,
    target_speed: Velocity64,
    speed_bound: Velocity64, // gearing/redline bound for the finite braking search
}

impl Default for Speed {
    fn default() -> Self {
        Speed {
            driven_wheels: DrivenWheels::Rear,
            dry_mass: Mass64::new::<kilogram>(1000.0f64),
            tyre_grip: 1.0f64,
            minimum_surface_grip: 1.0f64,
            downforce: 0.0f64,
            drag: 0.0f64,
            track_length: Length64::ZERO,
            segment_count: 1,
            last_shift_time: Time64::new::<second>(-10.0f64),
            requested_gear: 1,
            target_speed: Velocity64::ZERO,
            speed_bound: Velocity64::ZERO, // gearing/redline bound for the finite braking search
        }
    }
}

impl Speed {
    fn clampUnit(value: f64) -> f64 {
        value.clamp(0.0, 1.0)
    }

    fn distance_to_segment_end<'track, T: Track<'track> + ?Sized>(
        position: <T as Track<'track>>::TrkLocPosUnknown,
    ) -> Length {
        let remaining: Length = match position.seg_type() {
            TrackSegType::Straight(position) => {
                position.seg_straight().length() - position.to_start()
            }
            TrackSegType::Corner(position) => {
                (position.seg_corner().arc() - position.arc_to_start())
                    * position.seg_corner().radius()
            }
        };
        return position.seg().length().min(remaining).max(Length::ZERO);
    }

    fn configure<'track>(&mut self, track: &impl Track<'track>, car: impl CarPrivate<'track>) {
        self.segment_count = track.nseg().max(1) as usize;
        self.track_length = track.length().to_64();
        self.last_shift_time = Time64::new::<second>(-10.0f64);
        self.requested_gear = 1;
        self.target_speed = Velocity64::ZERO;
        self.dry_mass = car
            .car_handle()
            .with_path()
            .car()
            .mass()
            .get(Mass::new::<kilogram>(1000f32))
            .to_64();
        self.tyre_grip = 100f64;
        let mut height_sum = Length64::ZERO;
        for corner in CarCorner::iter() {
            self.tyre_grip = self
                .tyre_grip
                .min(car.car_handle().with_path().wheel(corner).mu().get(1.0f32) as f64);
            height_sum += car
                .car_handle()
                .with_path()
                .wheel(corner)
                .ride_height()
                .get(Length::new::<meter>(0.2f32))
                .to_64();
        }
        self.tyre_grip = self.tyre_grip.max(0.0f64);
        self.minimum_surface_grip = track.seg_iter().fold(
            f64::ZERO.max(track.seg().surface().friction() as f64),
            |cur, seg| cur.min(seg.surface().friction().max(f32::ZERO) as f64),
        );
        let cx = car.car_handle().with_path().aerodynamics().cx().get(0.4f32) as f64;
        let area = car
            .car_handle()
            .with_path()
            .aerodynamics()
            .front_area()
            .get(Area::new::<square_meter>(2.5f32))
            .to_64();
        let lift = car
            .car_handle()
            .with_path()
            .aerodynamics()
            .front_clift()
            .get(0.0f32) as f64
            + car
                .car_handle()
                .with_path()
                .aerodynamics()
                .rear_clift()
                .get(f32::ZERO) as f64;
        let heightfactor = 2.0f64 * (-3.0f64 * (1.5f64 * height_sum.get::<meter>()).powi(4)).exp();
        let mut downforce = heightfactor * lift;
        let mut drag = 0.645 * cx * area.get::<square_meter>();

        for carend in CarEnd::iter() {
            let wing_area = car
                .car_handle()
                .with_path()
                .wing(carend)
                .area()
                .get(Area::ZERO)
                .get::<square_meter>() as f64;
            let wing_angle = car
                .car_handle()
                .with_path()
                .wing(carend)
                .angle()
                .get(Angle::ZERO)
                .to_64();
            let contribution = 1.23 * wing_area * wing_angle.sin().get::<ratio>();
            downforce += 4.0 * contribution;
            drag += contribution;
        }
        drag = drag.max(0.0f64);
        self.driven_wheels = car
            .car_handle()
            .with_path()
            .drivetrain()
            ._type()
            .get(XmlCarModelTrans::Rear)
            .into();
        self.speed_bound = Velocity64::ZERO;
        let radius = car
            .car()
            .init()
            .wheel(if self.driven_wheels == DrivenWheels::Front {
                CarCorner::FrontRight
            } else {
                CarCorner::RearRight
            })
            .wheel_radius();
        self.speed_bound = car
            .gear_ratio()
            .iter()
            .filter(|rat| *rat > &f32::ZERO)
            .map(|rat| car.engine_rpm_redline() * radius / *rat)
            .fold(Velocity64::ZERO, |cur, next| cur.max(next.to_64()));
    }
}

/*
void
SpeedDriver::configure(tTrack* track, tCarElt* car)
{
    segmentCount = std::max(1, track->nseg);
    trackLength = track->length;
    lastShiftTime = -10.0;
    requestedGear = 1;
    targetSpeed = 0.0;
    dryMass = GfParmGetNum(car->_carHandle, SECT_CAR, PRM_MASS, nullptr, 1000.0f);

    const char* wheels[] = {SECT_FRNTRGTWHEEL, SECT_FRNTLFTWHEEL,
        SECT_REARRGTWHEEL, SECT_REARLFTWHEEL};
    tyreGrip = 100.0;
    double heightSum = 0.0;
    for (const char* wheel : wheels) {
        tyreGrip = std::min(tyreGrip, double(GfParmGetNum(car->_carHandle, wheel, PRM_MU, nullptr, 1.0f)));
        heightSum += GfParmGetNum(car->_carHandle, wheel, PRM_RIDEHEIGHT, nullptr, 0.2f);
    }
    tyreGrip = std::max(0.0, tyreGrip);
    minimumSurfaceGrip = std::max(0.0, double(track->seg->surface->kFriction));
    tTrackSeg* segment = track->seg;
    for (int i = 0; i < segmentCount && segment; ++i, segment = segment->next) {
        minimumSurfaceGrip = std::min(minimumSurfaceGrip, std::max(0.0, double(segment->surface->kFriction)));
    }

    const double cx = GfParmGetNum(car->_carHandle, SECT_AERODYNAMICS, PRM_CX, nullptr, 0.4f);
    const double area = GfParmGetNum(car->_carHandle, SECT_AERODYNAMICS, PRM_FRNTAREA, nullptr, 2.5f);
    const double lift = GfParmGetNum(car->_carHandle, SECT_AERODYNAMICS, PRM_FCL, nullptr, 0.0f) +
        GfParmGetNum(car->_carHandle, SECT_AERODYNAMICS, PRM_RCL, nullptr, 0.0f);
    const double heightFactor = 2.0 * std::exp(-3.0 * std::pow(1.5 * heightSum, 4));
    downforce = heightFactor * lift;
    drag = 0.645 * cx * area;
    for (const char* wing : {SECT_FRNTWING, SECT_REARWING}) {
        const double wingArea = GfParmGetNum(car->_carHandle, wing, PRM_WINGAREA, nullptr, 0.0f);
        const double wingAngle = GfParmGetNum(car->_carHandle, wing, PRM_WINGANGLE, nullptr, 0.0f);
        const double contribution = 1.23 * wingArea * std::sin(wingAngle);
        downforce += 4.0 * contribution;
        drag += contribution;
    }
    drag = std::max(0.0, drag);
    const char* layout = GfParmGetStr(car->_carHandle, SECT_DRIVETRAIN, PRM_TYPE, VAL_TRANS_RWD);
    drivenWheels = std::strcmp(layout, VAL_TRANS_FWD) == 0 ? DrivenWheels::Front :
        (std::strcmp(layout, VAL_TRANS_4WD) == 0 ? DrivenWheels::All : DrivenWheels::Rear);
    // Bound the search by the car's gearing, not a teaching speed limit.
    speedBound = 0.0;
    const double radius = car->_wheelRadius(drivenWheels == DrivenWheels::Front ? FRNT_RGT : REAR_RGT);
    for (int gear = 1; gear < car->_gearNb; ++gear) {
        const int index = gear + car->_gearOffset;
        if (index >= 0 && index < MAX_GEARS && car->_gearRatio[index] > 0.0) {
            speedBound = std::max(speedBound, double(car->_enginerpmRedLine) * radius / car->_gearRatio[index]);
        }
    }
}

void
SpeedDriver::resumeAfterRecovery(double time)
{
    requestedGear = 1;
    lastShiftTime = time;
}

double
SpeedDriver::speedForSegment(tCarElt* car, tTrackSeg* segment) const
{
    const double mass = std::max(1.0, dryMass + car->_fuel);
    const double grip = std::max(0.0, double(segment->surface->kFriction)) * tyreGrip * GRIP_RESERVE;
    const double lift = AERO_CORNERS ? downforce : 0.0;
    double cap = std::max(speedBound, double(car->_speed_x));
    if (lift < 0.0) {
        cap = std::min(cap, 0.9 * std::sqrt(mass * 9.81 / -lift));
    }
    if (segment->type == TR_STR) {
        return cap;
    }
    // Apply the margin to the uncapped model speed, then the driving cap.
    return std::min(cap, CORNER_MARGIN * cornerSpeed(segment->radius, grip, mass, lift, cap / CORNER_MARGIN));
}

double
SpeedDriver::chooseTargetSpeed(tCarElt* car) const
{
    tTrackSeg* segment = car->_trkPos.seg;
    const double grip = minimumSurfaceGrip * tyreGrip * GRIP_RESERVE;
    const double mass = std::max(1.0, dryMass + car->_fuel);
    const double a0 = BRAKE_USAGE * grip * 9.81;
    const double b = BRAKING_MODEL == BrakingModel::Basic ? 0.0 :
        BRAKE_USAGE * (grip * downforce + drag) / mass;
    const double speed = std::max(0.0, double(car->_speed_x));
    const double margin = BRAKE_MARGIN + RESPONSE_TIME * speed;
    const double fastest = std::max(speed, speedBound);
    const double weakest = std::min(a0, a0 + b * fastest * fastest);
    const double horizon = weakest > 0.0 ?
        std::min(trackLength, fastest * fastest / (2.0 * weakest) + margin) : trackLength;
    double target = speedForSegment(car, segment);
    double distance = distanceToSegmentEnd(car->_trkPos);
    tTrackSeg* start = segment;
    segment = segment->next;
    for (int i = 1; i < segmentCount && segment && segment != start && distance <= horizon; ++i) {
        const double upcoming = speedForSegment(car, segment);
        const double allowed = allowedApproachSpeed(upcoming, std::max(0.0, distance - margin),
            a0, b, BRAKING_MODEL, fastest);
        target = std::min(target, allowed);
        distance += std::max(0.0, double(segment->length));
        segment = segment->next;
    }
    return target;
}

static double
gearRatio(tCarElt* car, int gear)
{
    const int index = gear + car->_gearOffset;
    if (gear < 1 || gear >= car->_gearNb || index < 0 || index >= MAX_GEARS) {
        return 0.0;
    }
    return car->_gearRatio[index];
}

int
SpeedDriver::chooseGear(tCarElt* car, double time)
{
    if (car->_gear < 1) {
        requestedGear = 1;
        return requestedGear;
    }
    if (car->_gear != requestedGear || time - lastShiftTime < SHIFT_DELAY) {
        return requestedGear;
    }
    const int gear = car->_gear;
    const double ratio = gearRatio(car, gear);
    const double radius = car->_wheelRadius(drivenWheels == DrivenWheels::Front ? FRNT_RGT : REAR_RGT);
    if (ratio <= 0.0 || radius <= 0.0 || car->_enginerpmRedLine <= 0.0) {
        return gear;
    }
    const double wheelSpeed = std::max(0.0, double(car->_speed_x)) / radius;
    const double redLine = car->_enginerpmRedLine; // rad/s, despite the member's name
    if (gearRatio(car, gear + 1) > 0.0 && car->_enginerpm > SHIFT_UP * redLine &&
        wheelSpeed * ratio > 0.80 * redLine) {
        requestedGear = gear + 1;
    } else if (gear > 1 && gearRatio(car, gear - 1) > 0.0 &&
        car->_enginerpm < 0.55 * redLine && wheelSpeed * gearRatio(car, gear - 1) < SHIFT_DOWN * redLine) {
        requestedGear = gear - 1;
    }
    if (requestedGear != gear) {
        lastShiftTime = time;
    }
    return requestedGear;
}

double
SpeedDriver::filterABS(tCarElt* car, double brake) const
{
    if (!ENABLE_ABS || car->_speed_x < 3.0) {
        return brake;
    }
    double rollingRatio = 0.0;
    for (int i = 0; i < 4; ++i) {
        rollingRatio += car->_wheelSpinVel(i) * car->_wheelRadius(i) / car->_speed_x;
    }
    rollingRatio /= 4.0;
    return rollingRatio < 0.9 ? brake * clampUnit(rollingRatio) : brake;
}

double
SpeedDriver::filterTraction(tCarElt* car, double throttle) const
{
    if (!ENABLE_TRACTION_CONTROL || car->_speed_x < 0.0) {
        return throttle;
    }
    double drivenSpeed = 0.0;
    int count = 0;
    for (int i = 0; i < 4; ++i) {
        const bool front = i == FRNT_RGT || i == FRNT_LFT;
        if (drivenWheels == DrivenWheels::All ||
            (front && drivenWheels == DrivenWheels::Front) || (!front && drivenWheels == DrivenWheels::Rear)) {
            drivenSpeed += car->_wheelSpinVel(i) * car->_wheelRadius(i);
            ++count;
        }
    }
    drivenSpeed /= count;
    // Reduce progressively rather than alternating full power and zero power.
    const double slip = drivenSpeed - car->_speed_x;
    return std::max(0.0, throttle - std::max(0.0, slip - 2.0) / 10.0);
}

void
SpeedDriver::applySpeedTarget(tCarElt* car, double target, double brakeLimit)
{
    targetSpeed = std::max(0.0, target);
    const double error = targetSpeed - car->_speed_x;
    const double throttle = error > 0.3 ? clampUnit(0.12 + 0.18 * error) : 0.0;
    double brake = error < -0.35 ? std::min(clampUnit(brakeLimit), 0.18 * (-error - 0.35)) : 0.0;
    if (targetSpeed < 0.1 && std::fabs(car->_speed_x) < 1.0) {
        brake = std::max(brake, 0.4);
    }
    car->ctrl.accelCmd = static_cast<tdble>(clampUnit(filterTraction(car, throttle)));
    car->ctrl.brakeCmd = static_cast<tdble>(clampUnit(filterABS(car, brake)));
}

void
SpeedDriver::drive(tCarElt* car, tSituation* situation)
{
    car->ctrl = tCarCtrl{};
    if (car->_speed_x < -0.3) {
        // Do not request a forward gear while still rolling backwards.
        car->ctrl.gear = car->_gear;
        car->ctrl.brakeCmd = 0.8f;
        targetSpeed = 0.0;
        return;
    }
    // Keep the familiar steering rule; this chapter changes longitudinal control.
    double angle = RtTrackSideTgAngleL(&car->_trkPos) - car->_yaw;
    NORM_PI_PI(angle);
    angle -= car->_trkPos.toMiddle / car->_trkPos.seg->width;
    car->ctrl.steer = static_cast<tdble>(std::max(-1.0, std::min(1.0, angle / car->_steerLock)));
    applySpeedTarget(car, chooseTargetSpeed(car));
    car->ctrl.gear = chooseGear(car, situation->currentTime);
}
*/
