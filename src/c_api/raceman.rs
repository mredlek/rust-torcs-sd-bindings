use std::{borrow::Borrow, marker::PhantomData, ops::Deref};

use crate::{
    c_api::{
        car::{CCar, Car, DriverType},
        track::{tracktype, CTrackTypes, TrackTypes},
    },
    prelude::*,
    robot::{RobotTypesCapi, RobotTypesModule, RobotTypesRace, RobotTypesTrack},
};
use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct RaceState : u32
    {
        const RUNNING = crate::ffi::RM_RACE_RUNNING;
        const FINISHING = crate::ffi::RM_RACE_FINISHING;
        const ENDED = crate::ffi::RM_RACE_ENDED;
        const STARTING = crate::ffi::RM_RACE_STARTING;
        const PRESTART = crate::ffi::RM_RACE_PRESTART;
        const PAUSED = crate::ffi::RM_RACE_PAUSED;
    }
}
bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct RaceType : u32
    {
        const PRACTICE = crate::ffi::RM_TYPE_PRACTICE;
        const QUALIF = crate::ffi::RM_TYPE_QUALIF;
        const RACE = crate::ffi::RM_TYPE_RACE;
    }
}

pub unsafe trait CallScopable {}

pub struct CallScope<'call, T>(T, PhantomData<&'call ()>);

impl<'call, T: CallScopable> CallScope<'call, T> {
    pub fn borrow_for_call<'module: 'call, 'this, RT: RobotTypesModule<'module>>(
        &'this self,
        _types: &'call RT,
    ) -> &'call T
    where
        'call: 'this,
    {
        unsafe { std::mem::transmute(&self.0) }
    }

    pub(crate) fn new(val: T) -> Self {
        CallScope(val, PhantomData)
    }
}
impl<'call, T> AsRef<T> for CallScope<'call, T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

impl<'call, T> Borrow<T> for CallScope<'call, T> {
    fn borrow(&self) -> &T {
        &self.0
    }
}

impl<'call, T> Deref for CallScope<'call, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub(crate) struct CSituation<'track>(*const crate::ffi::tSituation, PhantomData<&'track ()>);

pub trait RaceAdmInfo {
    fn ncars(&self) -> i32;
    fn tot_laps(&self) -> i32;
    fn race_state(&self) -> RaceState;
    fn race_type(&self) -> RaceType;
    fn max_dammage(&self) -> i32;
    fn fps(&self) -> u64;
}

pub trait TrackSituation<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track> + ?Sized> {
    fn delta_time(&self) -> Time64;
    fn current_time(&self) -> Time64;
    fn number_of_players(&self) -> i32;
    fn car(&self, index: usize) -> RT::Car;
    fn drive_delta_time(&self, driver_type: DriverType) -> Time64;
}

pub trait RaceSituation<
    'module: 'track,
    'track: 'race,
    'race,
    RT: RobotTypesRace<'module, 'track, 'race> + ?Sized,
>
{
    fn race_info(&self) -> impl RaceAdmInfo;
}

impl<'race> RaceAdmInfo for crate::ffi::tRaceAdmInfo {
    fn ncars(&self) -> i32 {
        self.ncars
    }

    fn tot_laps(&self) -> i32 {
        self.totLaps
    }

    fn race_state(&self) -> RaceState {
        RaceState::from_bits_truncate(self.state as u32)
    }

    fn race_type(&self) -> RaceType {
        RaceType::from_bits_truncate(self.type_ as u32)
    }

    fn max_dammage(&self) -> i32 {
        self.maxDammage
    }

    fn fps(&self) -> u64 {
        self.fps
    }
}

impl<'module: 'track, 'track: 'race, 'race> RaceSituation<'module, 'track, 'race, RobotTypesCapi>
    for CSituation<'track>
{
    fn race_info(&self) -> impl RaceAdmInfo {
        unsafe { *self.0 }.raceInfo
    }
}
impl<'module: 'track, 'track: 'race, 'race: 'call, 'call>
    TrackSituation<'module, 'track, RobotTypesCapi> for CSituation<'track>
{
    fn delta_time(&self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.deltaTime)
    }

    fn current_time(&self) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.currentTime)
    }

    fn number_of_players(&self) -> i32 {
        unsafe { *self.0 }.nbPlayers
    }

    fn car(&self, index: usize) -> <RobotTypesCapi as RobotTypesTrack<'module, 'track>>::Car {
        unsafe { CCar::from_ptr(*(*self.0).cars.offset(index as isize)) }
    }

    fn drive_delta_time(&self, driver_type: DriverType) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.driveDeltaTime[driver_type as i32 as usize])
    }
}

impl<'track> CSituation<'track> {
    pub(crate) unsafe fn from_ptr(ptr: *const crate::ffi::tSituation) -> Self {
        CSituation(ptr, PhantomData)
    }
}
