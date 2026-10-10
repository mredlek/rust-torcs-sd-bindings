use std::collections::HashMap;
use std::mem::MaybeUninit;
use std::os::raw::{c_int, c_void};
use std::sync::Mutex;
use std::{alloc::Layout, borrow::Cow, cell::RefCell, marker::PhantomData};

use bumpalo::Bump;
use encoding_rs::Encoding;

pub struct RobotModuleBuilder {
    fixed_drivers: Vec<RobotModuleDriverBuilder>,
    free_driver: Option<RobotModuleDriverBuilder>,
}

trait BumpExt {
    fn allocate_cstring(&self, input: String, encoding: &'static Encoding) -> *mut i8;
}

impl BumpExt for Bump {
    fn allocate_cstring(&self, input: String, encoding: &'static Encoding) -> *mut i8 {
        let bytes = encoding.encode(input.as_str()).0;
        let bytes = bytes.as_ref();
        let layout = Layout::array::<u8>(bytes.len() + 1).expect("u8 has a valid layout");
        let dst = self.alloc_layout(layout);

        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.as_ptr(), bytes.len());
            std::ptr::write(dst.as_ptr().offset(bytes.len() as isize), 0u8);
        }
        dst.as_ptr() as *mut i8
    }
}

impl RobotModuleBuilder {
    pub fn into_modinfo<'module>(
        self,
        arena: &'module bumpalo::Bump,
        fctInit: crate::ffi::tfModPrivInit,
    ) -> Box<[crate::ffi::tModInfo]> {
        let mut result: Vec<crate::ffi::tModInfo> = self
            .fixed_drivers
            .into_iter()
            .enumerate()
            .map(|(index, driver)| driver.into_modinfo(index as i32, arena, fctInit))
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
        arena: &'module bumpalo::Bump,
        fct_init: crate::ffi::tfModPrivInit,
    ) -> crate::ffi::tModInfo {
        static ENCODING: &'static encoding_rs::Encoding = encoding_rs::UTF_8;
        crate::ffi::tModInfo {
            name: arena.allocate_cstring(self.name, ENCODING),
            desc: arena.allocate_cstring(self.desc, ENCODING),
            fctInit: fct_init,
            gfId: crate::ffi::ROB_IDENT,
            index,
            prio: 0,
            magic: 0,
        }
    }
}

struct RobotModule<Rob: Robot>(PhantomData<Rob>);

/*impl<Rob: Robot + 'static> crate::module::SelfRefArena for RobotModule<Rob> {
    type InitArgs<'module: 'this, 'this> = (
        &'this mut *mut crate::ffi::ModInfo,
        crate::ffi::tfModPrivInit,
    );
    type Instance<'module> = RobotModuleInstanceData<'module, 'module, 'module, Rob>;

    fn init<'module: 'this, 'this>(
        arena: &'module Bump,
        init_args: (
            &'this mut *mut crate::ffi::ModInfo,
            crate::ffi::tfModPrivInit,
        ),
    ) -> bumpalo::boxed::Box<'module, RobotModuleInstanceData<'module, 'module, 'module, Rob>> {
        let mut builder = RobotModuleBuilder {
            fixed_drivers: Vec::new(),
            free_driver: None,
        };
        let module_data = <Rob as Robot>::init_module(&mut builder);
        let number_of_instances = builder.fixed_drivers.len()
            + builder
                .free_driver
                .as_ref()
                .and_then(|_| Some(1usize))
                .unwrap_or(0usize);
        let mut array = Vec::with_capacity(number_of_instances);
        for robot in builder.fixed_drivers.into_iter() {
            array.push(robot.into_modinfo(&arena, init_args.1.clone(), array.len() as i32));
        }
        if let Some(robot) = builder.free_driver {
            array.push(robot.into_modinfo(&arena, init_args.1.clone(), array.len() as i32));
        }
        *(init_args.0) = Box::into_raw(array.into_boxed_slice()) as *mut crate::ffi::ModInfo;
        bumpalo::boxed::Box::new_in(
            RobotModuleInstanceData {
                module_data,
                track_data: HashMap::new(),
                shared_track_data: None,
                instance_data: HashMap::new(),
                race_data: None,
            },
            arena,
        )
    }
}*/

