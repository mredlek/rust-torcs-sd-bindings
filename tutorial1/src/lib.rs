use bumpalo::Bump;

use torcs_sd_bindings::{
    c_api::car::{CCar, CarControl},
    c_api::robot::{CCarSettings, CSituation, CTrack, PitCmdCallbackResult},
    robot::Robot,
};

#[allow(dead_code)]
struct Tutorial1 {}

torcs_sd_bindings::robotmodule!(tutorial1: crate::Tutorial1);

impl Robot for Tutorial1 {
    type ModuleData<'module> = ();
    type SharedTrackData<'module: 'track, 'track> = ();

    type TrackData<'module: 'track, 'track> = ();

    type SharedRaceData<'module: 'track, 'track: 'race, 'race> = ();

    type RaceData<'module: 'track, 'track: 'race, 'race> = ();

    fn init_module<'module>(
        builder: &mut torcs_sd_bindings::robot::RobotModuleBuilder,
        _arena: &'module Bump,
    ) -> Self::ModuleData<'module> {
        builder
            .add_fixed_robot(String::from("toturial 1a"), String::from("Tutorial 1A"))
            .expect("Create robot succeeded");
        ()
    }

    fn new_track<'module: 'track, 'track: 'this, 'this>(
        _shared_track: &mut Option<Self::SharedTrackData<'module, 'track>>,
        _module_data: &mut Self::ModuleData<'module>,
        _track: CTrack<'track, 'this>,
        _car_handle: CCar<'module, 'this>,
        _s: CSituation<'module, 'track, 'this>,
        _arena: &'track Bump,
    ) -> (Self::TrackData<'module, 'track>, Option<CCarSettings>) {
        ((), None)
    }

    fn new_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _shared_race: &mut Option<Self::SharedRaceData<'module, 'track, 'race>>,
        _track_data: &'this mut Self::TrackData<'module, 'track>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track>>,
        _module_data: &mut Self::ModuleData<'module>,
        _car: CCar<'module, 'this>,
        _s: CSituation<'module, 'track, 'race>,
        _arena: &'track Bump,
    ) -> Self::RaceData<'module, 'track, 'race> {
    }

    fn end_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _race_data: Self::RaceData<'module, 'track, 'race>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race>>,
        _track_data: &mut Self::TrackData<'module, 'track>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track>>,
        _module_data: &mut Self::ModuleData<'module>,
        _car: CCar<'track, 'this>,
        _s: CSituation<'module, 'track, 'this>,
    ) {
    }

    fn drive<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _race_data: &mut Self::RaceData<'module, 'track, 'race>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race>>,
        _track_data: &mut Self::TrackData<'module, 'track>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track>>,
        _module_data: &mut Self::ModuleData<'module>,
        _car: CCar<'track, 'this>,
        _s: CSituation<'module, 'track, 'this>,
    ) -> CarControl {
        let mut res = CarControl::default();
        res.brake_cmd = 1.0f32;
        res
    }

    fn shutdown<'module: 'track, 'track: 'race, 'race>(
        _race_data: Option<Self::RaceData<'module, 'track, 'race>>,
        _shared_race_data: &mut Option<Self::SharedRaceData<'module, 'track, 'race>>,
        _track_data: Option<Self::TrackData<'module, 'track>>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track>>,
        _module: &mut Self::ModuleData<'module>,
    ) {
    }

    fn pit_cmd<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _race_data: &'this mut Self::RaceData<'module, 'track, 'race>,
        _shared_race_data: &'this mut Option<Self::SharedRaceData<'module, 'track, 'race>>,
        _track_data: &mut Self::TrackData<'module, 'track>,
        _shared_track_data: &mut Option<Self::SharedTrackData<'module, 'track>>,
        _module_data: &mut Self::ModuleData<'module>,
        _car: CCar<'track, 'this>,
        _s: CSituation<'module, 'track, 'this>,
    ) -> ((), PitCmdCallbackResult) {
        ((), PitCmdCallbackResult::ReturnImmidiately)
    }
}
