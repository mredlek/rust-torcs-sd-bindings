use bumpalo::Bump;
mod brake;
mod recovery;
mod speed;
use torcs_sd_bindings::c_api::car::Car;
use torcs_sd_bindings::c_api::raceman::TrackSituation;
use torcs_sd_bindings::c_api::track::Track;
use torcs_sd_bindings::prelude::*;

use torcs_sd_bindings::robot::{RobotTypesModule, RobotTypesRace, RobotTypesTrack};
use torcs_sd_bindings::{
    c_api::{
        car::CarControl,
        robot::{CCarSettings, PitCmdCallbackResult},
    },
    robot::Robot,
};
use uom::si::f32::Velocity;

use crate::recovery::Recovery;

#[allow(dead_code)]
struct Tutorial3 {}

struct Tutorial3Track<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track>> {
    track: <RT as RobotTypesTrack<'module, 'track>>::Track,
}

struct Tutorial3Race {
    recovery: recovery::Recovery,
}

torcs_sd_bindings::robotmodule!(tutorial3: crate::Tutorial3);

static REVERSE_INTO_BARRIER: bool = false;
static BARRIER_ON_LEFT: bool = true;

impl Robot for Tutorial3 {
    type ModuleData<'module, RT: RobotTypesModule<'module> + 'module> = ();
    type SharedTrackData<
        'module: 'track,
        'track,
        RT: RobotTypesTrack<'module, 'track> + 'module + 'track,
    > = Tutorial3Track<'module, 'track, RT>;

    type TrackData<
        'module: 'track,
        'track,
        RT: RobotTypesTrack<'module, 'track> + 'module + 'track,
    > = ();

    type SharedRaceData<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    > = ();

    type RaceData<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    > = Tutorial3Race;

    fn init_module<
        'module: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesModule<'module> + 'module + 'call,
    >(
        _types: &'call RT,
        builder: &mut torcs_sd_bindings::robot::RobotModuleBuilder,
        _arena: &'module Bump,
    ) -> Self::ModuleData<'module, RT> {
        builder
            .add_fixed_robot(String::from("tutorial 3a"), String::from("Tutorial 3A"))
            .expect("Create robot succeeded");
        ()
    }

    fn new_track<
        'module: 'track,
        'track: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track> + 'module + 'track,
    >(
        _types: &'call RT,
        shared_track: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &mut Self::ModuleData<'module, RT>,
        track: <RT as torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track>>::Track,
        _car_handle: &'call <RT as torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track>>::Car,
        _s: &'call <RT as torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track>>::TrackSituation,
        _arena: &'track Bump,
    ) -> (Self::TrackData<'module, 'track, RT>, Option<CCarSettings>) {
        shared_track.replace(Tutorial3Track { track });
        ((), None)
    }

    fn new_race<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _types: &'call RT,
        _shared_race: &mut Option<Self::SharedRaceData<'module, 'track, 'race, RT>>,
        _track_data: &'call mut Self::TrackData<'module, 'track, RT>,
        _shared_track_data: &'call mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &'call mut Self::ModuleData<'module, RT>,
        _car: &'call RT::PrivateCar,
        s: &'call RT::RaceSituation,
        _arena: &'track Bump,
    ) -> Self::RaceData<'module, 'track, 'race, RT> {
        let mut racedata = Tutorial3Race {
            recovery: Recovery::new(),
        };
        racedata.recovery.reset(s.current_time());
        racedata
    }

    fn end_race<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _types: &RT,
        _race_data: Self::RaceData<'module, 'track, 'race, RT>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race, RT>>,
        _track_data: &mut Self::TrackData<'module, 'track, RT>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &mut Self::ModuleData<'module, RT>,
        _car: &'call RT::PrivateCar,
        _s: &'call RT::RaceSituation,
    ) {
    }

    fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        types: &RT,
        race_data: &mut Self::RaceData<'module, 'track, 'race, RT>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race, RT>>,
        _track_data: &mut Self::TrackData<'module, 'track, RT>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &mut Self::ModuleData<'module, RT>,
        car: &'call RT::PrivateCar,
        situation: &'call RT::RaceSituation,
    ) -> CarControl {
        if let Some(control) = race_data.recovery.drive_if_needed(types, car, &situation) {
            race_data.recovery.reset(situation.current_time());
            return control;
        }
        todo!()
    }

    fn shutdown<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _race_data: Option<Self::RaceData<'module, 'track, 'race, RT>>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race, RT>>,
        _track_data: Option<Self::TrackData<'module, 'track, RT>>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module: &mut Self::ModuleData<'module, RT>,
    ) {
    }

    fn pit_cmd<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _types: &RT,
        _race_data: &'call mut Self::RaceData<'module, 'track, 'race, RT>,
        _shared_race_data: &'call mut Option<Self::SharedRaceData<'module, 'track, 'race, RT>>,
        _track_data: &mut Self::TrackData<'module, 'track, RT>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &mut Self::ModuleData<'module, RT>,
        _car: &'call RT::PrivateCar,
        _s: &'call RT::RaceSituation,
    ) -> ((), PitCmdCallbackResult) {
        ((), PitCmdCallbackResult::ReturnImmidiately)
    }
}
