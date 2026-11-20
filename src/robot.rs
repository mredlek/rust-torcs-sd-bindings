use std::collections::HashMap;
use std::mem::MaybeUninit;
use std::os::raw::{c_int, c_void};
use std::sync::Mutex;

use bumpalo::Bump;

use crate::c_api::car::{CCar, Car, CarControl, CarWithPrivate};
use crate::c_api::raceman::{CSituation, RaceSituation, TrackSituation};
use crate::c_api::robot::{CCarSettings, PitCmdCallbackResult};
use crate::c_api::string::IntoTorcsOwned;
use crate::c_api::track::{CTrack, Track};
use crate::BackingField;

pub struct RobotModuleBuilder {
    fixed_drivers: Vec<RobotModuleDriverBuilder>,
    free_driver: Option<RobotModuleDriverBuilder>,
}

impl RobotModuleBuilder {
    pub fn into_modinfo<'module>(
        self,
        fct_init: crate::ffi::tfModPrivInit,
    ) -> Box<[crate::ffi::tModInfo]> {
        let mut result: Vec<crate::ffi::tModInfo> = self
            .fixed_drivers
            .into_iter()
            .enumerate()
            .map(|(index, driver)| driver.into_modinfo(index as i32, fct_init))
            .collect();
        result.resize_with(crate::ffi::MAX_MOD_ITF as usize, || unsafe {
            std::mem::zeroed::<crate::ffi::ModInfo>()
        });
        #[cfg(feature = "speeddreams")]
        if self.free_driver.is_some() {
            result.resize_with(crate::ffi::MAX_MOD_ITF as usize, || None);
            result.push(self.free_driver.into_modinfo(arena, fctInit));
        }
        result.into_boxed_slice()
    }
}

impl RobotModuleDriverBuilder {
    fn into_modinfo<'module>(
        self,
        index: i32,
        fct_init: crate::ffi::tfModPrivInit,
    ) -> crate::ffi::tModInfo {
        crate::ffi::tModInfo {
            name: self.name.into_torcs_owned(),
            desc: self.desc.into_torcs_owned(),
            fctInit: fct_init,
            gfId: crate::ffi::ROB_IDENT,
            index: index,
            prio: 0,
            magic: 0,
        }
    }
}

#[allow(private_bounds)] // RobotModuleInstanceData needs be accessable by the macro.
impl<Rob: Robot> RobotModuleInstanceData<'static, 'static, 'static, Rob> {
    pub fn new(fct_init: crate::ffi::tfModPrivInit) -> (Box<[crate::ffi::tModInfo]>, Self) {
        let mut builder = RobotModuleBuilder::new();
        let mut result = RobotModuleInstanceData {
            module_arena: Bump::new(),
            track_arena: Bump::new(),
            race_arena: Bump::new(),
            module_data: MaybeUninit::uninit(),
            shared_track_data: None,
            track_data: HashMap::new(),
            track: None,
            shared_race_data: None,
            race_data: HashMap::new(),
        };
        let ctypes = RobotTypesCapi;
        result.module_data.write(<Rob as Robot>::init_module(
            &ctypes,
            &mut builder,
            result.module_arena(),
        ));
        let modinfos = builder.into_modinfo(fct_init);
        (modinfos, result)
    }

    pub fn new_track_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        track: *mut crate::ffi::tTrack,
        car_handle: *mut c_void,
        my_car_settings: *mut *mut c_void,
        s: *mut crate::ffi::tSituation,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_module() };
        instance.new_track(
            index,
            track,
            car_handle as *mut crate::ffi::tCarElt,
            my_car_settings,
            s,
        );
    }
    pub fn new_race_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *mut crate::ffi::tSituation,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_track() };
        instance.new_race(index, car as *mut crate::ffi::tCarElt, s);
    }
    pub fn end_race_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *mut crate::ffi::tSituation,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_race() };
        instance.end_race(index, car, s);
    }
    pub fn drive_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *mut crate::ffi::tSituation,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_race() };
        instance.drive(index, car, s);
    }
    pub fn shutdown_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_race() };
        instance.shutdown(index);
    }
    pub fn pit_cmd_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *mut crate::ffi::tSituation,
    ) -> i32 {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_race() };
        instance.pit_cmd(index, car, s)
    }

    unsafe fn to_module<'module>(
        &mut self,
    ) -> &mut RobotModuleInstanceData<'module, 'module, 'module, Rob> {
        self.clear_track();
        unsafe { std::mem::transmute(self) }
    }
    unsafe fn to_track<'module: 'track, 'track>(
        &mut self,
    ) -> &mut RobotModuleInstanceData<'module, 'track, 'track, Rob> {
        self.clear_race();
        unsafe { std::mem::transmute(self) }
    }
    unsafe fn to_race<'module: 'track, 'track: 'race, 'race>(
        &mut self,
    ) -> &mut RobotModuleInstanceData<'module, 'track, 'race, Rob> {
        unsafe { std::mem::transmute(self) }
    }
}

