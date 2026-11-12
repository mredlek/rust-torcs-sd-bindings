use bumpalo::Bump;

use torcs_sd_bindings::{
    c_api::{
        car::CarControl,
        robot::{CCarSettings, PitCmdCallbackResult},
    },
    robot::{Robot, RobotTypesModule, RobotTypesRace, RobotTypesTrack},
};

#[allow(dead_code)]
struct Tutorial1 {}

torcs_sd_bindings::robotmodule!(tutorial1: crate::Tutorial1);

impl Robot for Tutorial1 {
    type ModuleData<'module, RT: RobotTypesModule<'module> + 'module> = ();
    type SharedTrackData<
        'module: 'track,
        'track,
        RT: RobotTypesTrack<'module, 'track> + 'module + 'track,
    > = ();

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
    > = ();

    fn init_module<
        'module: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesModule<'module> + 'call + 'module,
    >(
        _types: &'call RT,
        builder: &mut torcs_sd_bindings::robot::RobotModuleBuilder,
        _arena: &'module Bump,
    ) -> Self::ModuleData<'module, RT> {
        builder
            .add_fixed_robot(String::from("toturial 1a"), String::from("Tutorial 1A"))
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
        _shared_track: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &mut Self::ModuleData<'module, RT>,
        _track: <RT as torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track>>::Track,
        _car_handle: &'call <RT as torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track>>::Car,
        _s: &'call <RT as torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track>>::TrackSituation,
        _arena: &'track Bump,
    ) -> (Self::TrackData<'module, 'track, RT>, Option<CCarSettings>) {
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
        _s: &'call RT::RaceSituation,
        _arena: &'track Bump,
    ) -> Self::RaceData<'module, 'track, 'race, RT> {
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
        _types: &RT,
        _race_data: &mut Self::RaceData<'module, 'track, 'race, RT>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race, RT>>,
        _track_data: &mut Self::TrackData<'module, 'track, RT>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track, RT>>,
        _module_data: &mut Self::ModuleData<'module, RT>,
        _car: &'call RT::PrivateCar,
        _s: &'call RT::RaceSituation,
    ) -> CarControl {
        let mut res = CarControl::default();
        res.brake_cmd = 1.0f32;
        res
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
