use bumpalo::Bump;
mod speed;
mod steering;
use torcs_sd_bindings::c_api::car::Car;
use torcs_sd_bindings::c_api::raceman::TrackSituation;
use torcs_sd_bindings::c_api::track::Track;
use torcs_sd_bindings::prelude::*;

use torcs_sd_bindings::robot::{
    RobotArgsEndRace, RobotArgsNewRace, RobotArgsNewTrack, RobotArgsRace, RobotArgsShutdown,
    RobotTypesModule, RobotTypesRace, RobotTypesTrack,
};
use torcs_sd_bindings::{
    c_api::{
        car::CarControl,
        robot::{CCarSettings, PitCmdCallbackResult},
    },
    robot::Robot,
};
use uom::si::f32::Velocity;

pub use crate::speed::Speed;
pub use tutorial3::Recovery;

#[allow(dead_code)]
struct Tutorial4 {}

#[derive(Default)]
pub struct Tutorial4Module {
    steering_consts: crate::steering::Consts,
    speed_consts: crate::speed::Consts,
}

#[derive(Debug, Default)]
struct Tutorial4Race {
    recovery: Recovery,
    speed: speed::Speed,
}

torcs_sd_bindings::robotmodule!(tutorial4: crate::Tutorial4);

impl Robot for Tutorial4 {
    type ModuleData<'module, RT: RobotTypesModule<'module> + 'static> = Tutorial4Module;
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
    > = Tutorial4Race;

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
            .add_fixed_robot(String::from("tutorial 4a"), String::from("Tutorial 4A"))
            .expect("Create robot succeeded");
        Tutorial4Module::default()
    }

    fn new_track<
        'module: 'track,
        'track: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesTrack<'module, 'track> + 'static,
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
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'static,
    >(
        args: RobotArgsNewRace<'module, 'track, 'race, 'call, RT, Self>,
        _arena: &'track Bump,
    ) -> Self::RaceData<'module, 'track, 'race, RT> {
        let mut racedata = Tutorial4Race::default();
        racedata.recovery.reset(args.s.current_time());
        racedata.speed.configure(args.track, args.car);
        racedata
    }

    fn end_race<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'static,
    >(
        _args: RobotArgsEndRace<'module, 'track, 'race, 'call, RT, Self>,
    ) {
    }

    fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'static,
    >(
        args: RobotArgsRace<'module, 'track, 'race, 'call, RT, Self>,
    ) -> CarControl {
        if let Some(control) = args
            .race_data
            .recovery
            .drive_if_needed(args.types, args.car, &args.s)
        {
            args.race_data
                .speed
                .resume_after_recovery(args.s.current_time());
            return control;
        }
        args.race_data.speed.drive::<RT>(
            args.car,
            args.track,
            RT::as_tracksituation(&args.s),
            &args.module_data,
        )
    }

    fn shutdown<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    >(
        _args: RobotArgsShutdown<'module, 'track, 'race, 'call, RT, Self>,
    ) {
    }

    fn pit_cmd<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: torcs_sd_bindings::robot::RobotTypesRace<'module, 'track, 'race> + 'static,
    >(
        _args: RobotArgsRace<'module, 'track, 'race, 'call, RT, Self>,
    ) -> ((), PitCmdCallbackResult) {
        ((), PitCmdCallbackResult::ReturnImmidiately)
    }
}
