use std::marker::PhantomData;

use crate::{
    c_api::car::{CCar, CarRef, DriverType},
    prelude::*,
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

pub(crate) struct CSituation<'track: 'race, 'race: 'this, 'this>(
    &'this crate::ffi::tSituation,
    PhantomData<(&'track (), &'race ())>,
);

pub trait RaceAdmInfo {
    fn ncars(&self) -> i32;
    fn tot_laps(&self) -> i32;
    fn race_state(&self) -> RaceState;
    fn race_type(&self) -> RaceType;
    fn max_dammage(&self) -> i32;
    fn fps(&self) -> u64;
}

pub trait Situation<'track: 'race, 'race> {
    fn race_info(&self) -> impl RaceAdmInfo;
    fn delta_time(&self) -> Time64;
    fn current_time(&self) -> Time64;
    fn number_of_players(&self) -> i32;
    fn car(&self, index: usize) -> impl CarRef<'track, 'race>;
    fn drive_delta_time(&self, driver_type: DriverType) -> Time64;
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

impl<'track: 'race, 'race: 'this, 'this> Situation<'track, 'race>
    for CSituation<'track, 'race, 'this>
{
    fn race_info(&self) -> impl RaceAdmInfo {
        self.0.raceInfo
    }

    fn delta_time(&self) -> Time64 {
        Time64::new::<second>(self.0.deltaTime)
    }

    fn current_time(&self) -> Time64 {
        Time64::new::<second>(self.0.currentTime)
    }

    fn number_of_players(&self) -> i32 {
        self.0.nbPlayers
    }

    fn car(&self, index: usize) -> impl CarRef<'track, 'race> {
        unsafe { CCar::from_ptr(*self.0.cars.offset(index as isize)) }
    }

    fn drive_delta_time(&self, driver_type: DriverType) -> Time64 {
        Time64::new::<second>(self.0.driveDeltaTime[driver_type as i32 as usize])
    }
}

impl<'track: 'race, 'race: 'this, 'this> CSituation<'track, 'race, 'this> {
    pub(crate) unsafe fn from_ptr(ptr: *const crate::ffi::tSituation) -> Self {
        CSituation(unsafe { &*ptr }, PhantomData)
    }
}
