use std::borrow::Borrow as _;
use std::{ffi::CStr, marker::PhantomData};

use crate::c_api::list::TqList;
use crate::c_api::parm::{Parm, XmlCarModel};
use crate::c_api::tgf::{DynPt, PosLocalGlobal, Posd, Pt3D};
use crate::c_api::track::{tracktype, CTrack, CTrackSeg, CTrkLocPos, HasTrack, Track, TrackSeg};
use crate::c_api::{CallScopable, CallScope};
use crate::ffi::tWheelSpec;
use crate::prelude::*;
use bitflags::bitflags;
use derive_more::TryFrom;
use strum::EnumIter;

bitflags! {
    #[derive(Clone, Copy, Debug,Default, Eq, PartialEq)]
    pub struct Lights : u32
    {
        const HEAD1 = crate::ffi::RM_LIGHT_HEAD1;
        const HEAD2 = crate::ffi::RM_LIGHT_HEAD2;
    }
}

bitflags! {
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
    pub struct RaceCommand : u32
    {
        const PIT_ASKED = crate::ffi::RM_CMD_PIT_ASKED;
    }
}

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct CarState : u32
    {
        const FINISH = crate::ffi::RM_CAR_STATE_FINISH;
        const PIT = crate::ffi::RM_CAR_STATE_PIT;
        const DNF = crate::ffi::RM_CAR_STATE_DNF;
        const PULLUP = crate::ffi::RM_CAR_STATE_PULLUP;
        const PULLSIDE = crate::ffi::RM_CAR_STATE_PULLSIDE;
        const PULLDN = crate::ffi::RM_CAR_STATE_PULLDN;
        const BROKEN = crate::ffi::RM_CAR_STATE_BROKEN;
        const OUTOFGAS = crate::ffi::RM_CAR_STATE_OUTOFGAS;
        const ELIMINATED = crate::ffi::RM_CAR_STATE_ELIMINATED;
        const SIMU_NO_MOVE = crate::ffi::RM_CAR_STATE_SIMU_NO_MOVE;
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, TryFrom, EnumIter)]
#[repr(i32)]
#[try_from(repr)]
pub enum CarCorner {
    FrontRight = crate::ffi::FRNT_RGT as i32,
    FrontLeft = crate::ffi::FRNT_LFT as i32,
    RearRight = crate::ffi::REAR_RGT as i32,
    RearLeft = crate::ffi::REAR_LFT as i32,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, TryFrom, EnumIter)]
#[repr(i32)]
#[try_from(repr)]
pub enum CarEnd {
    Front = crate::ffi::FRNT as i32,
    Rear = crate::ffi::REAR as i32,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, TryFrom, EnumIter)]
#[repr(i32)]
#[try_from(repr)]
pub enum CarSide {
    Left = crate::ffi::LEFT as i32,
    Right = crate::ffi::RIGHT as i32,
}

#[derive(Copy, Clone, Debug)]
pub struct MsgColor {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

#[derive(Clone, Default, Debug)]
pub struct CarControl {
    pub steer: f32,
    pub accel_cmd: f32,
    pub brake_cmd: f32,
    pub clutch_cmd: f32,
    pub gear: i8,
    pub race_cmd: RaceCommand,
    pub msg: smallvec::SmallVec<[String; 4]>,
    pub color: MsgColor,
    pub light_cmd: Lights,
    pub brake_repetition_cmd: u32,
}

impl Default for MsgColor {
    fn default() -> Self {
        Self {
            red: 1.0f32,
            green: 1.0f32,
            blue: 1.0f32,
            alpha: 1.0f32,
        }
    }
}

impl Into<[f32; 4]> for MsgColor {
    fn into(self) -> [f32; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }
}

fn msg_to_array<'this>(s: impl Iterator<Item = &'this str>) -> [[i8; 32]; 4] {
    let mut res: [[i8; 32]; 4] = Default::default();
    s.enumerate().for_each(|(index, msg)| {
        if let Some((end_index, _)) = msg
            .char_indices()
            .filter(|(ci, _)| *ci <= crate::ffi::RM_MSG_LEN as usize)
            .last()
        {
            res[index].copy_from_slice(bytemuck::cast_slice::<u8, i8>(msg[..end_index].as_bytes()));
        }
    });
    res
}

