use bumpalo::Bump;
mod recovery;
use torcs_sd_bindings::c_api::car::Car;
use torcs_sd_bindings::c_api::raceman::TrackSituation;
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

use crate::recovery::Recovery;

#[allow(dead_code)]
struct Tutorial2 {}

struct Tutorial2Race {
    recovery: recovery::Recovery,
    mistake: PractiseMistake,
}

torcs_sd_bindings::robotmodule!(tutorial2: crate::Tutorial2);

static START_WITH_MISTAKE: bool = true;
static REVERSE_INTO_BARRIER: bool = false;
static BARRIER_ON_LEFT: bool = true;

struct PractiseMistake {
    finished: bool,
}

impl PractiseMistake {
    fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'this,
        'this,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        &mut self,
        types: &'this RT,
        car: &'this RT::PrivateCar,
        situation: &'this RT::RaceSituation,
    ) -> Option<CarControl> {
        if self.finished {
            return None;
        }
        let clearance = recovery::BarrierClearance::measure_clearance(types, car);
        let end_space = if REVERSE_INTO_BARRIER {
            clearance.rear()
        } else {
            clearance.front()
        };
        if situation.current_time() > Time::new::<second>(1.0f64)
            && (end_space < Length::new::<meter>(0.1)
                && car.speed().xy().speed() < Velocity::new::<meter_per_second>(0.3)
                || situation.current_time() > Time::new::<second>(20.0f64))
        {
            self.finished = true;
            return None;
        }
        Some(recovery::Recovery::move_slowly::<
            'module,
            'track,
            'race,
            'this,
            RT,
        >(
            car,
            if REVERSE_INTO_BARRIER { -1 } else { 1 },
            if BARRIER_ON_LEFT { 0.65 } else { -0.65 },
        ))
    }
}

impl Robot for Tutorial2 {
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
    > = Tutorial2Race;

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
            .add_fixed_robot(String::from("toturial 2a"), String::from("Tutorial 2A"))
            .expect("Create robot succeeded");
        ()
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
        let mut racedata = Tutorial2Race {
            recovery: Recovery::new(),
            mistake: PractiseMistake { finished: false },
        };
        racedata.recovery.reset(args.s.current_time());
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
        if let Some(control) = args.race_data.mistake.drive(args.types, args.car, &args.s) {
            args.race_data.recovery.reset(args.s.current_time());
            println!("drive mistake");
            return control;
        }
        println!("drive recovery");
        args.race_data.recovery.drive(args.types, args.car, args.s)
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
