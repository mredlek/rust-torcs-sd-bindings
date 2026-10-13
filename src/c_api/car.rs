use std::{ffi::CStr, marker::PhantomData};

use crate::c_api::tgf::{DynPt, Posd};
use crate::prelude::*;
use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct Lights : u32
    {
        const HEAD1 = crate::ffi::RM_LIGHT_HEAD1;
        const HEAD2 = crate::ffi::RM_LIGHT_HEAD2;
    }
}

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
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

#[derive(Copy, Clone)]
pub struct MsgColor {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

#[derive(Clone, Default)]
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

pub struct CCar<'track: 'this, 'this>(
    #[allow(dead_code)] *const crate::ffi::tCarElt,
    PhantomData<&'track ()>,
    PhantomData<&'this ()>,
);

impl<'track: 'this, 'this> CCar<'track, 'this> {
    pub unsafe fn from(f: *const crate::ffi::tCarElt) -> Self {
        CCar(f, PhantomData, PhantomData)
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

pub trait CarRef<'track, 'race> {
    fn index<'this>(&'this self) -> i32;
    fn location_world<'this>(&'this self) -> Point2<Length64>;
    fn name<'this>(&'this self) -> &'track CStr;
    fn teamname<'this>(&'this self) -> &'track CStr;
    fn carname<'this>(&'this self) -> &'track CStr;
    fn category<'this>(&'this self) -> &'track CStr;
    fn race_number<'this>(&'this self) -> i32;
    fn race_rank<'this>(&'this self) -> i32;
    fn driver_type<'this>(&'this self) -> DriverType;
    fn skill_level<'this>(&'this self) -> i32;
    fn best_lap_time<'this>(&'this self) -> Time64;
    fn commit_best_lap_time<'this>(&'this self) -> bool;
    fn delta_best_lap_time<'this>(&'this self) -> Time64;
    fn cur_lap_time<'this>(&'this self) -> Time64;
    fn last_lap_time<'this>(&'this self) -> Time64;
    fn cur_time<'this>(&'this self) -> Time64;
    fn top_speed<'this>(&'this self) -> Velocity;
    fn current_min_speed_for_lap<'this>(&'this self) -> Velocity;
    fn laps<'this>(&'this self) -> i32;
    fn nb_pit_stops<'this>(&'this self) -> i32;
    fn remaining_laps<'this>(&'this self) -> i32;
    fn pos<'this>(&'this self) -> i32;
    fn time_behind_leader<'this>(&'this self) -> Time64;
    fn laps_behind_leader<'this>(&'this self) -> i32;
    fn time_behind_prev<'this>(&'this self) -> Time64;
    fn time_before_next<'this>(&'this self) -> Time64;
    fn dist_raced<'this>(&'this self) -> Length;
    fn dist_from_start_line<'this>(&'this self) -> Length;
    fn scheduled_event_time<'this>(&'this self) -> Time64;
    fn penalty_time<'this>(&'this self) -> Time;

    fn position_dyn(&self) -> Point3<Length>;
    fn roll(&self) -> Angle;
    fn pitch(&self) -> Angle;
    fn yaw(&self) -> Angle;
    fn yaw_rate(&self) -> Angle;
    fn speed(&self) -> Vector3<Velocity>;
    fn accel(&self) -> Vector3<Acceleration>;
    fn speed_global(&self) -> Vector3<Velocity>;
}