impl Into<crate::ffi::tCarCtrl> for CarControl {
    fn into(self) -> crate::ffi::tCarCtrl {
        crate::ffi::tCarCtrl {
            steer: self.steer,
            accelCmd: self.accel_cmd,
            brakeCmd: self.brake_cmd,
            clutchCmd: self.clutch_cmd,
            gear: self.gear as i32,
            raceCmd: self.race_cmd.bits() as i32,
            msg: msg_to_array(self.msg.iter().map(|st| st.as_str())),
            msgColor: self.color.into(),
            lightCmd: self.light_cmd.bits() as i32,
            brakeRepartitionCmd: self.brake_repetition_cmd as i32,
        }
    }
}

pub struct CCar<'track>(*const crate::ffi::tCarElt, PhantomData<&'track ()>);

unsafe impl<'track> CallScopable for CCar<'track> {}

impl<'track> CCar<'track> {
    pub unsafe fn from_ptr(f: *const crate::ffi::tCarElt) -> Self {
        CCar(f, PhantomData)
    }

    fn to_ref(&self) -> &crate::ffi::tCarElt {
        unsafe { self.0.as_ref() }.expect("NullreferenceException")
    }
    fn ccar_priv_<'this>(&'this self) -> &'this crate::ffi::tPrivCar {
        &unsafe { self.0.as_ref() }.expect("non zero pointer").priv_
    }
    fn ccar_race<'this>(&'this self) -> &'this crate::ffi::tCarRaceInfo {
        &unsafe { self.0.as_ref() }.expect("non zero pointer").race
    }
}

#[repr(i32)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum DriverType {
    Human = 1,
    Robot = 2,
}

impl TryFrom<i32> for DriverType {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(DriverType::Human),
            2 => Ok(DriverType::Robot),
            _ => Err(()),
        }
    }
}

pub trait Car<'track>: HasTrack<'track> {
    fn race<'this>(&'this self) -> CallScope<'this, impl CarRaceInfo<'track>>;
    fn init<'this>(&'this self) -> CallScope<'this, impl CarInit<'track>>;
    fn index(&self) -> i32;
    fn location_world(&self) -> LengthPoint2<f64>;
    fn name(&self) -> &'track CStr;
    fn teamname(&self) -> &'track CStr;
    fn carname(&self) -> &'track CStr;
    fn category(&self) -> &'track CStr;
    fn race_number(&self) -> i32;
    fn race_rank(&self) -> i32;
    fn driver_type(&self) -> DriverType;
    fn skill_level(&self) -> i32;
    fn best_lap_time(&self) -> Time<f64>;
    fn commit_best_lap_time(&self) -> bool;
    fn delta_best_lap_time(&self) -> Time<f64>;
    fn cur_lap_time(&self) -> Time<f64>;
    fn last_lap_time(&self) -> Time<f64>;
    fn cur_time(&self) -> Time<f64>;
    fn top_speed(&self) -> Velocity<f32>;
    fn current_min_speed_for_lap(&self) -> Velocity<f32>;
    fn laps(&self) -> i32;
    fn nb_pit_stops(&self) -> i32;
    fn remaining_laps(&self) -> i32;
    fn pos(&self) -> i32;
    fn time_behind_leader(&self) -> Time<f64>;
    fn laps_behind_leader(&self) -> i32;
    fn time_behind_prev(&self) -> Time<f64>;
    fn time_before_next(&self) -> Time<f64>;
    fn dist_raced(&self) -> Length<f32>;
    fn dist_from_start_line(&self) -> Length<f32>;
    fn scheduled_event_time(&self) -> Time<f64>;
    fn penalty_time(&self) -> Time<f32>;

    fn position_dyn(&self) -> LengthPoint3<f32>;
    fn roll(&self) -> Angle<f32>;
    fn pitch(&self) -> Angle<f32>;
    fn yaw(&self) -> Angle<f32>;
    fn yaw_rate(&self) -> Angle<f32>;
    fn speed(&self) -> VelocityVector3<f32>;
    fn accel(&self) -> AccelerationVector3<f32>;
    fn speed_global(&self) -> VelocityVector3<f32>;

    //private

    fn corner(&self, corner: CarCorner) -> impl PosLocalGlobal;
    fn trkpos(&self) -> tracktype!(Self ;; TrkLocPosUnknown);
}