#[allow(private_bounds)] // RobotModuleInstanceData needs be accessable by the macro.
impl<'module: 'track, 'track: 'race, 'race, Rob: Robot>
    RobotModuleInstanceData<'module, 'track, 'race, Rob>
{
    fn module_arena(&self) -> &'module Bump {
        unsafe { std::mem::transmute(&self.module_arena) }
    }

    fn track_arena(&self) -> &'module Bump {
        unsafe { std::mem::transmute(&self.track_arena) }
    }

    fn race_arena(&self) -> &'module Bump {
        unsafe { std::mem::transmute(&self.race_arena) }
    }

    fn clear_race(&mut self) {
        // This is unsafe because of the transmute on the owned object
        #[allow(unused_unsafe)]
        unsafe {
            self.race_arena.reset();
        }
        self.shared_race_data = None;
        self.race_data.clear();
    }
    fn clear_track(&mut self) {
        self.clear_race();
        #[allow(unused_unsafe)]
        unsafe {
            self.track_arena.reset();
        }
        self.track_data.clear();
        self.shared_track_data = None;
    }

    fn new_track<'this>(
        &mut self,
        index: c_int,
        track: *const crate::ffi::tTrack,
        car_handle: *const crate::ffi::tCarElt,
        my_car_settings: *mut *mut c_void,
        s: *const crate::ffi::tSituation,
    ) where
        'this: 'race,
    {
        let track_arena = self.track_arena();
        let ctypes = RobotTypesCapi;
        self.track = Some(unsafe { CTrack::from_ptr(track) });
        let (track, carsettings) = <Rob as Robot>::new_track::<'_, '_, '_, RobotTypesCapi>(
            RobotArgsNewTrack {
                types: &ctypes,
                shared_track: &mut self.shared_track_data,
                module_data: unsafe { self.module_data.assume_init_mut() },
                track: &self.track.as_ref().expect("Track filled above"),
                car_handle: &unsafe { CCar::from_ptr(car_handle) },
                s: &unsafe { CSituation::from_ptr(s) },
            },
            track_arena,
        );
        unsafe {
            std::ptr::write(
                my_car_settings,
                carsettings
                    .map(|settings| settings.as_mut_ptr() as *mut _)
                    .unwrap_or(std::ptr::null_mut()),
            );
        }
        self.track_data.insert(index, track);
    }
    fn new_race<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        let race_arena = self.race_arena();
        let track_data = self
            .track_data
            .get_mut(&index)
            .expect("new_track not called before race");
        let ctypes = RobotTypesCapi;
        let race_data = <Rob as Robot>::new_race(
            RobotArgsNewRace {
                types: &ctypes,
                shared_race: &mut self.shared_race_data,
                track_data,
                shared_track_data: &mut self.shared_track_data,
                module_data: unsafe { self.module_data.assume_init_mut() },
                track: &self.track.as_ref().expect("After new_track"),
                car: &unsafe { CCar::from_ptr(car) },
                s: &unsafe { CSituation::from_ptr(s) },
            },
            race_arena,
        );
        self.race_data.insert(index, race_data);
    }
    fn end_race<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        let race_data = self
            .race_data
            .remove(&index)
            .expect("end_race after new_race");
        let track_data = self
            .track_data
            .get_mut(&index)
            .expect("new_track not called before race");
        let ctypes = RobotTypesCapi;
        <Rob as Robot>::end_race(RobotArgsEndRace {
            types: &ctypes,
            race_data,
            shared_race_data: &mut self.shared_race_data,
            track_data,
            shared_track_data: &mut self.shared_track_data,
            module_data: unsafe { self.module_data.assume_init_mut() },
            track: &self.track.as_ref().expect("After new_track"),
            car: &unsafe { CCar::from_ptr(car) },
            s: &unsafe { CSituation::from_ptr(s) },
        });
    }
    fn drive<'this>(
        &'this mut self,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        let race_data = self
            .race_data
            .get_mut(&index)
            .expect("drive after new_race");
        let track_data = self
            .track_data
            .get_mut(&index)
            .expect("drive after new_track");
        let ctypes = RobotTypesCapi;
        let drivecmd = <Rob as Robot>::drive(RobotArgsRace {
            types: &ctypes,
            race_data,
            shared_race_data: &mut self.shared_race_data,
            track_data,
            shared_track_data: &mut self.shared_track_data,
            module_data: unsafe { self.module_data.assume_init_mut() },
            track: &self.track.as_ref().expect("After new_track"),
            car: &unsafe { CCar::from_ptr(car) },
            s: &unsafe { CSituation::from_ptr(s) },
        });
        unsafe { &mut *car }.ctrl = drivecmd.into();
    }
    fn shutdown<'this>(&'this mut self, index: c_int) {
        let race_data = self.race_data.remove(&index);
        let track_data = self.track_data.remove(&index);
        let types = RobotTypesCapi;
        self.track = None;
        <Rob as Robot>::shutdown(RobotArgsShutdown {
            types: &types,
            race_data,
            shared_race_data: &mut self.shared_race_data,
            track_data,
            shared_track_data: &mut self.shared_track_data,
            module: unsafe { self.module_data.assume_init_mut() },
        });
    }
    fn pit_cmd<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) -> i32 {
        let race_data = self
            .race_data
            .get_mut(&index)
            .expect("drive after new_race");
        let track_data = self
            .track_data
            .get_mut(&index)
            .expect("drive after new_track");
        let ctypes = RobotTypesCapi;
        let (_, callback_result) = <Rob as Robot>::pit_cmd(RobotArgsRace {
            types: &ctypes,
            race_data,
            shared_race_data: &mut self.shared_race_data,
            track_data,
            shared_track_data: &mut self.shared_track_data,
            module_data: unsafe { self.module_data.assume_init_mut() },
            track: &self.track.as_ref().expect("After new_track"),
            car: &unsafe { CCar::from_ptr(car) },
            s: &unsafe { CSituation::from_ptr(s) },
        });
        callback_result.into_torcs_pitcmd_result()
    }
}