impl<Rob: Robot> RobotModuleInstanceData<'static, 'static, 'static, Rob> {
    pub fn new(fctInit: crate::ffi::tfModPrivInit) -> (Box<[crate::ffi::tModInfo]>, Self) {
        let mut builder = RobotModuleBuilder::new();
        let mut result = RobotModuleInstanceData {
            module_arena: Bump::new(),
            track_arena: Bump::new(),
            race_arena: Bump::new(),
            module_data: MaybeUninit::uninit(),
            shared_track_data: None,
            race_data: None,
            track_data: HashMap::new(),
            instance_data: HashMap::new(),
        };
        result.module_data.write(<Rob as Robot>::init_module(
            &mut builder,
            result.module_arena(),
        ));
        let modinfos = builder.into_modinfo(result.module_arena(), fctInit);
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
    pub fn pause_race_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *mut crate::ffi::tSituation,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_race() };
        instance.pause_race(index, car, s);
    }
    pub fn resume_race_static(
        this: &'static Mutex<Option<RobotModuleInstanceData<'static, 'static, 'static, Rob>>>,
        index: c_int,
        car: *mut crate::ffi::tCarElt,
        s: *mut crate::ffi::tSituation,
    ) {
        let mut instance = this.try_lock().expect("Robot calls are not parallel");
        let instance = instance.as_mut().expect("Module is initialized");
        let instance = unsafe { instance.to_race() };
        instance.resume_race(index, car, s);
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
        std::mem::transmute(self)
    }
    unsafe fn to_track<'module: 'track, 'track>(
        &mut self,
    ) -> &mut RobotModuleInstanceData<'module, 'track, 'track, Rob> {
        self.clear_race();
        std::mem::transmute(self)
    }
    unsafe fn to_race<'module: 'track, 'track: 'race, 'race>(
        &mut self,
    ) -> &mut RobotModuleInstanceData<'module, 'track, 'race, Rob> {
        std::mem::transmute(self)
    }
}

impl<'module: 'track, 'track: 'race, 'race, Rob: Robot>
    RobotModuleInstanceData<'module, 'track, 'race, Rob>
{
    fn module_arena(&self) -> &'module Bump {
        unsafe { std::mem::transmute_copy(&self.module_arena) }
    }

    fn track_arena(&self) -> &'module Bump {
        unsafe { std::mem::transmute_copy(&self.track_arena) }
    }

    fn race_arena(&self) -> &'module Bump {
        unsafe { std::mem::transmute_copy(&self.race_arena) }
    }

    fn clear_race(&mut self) {
        // This is unsafe because of the transmute on the owned object
        #[allow(unused_unsafe)]
        unsafe {
            self.race_arena.reset();
        }
        self.race_data = None;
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
        // Reset only for the first shared instance
        //self.track_arena.reset();
        let track_arena = self.track_arena();
        let mut shared_track = self.shared_track_data.as_mut();
        let (track, carsettings) = <Rob as Robot>::new_track(
            CTrack(track, PhantomData, PhantomData),
            CCar(car_handle, PhantomData, PhantomData),
            CSituation(s, PhantomData),
            unsafe { self.module_data.assume_init_mut() },
            &mut shared_track,
            track_arena,
        );
        unsafe {
            std::ptr::write(
                my_car_settings,
                carsettings
                    .map(|settings| settings.0 as *mut c_void)
                    .unwrap_or(std::ptr::null_mut()),
            );
        }
        self.track_data.insert(index, track);
        todo!();
    }
    fn new_race<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        todo!();
    }
    fn pause_race<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        todo!();
    }
    fn resume_race<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        todo!();
    }
    fn end_race<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        todo!();
    }
    fn drive<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) {
        todo!();
    }
    fn shutdown<'this>(&'this mut self, index: c_int) {
        todo!();
    }
    fn pit_cmd<'this>(
        &'this mut self,
        index: c_int,
        car: *const crate::ffi::tCarElt,
        s: *const crate::ffi::tSituation,
    ) -> i32 {
        todo!();
    }
}