pub trait CarWithPrivate<'track>: Car<'track> {
    fn private<'this>(&'this self) -> CallScope<'this, impl CarPrivate<'track, Car = Self>>;
}

pub trait CarPenalty {
    fn lap_to_clear(&self) -> usize;
    fn penalty(&self) -> i32;
}

pub trait CarInit<'track> {
    fn name(&self) -> &'track CStr;
    fn teamname(&self) -> &'track CStr;
    fn car_name(&self) -> &'track CStr;
    fn category(&self) -> &'track CStr;
    fn race_number(&self) -> i32;
    /**< Car's race number */
    fn start_rank(&self) -> i32;
    /**< Car's starting position */
    fn driver_type(&self) -> i32;
    /**< Driver type */
    fn skill_level(&self) -> i32;
    /**< Driver's skill level (0=rookie -> 3=pro) */
    //tdble	iconColor[3];		/**< Car color in leaders board */
    fn dimension(&self) -> LengthPoint3<f32>;
    /**< Car's mesures */
    fn drv_pos(&self) -> LengthPoint3<f32>;
    /**< Driver's position */
    fn bonnet_pos(&self) -> LengthPoint3<f32>;
    /**< Bonnet's position */
    fn tank(&self) -> Volume<f32>;
    /**< Fuel tank capa */
    fn steer_lock(&self) -> Angle<f32>;
    /**< Steer lock angle */
    fn stat_gc(&self) -> LengthPoint3<f32>; /* Static pos of GC (should be the origin of car axis) */
    fn wheels(&self) -> [impl CarWheelSpec; 4];
    fn wheel(&self, corner: CarCorner) -> impl CarWheelSpec;
    //tWheelSpec	wheel[4];		/* Wheels specifications */
    //tVisualAttributes visualAttr; 	/* Visual attributes */
}

pub trait CarPrivate<'track> {
    type Car: Car<'track>;
    type CarPenalty: CarPenalty;

    fn car(&self) -> Self::Car;
    fn params_handle(&self);
    fn car_handle(&self) -> Parm<XmlCarModel>;
    fn driver_index(&self) -> usize;
    fn mod_name(&self) -> &CStr;
    fn wheel(
        &self,
        corner: CarCorner,
    ) -> impl CarWheelState<'track, tracktype!(Self::Car ;; SegmentUnknown)>; // <<Car as Car<'track>>::Track as Track<'track>>::SegmentUnknown>;
    fn corner(&self, corner: CarCorner) -> impl Posd;
    fn gear(&self) -> i32;
    fn fuel(&self) -> Volume<f32>;
    fn engine_rpm(&self) -> AngularVelocity<f32>;
    fn engine_rpm_redline(&self) -> AngularVelocity<f32>;
    fn engine_rpm_max(&self) -> AngularVelocity<f32>;
    fn engine_rpm_max_tq(&self) -> Torque<f32>;
    fn engine_rpm_max_power(&self) -> Power<f32>;
    fn gear_ratio(&self) -> &[f32];
    fn gear_nb(&self) -> usize;
    fn gear_offset(&self) -> usize;
    fn skid(&self, corner: CarCorner) -> f32;
    fn reaction(&self, corner: CarCorner) -> f32;
    fn collision(&self) -> i32;
    fn sim_collision(&self) -> i32;
    fn smoke(&self) -> f32;
    fn normal(&self) -> AccelerationVector3<f32>;
    fn collpos(&self) -> VelocityVector3<f32>;
    fn dammage(&self) -> i32;
    fn debug(&self) -> i32;
    fn collision_state(&self);
    fn local_pressure(&self) -> Pressure<f32>;
    fn rep_cmd_max_clicks(&self) -> i32;
    fn brake_repartition_cmd(&self) -> i32;
    fn other_surface_contribution(&self, corner: CarCorner) -> f32;
    fn other_surface_seg(&self, corner: CarCorner)
        -> Option<tracktype!(Self::Car;;SegmentUnknown)>;
}

