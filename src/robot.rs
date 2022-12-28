use std::os::raw::{c_int, c_void};
use std::{alloc::Layout, borrow::Cow, cell::RefCell, marker::PhantomData};

use bumpalo::Bump;
use encoding_rs::Encoding;

struct RobotModuleBuilder {
    fixed_drivers: Vec<RobotModuleDriverBuilder>,
    free_driver: Option<RobotModuleDriverBuilder>,
}

trait BumpExt {
    fn allocate_cstring(&self, input: String, encoding: &'static Encoding) -> *const i8;
}

impl BumpExt for Bump {
    fn allocate_cstring(&self, input: String, encoding: &'static Encoding) -> *const i8 {
        let bytes = encoding.encode(input.as_str()).0;
        let bytes = bytes.as_ref();
        let layout = Layout::array::<u8>(bytes.len() + 1).expect("u8 has a valid layout");
        let dst = self.alloc_layout(layout);

        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.as_ptr(), bytes.len());
            std::ptr::write(dst.as_ptr().offset(bytes.len() as isize), 0u8);
        }
        dst.as_ptr() as *const i8
    }
}

impl RobotModuleDriverBuilder {
    fn into_modinfo<'module>(
        self,
        arena: &'module bumpalo::Bump,
        callbacks: crate::ffi::tfModPrivInit,
        index: i32,
    ) -> crate::ffi::ModInfo {
        static ENCODING: &'static encoding_rs::Encoding = encoding_rs::UTF_8;
        crate::ffi::ModInfo {
            name: arena.allocate_cstring(self.name, ENCODING),
            desc: arena.allocate_cstring(self.desc, ENCODING),
            fctInit: callbacks,
            gfId: crate::ffi::ROB_IDENT,
            index,
            prio: 0,
            magic: 0,
        }
    }
}

struct RobotModule<Rob: Robot>(PhantomData<Rob>);

impl<Rob: Robot + 'static> crate::module::SelfRefArena for RobotModule<Rob> {
    type InitArgs<'module: 'this, 'this> = (
        &'this mut *mut crate::ffi::ModInfo,
        crate::ffi::tfModPrivInit,
    );
    type Instance<'module> = RobotModuleInstanceData<'module, Rob>;

    fn init<'module: 'this, 'this>(
        arena: &'module Bump,
        init_args: (
            &'this mut *mut crate::ffi::ModInfo,
            crate::ffi::tfModPrivInit,
        ),
    ) -> bumpalo::boxed::Box<'module, RobotModuleInstanceData<'module, Rob>> {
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
                track_data: std::ptr::null_mut(),
                shared_track_data: None,
            },
            arena,
        )
    }
}

impl<'module, Rob: Robot> RobotModuleInstanceData<'module, Rob> {
    fn new_track<'this>(
        &mut self,
        index: c_int,
        track: *const crate::ffi::tTrack,
        car_handle: *const c_void,
        my_car_settings: *mut *const c_void,
        s: *const crate::ffi::tSituation,
    ) {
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
    ) {
        todo!();
    }
}

struct RobotModuleInstanceData<'module, Rob: Robot> {
    module_data: <Rob as Robot>::ModuleData<'module>,
    shared_track_data: Option<*mut c_void>,
    track_data: *mut c_void,
}

struct RobotModuleDriverBuilder {
    name: String,
    desc: String,
}

impl RobotModuleBuilder {
    fn add_fixed_robot(&mut self, name: String, desc: String) -> anyhow::Result<&mut Self> {
        if self.fixed_drivers.len() > crate::ffi::MAX_MOD_ITF as usize {
            anyhow::bail!("Too many fixed drivers");
        }
        self.fixed_drivers
            .push(RobotModuleDriverBuilder { name, desc });
        Ok(self)
    }

    fn add_free_driver(&mut self, name: String, desc: String) -> anyhow::Result<&mut Self> {
        if self.free_driver.is_some() {
            anyhow::bail!("Only one free driver can be used");
        }
        self.free_driver = Some(RobotModuleDriverBuilder { name, desc });

        Ok(self)
    }
}

