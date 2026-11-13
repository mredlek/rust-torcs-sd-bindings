use bumpalo::Bump;

use torcs_sd_bindings::{
    c_api::{
        car::CarControl,
        robot::{CCarSettings, PitCmdCallbackResult},
    },
    robot::{
        Robot, RobotArgsEndRace, RobotArgsNewRace, RobotArgsNewTrack, RobotArgsRace,
        RobotArgsShutdown, RobotTypesModule, RobotTypesRace, RobotTypesTrack,
    },
};

#[allow(dead_code)]
struct Tutorial1 {}

torcs_sd_bindings::robotmodule!(tutorial1: crate::Tutorial1);

impl Robot for Tutorial1 {
    type ModuleData<'module, RT: RobotTypesModule<'module> + 'static> = ();
    type SharedTrackData<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track> + 'static> =
        ();

    type TrackData<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track> + 'static> = ();

    type SharedRaceData<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    > = ();

    type RaceData<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    > = ();

    fn init_module<
        'module: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesModule<'module> + 'static,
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
        _args: RobotArgsNewTrack<'module, 'track, 'call, RT, Self>,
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
        _args: RobotArgsNewRace<'module, 'track, 'race, 'call, RT, Self>,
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
        _args: RobotArgsEndRace<'module, 'track, 'race, 'call, RT, Self>,
    ) {
    }

    fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _args: RobotArgsRace<'module, 'track, 'race, 'call, RT, Self>,
    ) -> CarControl {
        let mut res = CarControl::default();
        res.brake_cmd = 1.0f32;
        res
    }

    fn shutdown<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _args: RobotArgsShutdown<'module, 'track, 'race, 'call, RT, Self>,
    ) {
    }

    fn pit_cmd<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'module + 'track + 'race,
    >(
        _args: RobotArgsRace<'module, 'track, 'race, 'call, RT, Self>,
    ) -> ((), PitCmdCallbackResult) {
        ((), PitCmdCallbackResult::ReturnImmidiately)
    }
}