pub trait CarRaceInfo<'track> {
    fn best_lap_time(&self) -> Time<f64>;
    fn commit_best_lap_time(&self) -> bool;
    fn delta_best_lap_time(&self) -> Time<f64>;
    fn cur_lap_time(&self) -> Time<f64>;
    fn last_lap_time(&self) -> Time<f64>;
    fn cur_time(&self) -> Time<f64>;
    fn top_speed(&self) -> Velocity<f32>;
    fn current_min_speed_for_lap(&self) -> Velocity<f32>;
    fn laps(&self) -> i32;
    fn nb_pit_stops(&self) -> i32;
    fn remaining_laps(&self) -> i32;
    fn pos(&self) -> i32;
    fn time_behind_leader(&self) -> Time<f64>;
    fn laps_behind_leader(&self) -> i32;
    fn time_behind_prex(&self) -> Time<f64>;
    fn time_before_next(&self) -> Time<f64>;
    fn dist_raced(&self) -> Length<f32>;
    fn dist_from_start_line(&self) -> Length<f32>;
    fn scheduled_event_time(&self) -> Time<f64>;
    fn pit(&self); //-> impl TrackOwnPit;
    fn event(&self) -> i32;
    fn penalties(&self) -> impl Iterator<Item = impl CarPenalty>;
    fn penalty_time(&self) -> Time<f32>;
}

pub trait CarWheelSpec {
    fn rim_radius(&self) -> Length<f32>;
    fn tire_height(&self) -> Length<f32>;
    fn tire_width(&self) -> Length<f32>;
    fn brake_disk_radius(&self) -> Length<f32>;
    fn wheel_radius(&self) -> Length<f32>;
    fn ideal_temperature(&self) -> Temperature<f32>;
}

pub trait CarWheelState<'track, Segment: TrackSeg<'track>> {
    fn rel_pos(&self) -> impl Posd;
    fn spin_vel(&self) -> AngularVelocity<f32>;
    fn brake_temp(&self) -> Ratio<f32>;
    fn state(&self) -> (); //TODO
    fn seg(&self) -> Segment;
    fn roll_res(&self) -> f32;
    fn slip_side(&self) -> f32;
    fn slip_accel(&self) -> f32;
    fn fxyz(&self) -> LengthPoint3<f32>;
    fn current_pressure(&self) -> Pressure<f32>;
    fn current_temperature(&self) -> Temperature<f32>;
    fn current_wear(&self) -> f32;
    fn current_graining(&self) -> f32;
}

impl<'track> CarWithPrivate<'track> for CCar<'track> {
    fn private<'this>(&'this self) -> CallScope<'this, impl CarPrivate<'track, Car = Self>> {
        CallScope::new(CCar(self.0, PhantomData))
    }
}

impl<'track> HasTrack<'track> for CCar<'track> {
    type Track = CTrack<'track>;
}