impl<'track: 'race, 'race: 'a, 'a> CarRef<'track, 'race> for CCar<'track, 'a> {
    fn index<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.index
    }

    fn location_world<'this>(&'this self) -> Point2<Length64> {
        point!(
            Length64::new::<meter>(unsafe { *self.0 }.posX),
            Length64::new::<meter>(unsafe { *self.0 }.posY),
        )
    }

    fn name<'this>(&'this self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice(unsafe {
            (*self.0).info.name.as_slice()
        }))
        .expect("Null terminated string")
    }

    fn teamname<'this>(&'this self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice(unsafe {
            (*self.0).info.teamname.as_slice()
        }))
        .expect("Null terminated string")
    }
    fn carname<'this>(&'this self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice(unsafe {
            (*self.0).info.carName.as_slice()
        }))
        .expect("Null terminated string")
    }
    fn category<'this>(&'this self) -> &'track CStr {
        CStr::from_bytes_with_nul(bytemuck::cast_slice(unsafe {
            (*self.0).info.category.as_slice()
        }))
        .expect("Null terminated string")
    }
    fn race_number<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.info.raceNumber
    }
    fn race_rank<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.info.startRank
    }
    fn driver_type<'this>(&'this self) -> DriverType {
        DriverType::try_from(unsafe { *self.0 }.info.driverType).expect("driver_type out of range")
    }
    fn skill_level<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.info.skillLevel
    }

    fn best_lap_time<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.bestLapTime)
    }

    fn commit_best_lap_time<'this>(&'this self) -> bool {
        unsafe { *self.0 }.race.commitBestLapTime
    }

    fn delta_best_lap_time<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.deltaBestLapTime)
    }

    fn cur_lap_time<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.curLapTime)
    }

    fn last_lap_time<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.lastLapTime)
    }

    fn cur_time<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.curTime)
    }

    fn top_speed<'this>(&'this self) -> Velocity {
        Velocity::new::<meter_per_second>(unsafe { *self.0 }.race.topSpeed)
    }

    fn current_min_speed_for_lap<'this>(&'this self) -> Velocity {
        Velocity::new::<meter_per_second>(unsafe { *self.0 }.race.currentMinSpeedForLap)
    }

    fn laps<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.race.laps
    }

    fn nb_pit_stops<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.race.nbPitStops
    }

    fn remaining_laps<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.race.remainingLaps
    }

    fn pos<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.race.pos
    }

    fn time_behind_leader<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.timeBehindLeader)
    }

    fn laps_behind_leader<'this>(&'this self) -> i32 {
        unsafe { *self.0 }.race.lapsBehindLeader
    }

    fn time_behind_prev<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.timeBehindPrev)
    }

    fn time_before_next<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.timeBeforeNext)
    }

    fn dist_raced<'this>(&'this self) -> Length {
        Length::new::<meter>(unsafe { *self.0 }.race.distRaced)
    }

    fn dist_from_start_line<'this>(&'this self) -> Length {
        Length::new::<meter>(unsafe { *self.0 }.race.distFromStartLine)
    }

    fn scheduled_event_time<'this>(&'this self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.race.scheduledEventTime)
    }

    fn penalty_time<'this>(&'this self) -> Time {
        Time::new::<second>(unsafe { *self.0 }.race.penaltyTime)
    }
    fn position_dyn(&self) -> Point3<Length> {
        unsafe { *self.0 }.pub_.DynGC.point()
    }
    fn roll(&self) -> Angle {
        unsafe { *self.0 }.pub_.DynGC.euler_angle().roll()
    }
    fn pitch(&self) -> Angle {
        unsafe { *self.0 }.pub_.DynGC.euler_angle().pitch()
    }
    fn yaw(&self) -> Angle {
        unsafe { *self.0 }.pub_.DynGC.euler_angle().yaw()
    }
    fn yaw_rate(&self) -> Angle {
        unsafe { *self.0 }.pub_.DynGC.velocity_euler_angle().yaw()
    }
    fn speed(&self) -> Vector3<Velocity> {
        unsafe { *self.0 }.pub_.DynGC.velocity()
    }
    fn accel(&self) -> Vector3<Acceleration> {
        unsafe { *self.0 }.pub_.DynGC.acceleration()
    }
    fn speed_global(&self) -> Vector3<Velocity> {
        unsafe { *self.0 }.pub_.DynGCg.velocity()
    }
}