pub struct RobotModuleInstanceData<'module: 'track, 'track: 'race, 'race, Rob: Robot> {
    module_arena: Bump,
    track_arena: Bump,
    race_arena: Bump,
    module_data: MaybeUninit<<Rob as Robot>::ModuleData<'module>>,
    shared_track_data: Option<<Rob as Robot>::SharedTrackData<'module, 'track>>,
    race_data: Option<<Rob as Robot>::RaceData<'module, 'track, 'race>>,
    track_data: HashMap<c_int, <Rob as Robot>::TrackData<'module, 'track>>,
    instance_data: HashMap<c_int, <Rob as Robot>::RobotInstanceData<'module, 'track, 'race>>,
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

pub struct CSituation<'module: 'track, 'track: 'this, 'this>(
    *const crate::ffi::tSituation,
    PhantomData<(&'this (), &'module (), &'track ())>,
);
pub struct CCar<'track: 'this, 'this>(
    *const crate::ffi::tCarElt,
    PhantomData<&'track ()>,
    PhantomData<&'this ()>,
);
pub struct CTrack<'track: 'this, 'this>(
    *const crate::ffi::tTrack,
    PhantomData<&'track ()>,
    PhantomData<&'this ()>,
);
pub struct CCarSettings(*const c_void);

pub trait Robot {
    type ModuleData<'module>;
    type SharedTrackData<'module: 'track, 'track>;
    type TrackData<'module: 'track, 'track>;
    type RaceData<'module: 'track, 'track: 'race, 'race>;
    type RobotInstanceData<'module: 'track, 'track: 'race, 'race>;