impl<'track> Car<'track> for CCar<'track> {
    fn race<'this>(&'this self) -> CallScope<'this, impl CarRaceInfo<'track>> {
        CallScope::new(CCar(self.0, PhantomData))
    }
    fn init<'this>(&'this self) -> CallScope<'this, impl CarInit<'track>> {
        CallScope::new(CCar(self.0, PhantomData))
    }
    fn index(&self) -> i32 {
        unsafe { *self.0 }.index
    }

    fn location_world(&self) -> LengthPoint2<f64> {
        LengthPoint2::from_meter(unsafe { *self.0 }.posX, unsafe { *self.0 }.posY)
    }

    fn name(&self) -> &'track CStr {
        unsafe {
            std::mem::transmute(
                CStr::from_bytes_with_nul(bytemuck::cast_slice((*self.0).info.name.as_slice()))
                    .expect("Null terminated string"),
            )
        }
    }

    fn teamname(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.teamname.as_slice())
        }))
        .expect("Null terminated string")
    }
    fn carname(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.carName.as_slice())
        }))
        .expect("Null terminated string")
    }
    fn category(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.category.as_slice())
        }))
        .expect("Null terminated string")
    }
    fn race_number(&self) -> i32 {
        unsafe { *self.0 }.info.raceNumber
    }
    fn race_rank(&self) -> i32 {
        unsafe { *self.0 }.info.startRank
    }
    fn driver_type(&self) -> DriverType {
        DriverType::try_from(unsafe { *self.0 }.info.driverType).expect("driver_type out of range")
    }
    fn skill_level(&self) -> i32 {
        unsafe { *self.0 }.info.skillLevel
    }

    fn best_lap_time(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.bestLapTime)
    }

    fn commit_best_lap_time(&self) -> bool {
        unsafe { *self.0 }.race.commitBestLapTime
    }

    fn delta_best_lap_time(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.deltaBestLapTime)
    }

    fn cur_lap_time(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.curLapTime)
    }

    fn last_lap_time(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.lastLapTime)
    }

    fn cur_time(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.curTime)
    }

    fn top_speed(&self) -> Velocity<f32> {
        Velocity::new::<meter_per_second>(unsafe { *self.0 }.race.topSpeed)
    }

    fn current_min_speed_for_lap(&self) -> Velocity<f32> {
        Velocity::new::<meter_per_second>(unsafe { *self.0 }.race.currentMinSpeedForLap)
    }

    fn laps(&self) -> i32 {
        unsafe { *self.0 }.race.laps
    }

    fn nb_pit_stops(&self) -> i32 {
        unsafe { *self.0 }.race.nbPitStops
    }

    fn remaining_laps(&self) -> i32 {
        unsafe { *self.0 }.race.remainingLaps
    }

    fn pos(&self) -> i32 {
        unsafe { *self.0 }.race.pos
    }

    fn time_behind_leader(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.timeBehindLeader)
    }

    fn laps_behind_leader(&self) -> i32 {
        unsafe { *self.0 }.race.lapsBehindLeader
    }

    fn time_behind_prev(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.timeBehindPrev)
    }

    fn time_before_next(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.timeBeforeNext)
    }

    fn dist_raced(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.race.distRaced)
    }

    fn dist_from_start_line(&self) -> Length<f32> {
        Length::new::<meter>(unsafe { *self.0 }.race.distFromStartLine)
    }

    fn scheduled_event_time(&self) -> Time<f64> {
        Time::new::<second>(unsafe { *self.0 }.race.scheduledEventTime)
    }

    fn penalty_time(&self) -> Time<f32> {
        Time::new::<second>(unsafe { *self.0 }.race.penaltyTime)
    }
    fn position_dyn(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.pub_.DynGC.point()
    }
    fn roll(&self) -> Angle<f32> {
        unsafe { *self.0 }.pub_.DynGC.euler_angle().roll()
    }
    fn pitch(&self) -> Angle<f32> {
        unsafe { *self.0 }.pub_.DynGC.euler_angle().pitch()
    }
    fn yaw(&self) -> Angle<f32> {
        unsafe { *self.0 }.pub_.DynGC.euler_angle().yaw()
    }
    fn yaw_rate(&self) -> Angle<f32> {
        unsafe { *self.0 }.pub_.DynGC.velocity_euler_angle().yaw()
    }
    fn speed(&self) -> VelocityVector3<f32> {
        unsafe { *self.0 }.pub_.DynGC.velocity()
    }
    fn accel(&self) -> AccelerationVector3<f32> {
        unsafe { *self.0 }.pub_.DynGC.acceleration()
    }
    fn speed_global(&self) -> VelocityVector3<f32> {
        unsafe { *self.0 }.pub_.DynGCg.velocity()
    }
    fn corner(&self, corner: CarCorner) -> impl PosLocalGlobal {
        unsafe { &*self.0 }.pub_.corner[corner as i32 as usize]
    }

    fn trkpos(&self) -> tracktype!(Self::Track ;; TrkLocPosUnknown) {
        CTrkLocPos::new(unsafe { *self.0 }.pub_.trkPos)
    }
}

