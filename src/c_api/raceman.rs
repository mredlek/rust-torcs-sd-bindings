use std::{borrow::Borrow, marker::PhantomData, ops::Deref};

use crate::{
    c_api::{
        car::{CCar, Car, DriverType},
        track::{tracktype, CTrackTypes, TrackTypes},
        CallScope,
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
    fn car<'this>(&'this self, index: usize) -> CallScope<'this, RT::Car>;
    fn cars<'this>(&'this self) -> Box<[CallScope<'this, RT::Car>]>;
    fn cars_by_race_order<'this>(&'this self) -> Box<[CallScope<'this, RT::Car>]>;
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
    fn car<'this>(
        &'this self,
        index: usize,
    ) -> CallScope<'this, <RobotTypesCapi as RobotTypesTrack<'module, 'track>>::Car> {
        CallScope::new(unsafe { CCar::from_ptr(*(*self.0).cars.offset(index as isize)) })
    }
    fn cars<'this>(
        &'this self,
    ) -> Box<[CallScope<'this, <RobotTypesCapi as RobotTypesTrack<'module, 'track>>::Car>]> {
        let this = unsafe { *self.0 };
        let ncars = this.raceInfo.ncars;
        let mut cars = Vec::with_capacity(ncars as usize);
        for index in 0..ncars {
            cars.push(CallScope::new(unsafe {
                CCar::from_ptr(*(*self.0).cars.offset(index as isize))
            }));
        }
        cars.into_boxed_slice()
    }
    fn cars_by_race_order<'this>(
        &'this self,
    ) -> Box<[CallScope<'this, <RobotTypesCapi as RobotTypesTrack<'module, 'track>>::Car>]> {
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

    fn drive_delta_time(&self, driver_type: DriverType) -> Time64 {
        Time64::new::<second>(unsafe { *self.0 }.driveDeltaTime[driver_type as i32 as usize])
    }
}

impl<'track> CSituation<'track> {
    pub(crate) unsafe fn from_ptr(ptr: *const crate::ffi::tSituation) -> Self {
        CSituation(ptr, PhantomData)
    }
}

pub trait CarListExt {
    fn sort_by_track_order(&mut self);
    fn sort_by_race_order(&mut self);
    fn relative_to_car(&mut self, car_id: i32);
}

impl<'this, 'track, T, U> CarListExt for Box<[T]>
where
    T: Deref<Target = CallScope<'this, U>>,
    U: Car<'track>,
{
    fn sort_by_track_order(&mut self) {
        self.sort_by(|l, r| {
            l.dist_from_start_line()
                .value
                .total_cmp(&r.dist_from_start_line().value)
        });
    }

    fn sort_by_race_order(&mut self) {
        self.sort_by(|l, r| l.dist_raced().value.total_cmp(&r.dist_raced().value));
    }

    fn relative_to_car(&mut self, car_id: i32) {
        let Some(car_pos) = self.iter().position(|c| c.index() == car_id) else {
            return;
        };
        self.rotate_right(self.len() - car_pos - 1);
    }
}