#[allow(private_bounds)] // RobotModuleInstanceData needs be accessable by the macro.
pub struct RobotModuleInstanceData<'module: 'track, 'track: 'race, 'race, Rob: Robot> {
    module_arena: Bump,
    track_arena: Bump,
    race_arena: Bump,
    module_data: MaybeUninit<<Rob as Robot>::ModuleData<'module, RobotTypesCapi>>,
    shared_track_data: Option<<Rob as Robot>::SharedTrackData<'module, 'track, RobotTypesCapi>>,
    track_data: HashMap<c_int, <Rob as Robot>::TrackData<'module, 'track, RobotTypesCapi>>,
    shared_race_data:
        Option<<Rob as Robot>::SharedRaceData<'module, 'track, 'race, RobotTypesCapi>>,
    track: Option<CTrack<'track>>,
    race_data: HashMap<c_int, <Rob as Robot>::RaceData<'module, 'track, 'race, RobotTypesCapi>>,
}

pub struct RobotModuleDriverBuilder {
    name: String,
    desc: String,
}

impl RobotModuleBuilder {
    pub fn new() -> Self {
        RobotModuleBuilder {
            fixed_drivers: Vec::new(),
            free_driver: None,
        }
    }
    pub fn add_fixed_robot(&mut self, name: String, desc: String) -> anyhow::Result<&mut Self> {
        if self.fixed_drivers.len() > crate::ffi::MAX_MOD_ITF as usize {
            anyhow::bail!("Too many fixed drivers");
        }
        self.fixed_drivers
            .push(RobotModuleDriverBuilder { name, desc });
        Ok(self)
    }

