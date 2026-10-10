use bumpalo::Bump;

use crate::robot::{CCar, CCarSettings, CSituation, CTrack, Robot};

struct Tutorial1 {}

crate::robotmodule!(tutorial1: crate::tutorial::Tutorial1);

impl Robot for Tutorial1 {
    type ModuleData<'module> = ();
    type SharedTrackData<'module: 'track, 'track> = ();

    type TrackData<'module: 'track, 'track> = ();

    type RaceData<'module: 'track, 'track: 'race, 'race> = ();

    type RobotInstanceData<'module: 'track, 'track: 'race, 'race> = ();

    fn init_module<'module>(
        builder: &mut crate::robot::RobotModuleBuilder,
        _arena: &'module Bump,
    ) -> Self::ModuleData<'module> {
        builder
            .add_fixed_robot(String::from("toturial 1a"), String::from("Tutorial 1A"))
            .expect("Create robot succeeded");
        ()
    }

    fn new_track<'module: 'track, 'track: 'this, 'this>(
        _track: CTrack<'track, 'this>,
        _carHandle: CCar<'module, 'this>,
        _s: CSituation<'module, 'track, 'this>,
        _ctx_module: &mut Self::ModuleData<'module>,
        _shared_track: &mut Option<&mut Self::SharedTrackData<'module, 'track>>,
        _arena: &'track Bump,
    ) -> (Self::TrackData<'module, 'track>, Option<CCarSettings>) {
        todo!()
    }

    fn new_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _this: &'this mut Self::TrackData<'module, 'track>,
        _car: &'this CCar<'module, 'this>,
        _s: &'this CSituation<'module, 'track, 'race>,
        _arena: &'race Bump,
    ) -> (
        Self::RaceData<'module, 'track, 'race>,
        Vec<Self::RobotInstanceData<'module, 'track, 'race>>,
    ) {
        todo!()
    }

    fn pause_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        _race: &mut Self::RaceData<'module, 'track, 'race>,
        _car: &'this CCar<'track, 'this>,
        _s: CSituation<'module, 'track, 'this>,
    ) {
        todo!()
    }

    fn resume_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        _race: &mut Self::RaceData<'module, 'track, 'race>,
        _car: &'this CCar<'track, 'this>,
        _s: &'this CSituation<'module, 'track, 'this>,
    ) {
        todo!()
    }

    fn end_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        _race: &mut Self::RaceData<'module, 'track, 'race>,
        _car: &'this CCar<'track, 'this>,
        _s: &'this CSituation<'module, 'track, 'this>,
    ) {
        todo!()
    }

    fn drive<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        _race: &mut Self::RaceData<'module, 'track, 'race>,
        _car: &'this CCar<'track, 'this>,
        _s: &'this CSituation<'module, 'track, 'this>,
    ) {
        todo!()
    }

    fn shutdown<'module: 'track, 'track: 'race, 'race>(
        _race: Option<Self::RaceData<'module, 'track, 'race>>,
        _instance: Option<Self::RobotInstanceData<'module, 'track, 'race>>,
        _track: Option<Self::TrackData<'module, 'track>>,
        _module: Self::ModuleData<'module>,
    ) {
        todo!()
    }

    fn pit_cmd<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        _this: &'this mut Self::RobotInstanceData<'module, 'track, 'race>,
        _race: &'this mut Self::RaceData<'module, 'track, 'race>,
        _car: &'this CCar<'track, 'this>,
        _s: &'this CSituation<'module, 'track, 'this>,
    ) {
        todo!()
    }
}