impl<'track> CarPrivate<'track> for CCar<'track> {
    type Car = CCar<'track>;
    type CarPenalty = CCarPenalty;

    fn car(&self) -> Self::Car {
        unsafe { CCar::from_ptr(self.0) }
    }

    fn params_handle(&self) -> () {
        self.ccar_priv_().borrow().paramsHandle;
    }

    fn car_handle(&self) -> Parm<XmlCarModel> {
        unsafe { Parm::from_ptr(self.ccar_priv_().carHandle) }
    }

    fn driver_index(&self) -> usize {
        self.ccar_priv_().driverIndex as usize
    }

    fn mod_name(&self) -> &CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>(self.ccar_priv_().modName.as_slice())
        }))
        .expect("Null terminated string")
    }

    fn wheel(
        &self,
        corner: CarCorner,
    ) -> impl CarWheelState<'track, tracktype!(Self::Car ;; SegmentUnknown)> {
        self.ccar_priv_().wheel[corner as i32 as usize]
    }

    fn corner(&self, corner: CarCorner) -> impl Posd {
        self.ccar_priv_().corner[corner as i32 as usize]
    }

    fn gear(&self) -> i32 {
        self.ccar_priv_().gear
    }

    fn fuel(&self) -> Volume<f32> {
        Volume::new::<liter>(self.ccar_priv_().fuel)
    }

    fn engine_rpm(&self) -> AngularVelocity<f32> {
        AngularVelocity::new::<radian_per_second>(self.ccar_priv_().enginerpm)
    }

    fn engine_rpm_redline(&self) -> AngularVelocity<f32> {
        AngularVelocity::new::<radian_per_second>(self.ccar_priv_().enginerpmRedLine)
    }

    fn engine_rpm_max(&self) -> AngularVelocity<f32> {
        AngularVelocity::new::<radian_per_second>(self.ccar_priv_().enginerpmMax)
    }

    fn engine_rpm_max_tq(&self) -> Torque<f32> {
        Torque::new::<newton_meter>(self.ccar_priv_().enginerpmMaxTq)
    }

    fn engine_rpm_max_power(&self) -> Power<f32> {
        Power::new::<watt>(self.ccar_priv_().enginerpmMaxPw)
    }

    fn gear_ratio(&self) -> &[f32] {
        self.ccar_priv_().gearRatio.as_slice()
    }

    fn gear_nb(&self) -> usize {
        self.ccar_priv_().gearNb as usize
    }

    fn gear_offset(&self) -> usize {
        self.ccar_priv_().gearOffset as usize
    }

    fn skid(&self, corner: CarCorner) -> f32 {
        self.ccar_priv_().skid[corner as i32 as usize]
    }

    fn reaction(&self, corner: CarCorner) -> f32 {
        self.ccar_priv_().reaction[corner as i32 as usize]
    }

    fn collision(&self) -> i32 {
        self.ccar_priv_().collision
    }

    fn sim_collision(&self) -> i32 {
        self.ccar_priv_().simcollision
    }

    fn smoke(&self) -> f32 {
        self.ccar_priv_().smoke
    }

    fn normal(&self) -> AccelerationVector3<f32> {
        todo!()
    }

    fn collpos(&self) -> VelocityVector3<f32> {
        todo!()
    }

    fn dammage(&self) -> i32 {
        self.ccar_priv_().dammage
    }

    fn debug(&self) -> i32 {
        self.ccar_priv_().debug
    }

    fn collision_state(&self) {
        todo!()
    }

    fn local_pressure(&self) -> Pressure<f32> {
        todo!()
    }

    fn rep_cmd_max_clicks(&self) -> i32 {
        self.ccar_priv_().repCmdMaxClicks
    }

    fn brake_repartition_cmd(&self) -> i32 {
        self.ccar_priv_().brakeRepartitionCmd
    }

    fn other_surface_contribution(&self, corner: CarCorner) -> f32 {
        self.ccar_priv_().otherSurfaceContribution[corner as i32 as usize]
    }

    fn other_surface_seg(
        &self,
        corner: CarCorner,
    ) -> Option<tracktype!(Self::Car;;SegmentUnknown)> {
        Some(self.ccar_priv_().otherSurfaceSeg[corner as i32 as usize])
            .filter(|p| !p.is_null())
            .map(|p| unsafe { CTrackSeg::from_ptr(p) })
    }
}