    pub fn add_free_driver(&mut self, name: String, desc: String) -> anyhow::Result<&mut Self> {
        if self.free_driver.is_some() {
            anyhow::bail!("Only one free driver can be used");
        }
        self.free_driver = Some(RobotModuleDriverBuilder { name, desc });

        Ok(self)
    }
}

pub trait RobotTypesModule<'module> {}

pub trait RobotTypesTrack<'module: 'track, 'track>: RobotTypesModule<'module> {
    type Track: Track<'track> + 'track;
    type Car: Car<'track, Track = Self::Track>;
    type PrivateCar: CarWithPrivate<'track, Track = Self::Track>;
    type TrackSituation: TrackSituation<'module, 'track, Self>;
}

pub trait RobotTypesRace<'module: 'track, 'track: 'race, 'race>:
    RobotTypesTrack<'module, 'track>
{
    type RaceSituation: RaceSituation<'module, 'track, 'race, Self>;
    fn as_tracksituation<'this>(
        s: &'this Self::RaceSituation,
    ) -> &'this <Self as RobotTypesTrack<'module, 'track>>::TrackSituation;
}

pub(crate) struct RobotTypesCapi;

impl<'module> RobotTypesModule<'module> for RobotTypesCapi {}
impl<'module: 'track, 'track> RobotTypesTrack<'module, 'track> for RobotTypesCapi {
    type Track = CTrack<'track>;
    type Car = CCar<'track>;
    type PrivateCar = CCar<'track>;
    type TrackSituation = CSituation<'track>;
}
impl<'module: 'track, 'track: 'race, 'race> RobotTypesRace<'module, 'track, 'race>
    for RobotTypesCapi
{
    type RaceSituation = CSituation<'track>;
    fn as_tracksituation<'this>(
        s: &'this Self::RaceSituation,
    ) -> &'this <Self as RobotTypesTrack<'module, 'track>>::TrackSituation {
        s
    }
}

pub struct RobotArgsNewTrack<
    'module: 'track,
    'track: 'call,
    'call,
    RT: RobotTypesTrack<'module, 'track> + 'static,
    Rob: Robot + ?Sized,
> {
    pub types: &'call RT,
    pub shared_track: &'call mut Option<<Rob as Robot>::SharedTrackData<'module, 'track, RT>>,
    pub module_data: &'call mut <Rob as Robot>::ModuleData<'module, RT>,
    pub track: &'call <RT as RobotTypesTrack<'module, 'track>>::Track,
    pub car_handle: &'call <RT as RobotTypesTrack<'module, 'track>>::Car,
    pub s: &'call <RT as RobotTypesTrack<'module, 'track>>::TrackSituation,
}
pub struct RobotArgsNewRace<
    'module: 'track,
    'track: 'race,
    'race: 'call,
    'call,
    RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    Rob: Robot + ?Sized,
> {
    pub types: &'call RT,
    pub shared_race: &'call mut Option<<Rob as Robot>::SharedRaceData<'module, 'track, 'race, RT>>,
    pub track_data: &'call mut <Rob as Robot>::TrackData<'module, 'track, RT>,
    pub shared_track_data: &'call mut Option<<Rob as Robot>::SharedTrackData<'module, 'track, RT>>,
    pub module_data: &'call mut <Rob as Robot>::ModuleData<'module, RT>,
    pub track: &'call <RT as RobotTypesTrack<'module, 'track>>::Track,
    pub car: &'call RT::PrivateCar,
    pub s: &'call RT::RaceSituation,
}

pub struct RobotArgsShutdown<
    'module: 'track,
    'track: 'race,
    'race: 'call,
    'call,
    RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    Rob: Robot + ?Sized,
