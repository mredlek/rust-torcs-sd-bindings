use bumpalo::Bump;
mod recovery;
use torcs_sd_bindings::c_api::car::Car;
use torcs_sd_bindings::c_api::raceman::TrackSituation;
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
        if situation.current_time() > Time64::new::<second>(1.0)
            && (end_space < Length::new::<meter>(0.1)
                && car.speed().xy().speed() < Velocity::new::<meter_per_second>(0.3)
                || situation.current_time() > Time64::new::<second>(20.0))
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
    > = Tutorial2Race;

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
            .add_fixed_robot(String::from("toturial 2a"), String::from("Tutorial 2A"))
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
        s: &'call RT::RaceSituation,
        _arena: &'track Bump,
    ) -> Self::RaceData<'module, 'track, 'race, RT> {
        let mut racedata = Tutorial2Race {
            recovery: Recovery::new(),
            mistake: PractiseMistake { finished: false },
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
        if let Some(control) = race_data.mistake.drive(types, car, &situation) {
            race_data.recovery.reset(situation.current_time());
            println!("drive mistake");
            return control;
        }
        println!("drive recovery");
        race_data.recovery.drive(types, car, situation)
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