impl<'track> CarRaceInfo<'track> for CCar<'track> {
    fn best_lap_time(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().bestLapTime)
    }

    fn commit_best_lap_time(&self) -> bool {
        self.ccar_race().commitBestLapTime
    }

    fn delta_best_lap_time(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().bestLapTime)
    }

    fn cur_lap_time(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().curLapTime)
    }

    fn last_lap_time(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().bestLapTime)
    }

    fn cur_time(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().curTime)
    }

    fn top_speed(&self) -> Velocity<f32> {
        Velocity::new::<meter_per_second>(self.ccar_race().topSpeed)
    }

    fn current_min_speed_for_lap(&self) -> Velocity<f32> {
        Velocity::new::<meter_per_second>(self.ccar_race().currentMinSpeedForLap)
    }

    fn laps(&self) -> i32 {
        self.ccar_race().laps
    }

    fn nb_pit_stops(&self) -> i32 {
        self.ccar_race().remainingLaps
    }

    fn remaining_laps(&self) -> i32 {
        self.ccar_race().remainingLaps
    }

    fn pos(&self) -> i32 {
        self.ccar_race().pos
    }

    fn time_behind_leader(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().timeBehindLeader)
    }

    fn laps_behind_leader(&self) -> i32 {
        self.ccar_race().lapsBehindLeader
    }

    fn time_behind_prex(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().timeBehindPrev)
    }

    fn time_before_next(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().timeBeforeNext)
    }

    fn dist_raced(&self) -> Length<f32> {
        Length::new::<meter>(self.ccar_race().distRaced)
    }

    fn dist_from_start_line(&self) -> Length<f32> {
        Length::new::<meter>(self.ccar_race().distFromStartLine)
    }

    fn scheduled_event_time(&self) -> Time<f64> {
        Time::new::<second>(self.ccar_race().scheduledEventTime)
    }

    fn pit(&self) {
        self.ccar_race().pit;
    }

    fn event(&self) -> i32 {
        self.ccar_race().event
    }

    fn penalties(&self) -> impl Iterator<Item = impl CarPenalty> {
        TqList::<crate::ffi::CarPenaltyHead>::iter_from_ref(&self.ccar_race().penaltyList)
            .map(|pl| CCarPenalty(pl))
    }

    fn penalty_time(&self) -> Time<f32> {
        Time::new::<second>(self.ccar_race().penaltyTime)
    }
}