struct CSituation<'this>(*const crate::ffi::tSituation, PhantomData<&'this ()>);
struct CCar<'track: 'this, 'this>(
    *const crate::ffi::tCarElt,
    PhantomData<&'track ()>,
    PhantomData<&'this ()>,
);
struct CTrack<'track: 'this, 'this>(
    *const crate::ffi::tTrack,
    PhantomData<&'track ()>,
    PhantomData<&'this ()>,
);
type CCarSettings = *const c_void;

trait Robot {
    type ModuleData<'module>;
    type TrackData<'module: 'track, 'track>;
    type RaceData<'module: 'track, 'track: 'race, 'race>;

    fn init_module<'module>(builder: &mut RobotModuleBuilder) -> Self::ModuleData<'module>;
    fn new_track<'module: 'track, 'track: 'this, 'this>(
        index: usize,
        tract: CTrack<'track, 'this>,
        carHandle: CCar<'module, 'this>,
        myCarSettings: &mut CCarSettings,
        s: CSituation<'this>,
        ctx_module: &mut Self::ModuleData<'module>,
    );
    fn new_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation);
    fn pause_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation);
    fn resume_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation);
    fn end_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation);
    fn drive(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation);
    fn shutdown(index: c_int);
    fn pit_cmd(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation);
}

struct StaticInstance<Rob: Robot + 'static>(
    std::cell::RefCell<
        std::option::Option<crate::module::SelfRefInstance<crate::robot::RobotModule<Rob>>>,
    >,
);

#[macro_export]
macro_rules! module {
    ({ name: $name:ident, info_type: $info_type:ty }) => {
        mod module_macros
        {
            mod $name
            {
                static INSTANCE = std::cell::RefCell<std::Option<$crate::module::SelfRefInstance<$crate::robot::RobotModuleInstance<Robot>>>>;
                extern "C" {
                    use std::os::raw::{c_int, c_void};
                    #[no_mangle]
                    pub fn $name(tfModInfo *modInfo)
                    {
                        let fct_init = crate::ffi::RobotItf {
                        };

                        module_entry(fct_init, (&mut modInfo, create_fct_init));
                    }
                    fn create_fct_init(index: c_int, itf: *mut c_void)
                    {
                        let itf: *mut crate::ffi::tRobotItf = itf as *mut crate::ffi::tRobotItf;
                        itf.rbNewTrack= Some(new_track);
                        itf.rbNewRace= Some(new_race);
                        itf.rbPauseRace= Some(pause_race);
                        itf.rbResumeRace= Some(resume_race);
                        itf.rbEndRace= Some(end_race);
                        itf.rbDrive= Some(drive);
                        itf.rbPitCmd= Some(pin_cmd);
                        itf.rbShutdown= Some(shutdown);
                    }

                    fn new_track(index: c_int, crate::ffi::tTrack *track, carHandle: * const c_void, myCarSettings: *mut *const c_void, s: *const crate::ffi::tSituation) {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.new_track(index, track, car_handle, my_car_settings);
                    }
                    fn new_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation) {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.new_race(index, car, s);
                    }
                    fn pause_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation)
                    {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.pause_race(index, car, s);
                    }
                    fn resume_race(index: c_int, car: *const crate::ffi::tCarElt,s: *const  crate::ffi::tSituation)
                    {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.resume_race(index, car, s);
                    }
                    fn end_race(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation)
                    {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.end_race(index, car, s);
                    }
                    fn drive(index: c_int, car: *const crate::ffi::tCarElt, s: *const crate::ffi::tSituation)
                    {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.drive(index, car, s);
                    }
                    fn shutdown(index: c_int);
                    {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.shutdown(index);
                    }
                    fn pit_cmd(index: c_int, car: * const crate::ffi::tCarElt, s: *const crate::ffi::tSituation)
                    {
                        let mut instance = unsafe{INSTANCE.borrow().as_ref().get_instance()};
                        instance.pit_cmd(index, car, s);
                    }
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
