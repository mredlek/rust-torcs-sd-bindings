use crate::{
    car::{CarRef, DriverType},
    prelude::*,
};
use bitflags::bitflags;

bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct RaceState : u32
    {
        /*const RUNNING = crate::ffi::RM_RACE_RUNNING;
        const FINISHING = crate::ffi::RM_RACE_FINISHING;
        const ENDED = crate::ffi::RM_RACE_ENDED;
        const STARTING = crate::ffi::RM_RACE_STARTING;
        const PRESTART = crate::ffi::RM_RACE_PRESTART;
        const PAUSED = crate::ffi::RM_RACE_PAUSED;*/
    }
}
bitflags! {
    #[derive(Clone, Copy, Default, Eq, PartialEq)]
    pub struct RaceType : u32
    {
        /*const PRACTICE = crate::ffi::RM_TYPE_PRACTICE;
        const QUALIF = crate::ffi::RM_TYPE_QUALIF;
        const RACE = crate::ffi::RM_TYPE_RACE;*/
    }
}

pub trait SituationRef<'track: 'race, 'race> {
    fn ncars<'this>(&'this self) -> i32;
    fn tot_laps<'this>(&'this self) -> i32;
    fn race_state<'this>(&'this self) -> RaceState;
    fn race_type<'this>(&'this self) -> RaceType;
    fn max_dammage<'this>(&'this self) -> i32;
    fn fps<'this>(&'this self) -> i32;

    fn delta_time<'this>(&'this self) -> Time64;
    fn current_time<'this>(&'this self) -> Time64;
    fn number_of_players<'this>(&'this self) -> usize;
    fn car<'this>(&self, index: usize) -> impl CarRef<'track, 'race>;
    fn drive_delta_time<'this>(&'this self, driver_type: DriverType) -> Time64;
}