> {
    pub types: &'call RT,
    pub race_data: Option<<Rob as Robot>::RaceData<'module, 'track, 'race, RT>>,
    pub shared_race_data:
        &'call mut Option<<Rob as Robot>::SharedRaceData<'module, 'track, 'race, RT>>,
    pub track_data: Option<<Rob as Robot>::TrackData<'module, 'track, RT>>,
    pub shared_track_data: &'call mut Option<<Rob as Robot>::SharedTrackData<'module, 'track, RT>>,
    pub module: &'call mut <Rob as Robot>::ModuleData<'module, RT>,
}

pub struct RobotArgsRace<
    'module: 'track,
    'track: 'race,
    'race: 'call,
    'call,
    RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    Rob: Robot + ?Sized,
> {
    pub types: &'call RT,
    pub race_data: &'call mut <Rob as Robot>::RaceData<'module, 'track, 'race, RT>,
    pub shared_race_data:
        &'call mut Option<<Rob as Robot>::SharedRaceData<'module, 'track, 'race, RT>>,
    pub track_data: &'call mut <Rob as Robot>::TrackData<'module, 'track, RT>,
    pub shared_track_data: &'call mut Option<<Rob as Robot>::SharedTrackData<'module, 'track, RT>>,
    pub module_data: &'call mut <Rob as Robot>::ModuleData<'module, RT>,
    pub track: &'call <RT as RobotTypesTrack<'module, 'track>>::Track,
    pub car: &'call RT::PrivateCar,
    pub s: &'call RT::RaceSituation,
}
pub struct RobotArgsEndRace<
    'module: 'track,
    'track: 'race,
    'race: 'call,
    'call,
    RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    Rob: Robot + ?Sized,
> {
    pub types: &'call RT,
    pub race_data: <Rob as Robot>::RaceData<'module, 'track, 'race, RT>,
    pub shared_race_data:
        &'call mut Option<<Rob as Robot>::SharedRaceData<'module, 'track, 'race, RT>>,
    pub track_data: &'call mut <Rob as Robot>::TrackData<'module, 'track, RT>,
    pub shared_track_data: &'call mut Option<<Rob as Robot>::SharedTrackData<'module, 'track, RT>>,
    pub module_data: &'call mut <Rob as Robot>::ModuleData<'module, RT>,
    pub track: &'call <RT as RobotTypesTrack<'module, 'track>>::Track,
    pub car: &'call RT::PrivateCar,
    pub s: &'call RT::RaceSituation,
}

pub trait Robot {
    type ModuleData<'module, RT: RobotTypesModule<'module> + 'static>;
    type SharedTrackData<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track> + 'static>;
    type TrackData<'module: 'track, 'track, RT: RobotTypesTrack<'module, 'track> + 'static>;
    type SharedRaceData<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    >;
    type RaceData<
        'module: 'track,
        'track: 'race,
        'race,
        RT: RobotTypesRace<'module, 'track, 'race> + 'static,
    >;

    fn init_module<'module: 'call, 'call, RT: RobotTypesModule<'module> + 'call>(
        _types: &'call RT,
        builder: &mut RobotModuleBuilder,
        arena: &'module Bump,
    ) -> Self::ModuleData<'module, RT>;
    fn new_track<'module: 'track, 'track: 'call, 'call, RT: RobotTypesTrack<'module, 'track>>(
        args: RobotArgsNewTrack<'module, 'track, 'call, RT, Self>,
        arena: &'track Bump,
    ) -> (Self::TrackData<'module, 'track, RT>, Option<CCarSettings>);
    fn new_race<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        args: RobotArgsNewRace<'module, 'track, 'race, 'call, RT, Self>,
        arena: &'track Bump,
    ) -> Self::RaceData<'module, 'track, 'race, RT>;
    fn end_race<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        args: RobotArgsEndRace<'module, 'track, 'race, 'call, RT, Self>,
    );
    fn drive<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        args: RobotArgsRace<'module, 'track, 'race, 'call, RT, Self>,
    ) -> CarControl;
    fn shutdown<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        args: RobotArgsShutdown<'module, 'track, 'race, 'call, RT, Self>,
    );
    fn pit_cmd<
        'module: 'track,
        'track: 'race,
        'race: 'call,
        'call,
        RT: RobotTypesRace<'module, 'track, 'race>,
    >(
        args: RobotArgsRace<'module, 'track, 'race, 'call, RT, Self>,
    ) -> ((), PitCmdCallbackResult);
}