impl<'track> CarInit<'track> for CCar<'track> {
    fn name(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.name.as_slice())
        }))
        .expect("Null terminated string")
    }

    fn teamname(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.teamname.as_slice())
        }))
        .expect("Null terminated string")
    }

    fn car_name(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.carName.as_slice())
        }))
        .expect("Null terminated string")
    }

    fn category(&self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice::<i8, u8>(unsafe {
            std::mem::transmute::<_, &'track [_]>((*self.0).info.category.as_slice())
        }))
        .expect("Null terminated string")
    }

    fn race_number(&self) -> i32 {
        unsafe { *self.0 }.info.raceNumber
    }

    fn start_rank(&self) -> i32 {
        unsafe { *self.0 }.info.startRank
    }

    fn driver_type(&self) -> i32 {
        unsafe { *self.0 }.info.driverType
    }

    fn skill_level(&self) -> i32 {
        unsafe { *self.0 }.info.skillLevel
    }

    fn dimension(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.info.dimension.point()
    }

    fn drv_pos(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.info.drvPos.point()
    }

    fn bonnet_pos(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.info.bonnetPos.point()
    }

    fn tank(&self) -> Volume<f32> {
        Volume::new::<liter>(unsafe { *self.0 }.info.tank)
    }

    fn steer_lock(&self) -> Angle<f32> {
        Angle::new::<radian>(unsafe { *self.0 }.info.steerLock)
    }

    fn stat_gc(&self) -> LengthPoint3<f32> {
        unsafe { *self.0 }.info.statGC.point()
    }

    fn wheels(&self) -> [impl CarWheelSpec; 4] {
        unsafe { *self.0 }.info.wheel
    }

    fn wheel(&self, corner: CarCorner) -> impl CarWheelSpec {
        unsafe { *self.0 }.info.wheel[corner as i32 as usize]
    }
}

pub struct CCarPenalty(*mut crate::ffi::CarPenalty);
impl CarPenalty for CCarPenalty {
    fn lap_to_clear(&self) -> usize {
        unsafe { *self.0 }.lapToClear as usize
    }
    fn penalty(&self) -> i32 {
        unsafe { *self.0 }.penalty
    }
}

impl CarWheelSpec for crate::ffi::tWheelSpec {
    fn rim_radius(&self) -> Length<f32> {
        Length::new::<meter>(self.rimRadius)
    }

    fn tire_height(&self) -> Length<f32> {
        Length::new::<meter>(self.tireHeight)
    }

    fn tire_width(&self) -> Length<f32> {
        Length::new::<meter>(self.tireWidth)
    }

    fn brake_disk_radius(&self) -> Length<f32> {
        Length::new::<meter>(self.brakeDiskRadius)
    }

    fn wheel_radius(&self) -> Length<f32> {
        Length::new::<meter>(self.wheelRadius)
    }

    fn ideal_temperature(&self) -> Temperature<f32> {
        Temperature::new::<kelvin>(self.idealTemperature)
    }
}

impl<'track> CarWheelState<'track, CTrackSeg<'track>> for crate::ffi::tWheelState {
    fn rel_pos(&self) -> impl Posd {
        self.relPos
    }
    #[doc = "< spin velocity rad/s"]
    fn spin_vel(&self) -> AngularVelocity<f32> {
        AngularVelocity::new::<radian_per_second>(self.spinVel)
    }
    fn brake_temp(&self) -> Ratio<f32> {
        Ratio::new::<ratio>(self.brakeTemp)
    }
    fn state(&self) -> () {
        self.state;
    } //TODO
    fn seg(&self) -> CTrackSeg<'track> {
        unsafe { CTrackSeg::from_ptr(self.seg) }
    }
    fn roll_res(&self) -> f32 {
        self.rollRes
    }
    fn slip_side(&self) -> f32 {
        self.slipSide
    }
    fn slip_accel(&self) -> f32 {
        self.slipAccel
    }
    fn fxyz(&self) -> LengthPoint3<f32> {
        LengthPoint3::from_meter(self.Fx, self.Fy, self.Fz)
    }
    fn current_pressure(&self) -> Pressure<f32> {
        Pressure::new::<pascal>(self.currentPressure)
    }
    fn current_temperature(&self) -> Temperature<f32> {
        Temperature::new::<kelvin>(self.currentTemperature)
    }
    fn current_wear(&self) -> f32 {
        self.currentWear
    }
    fn current_graining(&self) -> f32 {
        self.currentGraining
    }
}

impl From<CarCorner> for CarEnd {
    fn from(value: CarCorner) -> CarEnd {
        match value {
            CarCorner::FrontRight => CarEnd::Front,
            CarCorner::FrontLeft => CarEnd::Front,
            CarCorner::RearRight => CarEnd::Rear,
            CarCorner::RearLeft => CarEnd::Rear,
        }
    }
}