    fn init_module<'module>(
        builder: &mut RobotModuleBuilder,
        arena: &'module Bump,
    ) -> Self::ModuleData<'module>;
    fn new_track<'module: 'track, 'track: 'this, 'this>(
        track: CTrack<'track, 'this>,
        carHandle: CCar<'module, 'this>,
        s: CSituation<'module, 'track, 'this>,
        ctx_module: &mut Self::ModuleData<'module>,
        shared_track: &mut Option<&mut Self::SharedTrackData<'module, 'track>>,
        arena: &'track Bump,
    ) -> (Self::TrackData<'module, 'track>, Option<CCarSettings>);
    fn new_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        this: &'this mut Self::TrackData<'module, 'track>,
        car: &'this CCar<'module, 'this>,
        s: &'this CSituation<'module, 'track, 'race>,
        arena: &'track Bump,
    ) -> (
        Self::RaceData<'module, 'track, 'race>,
        Vec<Self::RobotInstanceData<'module, 'track, 'race>>,
    );
    fn pause_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        race: &mut Self::RaceData<'module, 'track, 'race>,
        car: &'this CCar<'track, 'this>,
        s: CSituation<'module, 'track, 'this>,
    );
    fn resume_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        race: &mut Self::RaceData<'module, 'track, 'race>,
        car: &'this CCar<'track, 'this>,
        s: &'this CSituation<'module, 'track, 'this>,
    );
    fn end_race<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        race: &mut Self::RaceData<'module, 'track, 'race>,
        car: &'this CCar<'track, 'this>,
        s: &'this CSituation<'module, 'track, 'this>,
    );
    fn drive<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        this: &mut Self::RobotInstanceData<'module, 'track, 'race>,
        race: &mut Self::RaceData<'module, 'track, 'race>,
        car: &'this CCar<'track, 'this>,
        s: &'this CSituation<'module, 'track, 'this>,
    );
    fn shutdown<'module: 'track, 'track: 'race, 'race>(
        race: Option<Self::RaceData<'module, 'track, 'race>>,
        instance: Option<Self::RobotInstanceData<'module, 'track, 'race>>,
        track: Option<Self::TrackData<'module, 'track>>,
        module: Self::ModuleData<'module>,
    );
    fn pit_cmd<'module: 'track, 'track: 'race, 'race: 'this, 'this>(
        this: &'this mut Self::RobotInstanceData<'module, 'track, 'race>,
        race: &'this mut Self::RaceData<'module, 'track, 'race>,
        car: &'this CCar<'track, 'this>,
        s: &'this CSituation<'module, 'track, 'this>,
    );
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
                #[no_mangle]
                pub fn $name(modInfo: *mut crate::ffi::tModInfo) {
                    let mut instance = INSTANCE.try_lock().expect("no parallel module init");
                    let (mut modinfos, instancedata) = InstanceData::new(Some(create_fct_init));
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            modInfo,
                            modinfos.as_mut_ptr(),
                            modinfos.len(),
                        )
                    };
                    *instance = Some(instancedata);
                }
                unsafe extern "C" fn create_fct_init(
                    _index: std::ffi::c_int,
                    itf: *mut std::ffi::c_void,
                ) -> i32 {
                    let itf: *mut crate::ffi::tRobotItf = itf as *mut crate::ffi::tRobotItf;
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
                    track: *mut crate::ffi::tTrack,
                    carHandle: *mut std::ffi::c_void,
                    myCarSettings: *mut *mut std::ffi::c_void,
                    s: *mut crate::ffi::tSituation,
                ) {
                    crate::robot::RobotModuleInstanceData::new_track_static(
                        &INSTANCE,
                        index,
                        track,
                        carHandle,
                        myCarSettings,
                        s,
                    );
                }
                unsafe extern "C" fn new_race(
                    index: std::ffi::c_int,
                    car: *mut crate::ffi::tCarElt,
                    s: *mut crate::ffi::tSituation,
                ) {
                    crate::robot::RobotModuleInstanceData::new_race_static(
                        &INSTANCE, index, car, s,
                    );
                }
                unsafe extern "C" fn pause_race(
                    index: std::ffi::c_int,
                    car: *mut crate::ffi::tCarElt,
                    s: *mut crate::ffi::tSituation,
                ) {
                    crate::robot::RobotModuleInstanceData::pause_race_static(
                        &INSTANCE, index, car, s,
                    );
                }
                unsafe extern "C" fn resume_race(
                    index: std::ffi::c_int,
                    car: *mut crate::ffi::tCarElt,
                    s: *mut crate::ffi::tSituation,
                ) {
                    crate::robot::RobotModuleInstanceData::resume_race_static(
                        &INSTANCE, index, car, s,
                    );
                }
                unsafe extern "C" fn end_race(
                    index: std::ffi::c_int,
                    car: *mut crate::ffi::tCarElt,
                    s: *mut crate::ffi::tSituation,
                ) {
                    crate::robot::RobotModuleInstanceData::end_race_static(
                        &INSTANCE, index, car, s,
                    );
                }
                unsafe extern "C" fn drive(
                    index: std::ffi::c_int,
                    car: *mut crate::ffi::tCarElt,
                    s: *mut crate::ffi::tSituation,
                ) {
                    crate::robot::RobotModuleInstanceData::drive_static(&INSTANCE, index, car, s);
                }
                unsafe extern "C" fn shutdown(index: std::ffi::c_int) {
                    crate::robot::RobotModuleInstanceData::shutdown_static(&INSTANCE, index);
                }
                unsafe extern "C" fn pit_cmd(
                    index: std::ffi::c_int,
                    car: *mut crate::ffi::tCarElt,
                    s: *mut crate::ffi::tSituation,
                ) -> i32 {
                    crate::robot::RobotModuleInstanceData::pit_cmd_static(&INSTANCE, index, car, s)
                        as i32
                }
            }
        }
    };
}

/*
struct ModuleDriverData {
    drivers: bumpalo::collections::Vec<DriverData>,
}

type MutCCarFile = *mut std::ffi::c_void;
type RCarSetupFile = *const std::ffi::c_void;

trait DriverModuleData<'module> {
    type DriverTrack<'track>: DriverTrackData<'module, 'track>
    where
        'module: 'track,
        Self: 'track;

    fn init_track<'track>(
        &'track mut self,
        carXml: MutCCarFile,
    ) -> (Self::DriverTrack<'track>, RCarSetupFile);
}

trait DriverTrackData<'module, 'track>
where
    'module: 'track,
{
    type Driver<'race>: DriverData<'module, 'track, 'race>
    where
        'module: 'track,
        'track: 'race,
        Self: 'race;

    fn init_race<'race>(&'race mut self) -> Self::Driver<'race>;
}

struct DriveCommand {}
struct PitCommand {}

trait DriverData<'module, 'track, 'race>
where
    'module: 'track,
    'track: 'race,
{
    fn drive(&self) -> DriveCommand;
    fn pit(&self) -> PitCommand;
}
*/