#[macro_export]
macro_rules! robotmodule {
    ( $name:ident :  $robot_trait:ty ) => {
        mod module_macros {
            mod $name {
                type InstanceData =
                    $crate::robot::RobotModuleInstanceData<'static, 'static, 'static, $robot_trait>;
                static INSTANCE: std::sync::Mutex<Option<InstanceData>> =
                    std::sync::Mutex::new(None);
                #[unsafe(no_mangle)]
                pub fn $name(mod_info: *mut $crate::ffi::tModInfo) -> i32 {
                    let mut instance = INSTANCE.try_lock().expect("no parallel module init");
                    let (mut modinfos, instancedata) = InstanceData::new(Some(create_fct_init));
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            modinfos.as_mut_ptr(),
                            mod_info,
                            modinfos.len(),
                        )
                    };
                    *instance = Some(instancedata);
                    0
                }
                unsafe extern "C" fn create_fct_init(
                    _index: std::ffi::c_int,
                    itf: *mut std::ffi::c_void,
                ) -> i32 {
                    let itf: *mut $crate::ffi::tRobotItf = itf as *mut $crate::ffi::tRobotItf;
                    let itf = &mut *itf;
                    itf.rbNewTrack = Some(new_track);
                    itf.rbNewRace = Some(new_race);
                    //itf.rbPauseRace = Some(pause_race);
                    //itf.rbResumeRace = Some(resume_race);
                    itf.rbEndRace = Some(end_race);
                    itf.rbDrive = Some(drive);
                    itf.rbPitCmd = Some(pit_cmd);
                    itf.rbShutdown = Some(shutdown);
                    0
                }

                unsafe extern "C" fn new_track(
                    index: std::ffi::c_int,
                    track: *mut $crate::ffi::tTrack,
                    car_handle: *mut std::ffi::c_void,
                    my_car_settings: *mut *mut std::ffi::c_void,
                    s: *mut $crate::ffi::tSituation,
                ) {
                    $crate::robot::RobotModuleInstanceData::new_track_static(
                        &INSTANCE,
                        index,
                        track,
                        car_handle,
                        my_car_settings,
                        s,
                    );
                }
                unsafe extern "C" fn new_race(
                    index: std::ffi::c_int,
                    car: *mut $crate::ffi::tCarElt,
                    s: *mut $crate::ffi::tSituation,
                ) {
                    $crate::robot::RobotModuleInstanceData::new_race_static(
                        &INSTANCE, index, car, s,
                    );
                }
                unsafe extern "C" fn end_race(
                    index: std::ffi::c_int,
                    car: *mut $crate::ffi::tCarElt,
                    s: *mut $crate::ffi::tSituation,
                ) {
                    $crate::robot::RobotModuleInstanceData::end_race_static(
                        &INSTANCE, index, car, s,
                    );
                }
                unsafe extern "C" fn drive(
                    index: std::ffi::c_int,
                    car: *mut $crate::ffi::tCarElt,
                    s: *mut $crate::ffi::tSituation,
                ) {
                    $crate::robot::RobotModuleInstanceData::drive_static(&INSTANCE, index, car, s);
                }
                unsafe extern "C" fn shutdown(index: std::ffi::c_int) {
                    $crate::robot::RobotModuleInstanceData::shutdown_static(&INSTANCE, index);
                }
                unsafe extern "C" fn pit_cmd(
                    index: std::ffi::c_int,
                    car: *mut $crate::ffi::tCarElt,
                    s: *mut $crate::ffi::tSituation,
                ) -> i32 {
                    $crate::robot::RobotModuleInstanceData::pit_cmd_static(&INSTANCE, index, car, s)
                        as i32
                }
            }
        }
    };
}
