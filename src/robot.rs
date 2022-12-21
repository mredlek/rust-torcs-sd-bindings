use std::{alloc::Layout, borrow::Cow, marker::PhantomData};

use bumpalo::Bump;
use encoding_rs::Encoding;

struct RobotInitTrackContext<'module: 'this, 'this, Rob: Robot + 'static> {
    module_data: &'this mut <Rob as Robot>::ModuleData<'module>,
    shared_module_data: &'this mut <Rob as Robot>::SharedModuleData<'module>,
}

struct RobotModuleBuilder {
    fixed_drivers: Vec<RobotModuleDriverBuilder>,
    free_driver: Option<RobotModuleDriverBuilder>,
}

trait BumpExt {
    fn allocate_cstring(&self, input: String, encoding: &'static Encoding) -> *const i8;
}

impl BumpExt for Bump {
    fn allocate_ctring(&self, input: String, encoding: &'static Encoding) -> *const i8 {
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
        index: i32,
    ) -> crate::ffi::ModInfo {
        static ENCODING: &'static encoding_rs::Encoding = encoding_rs::UTF_8;
        let mut res = crate::ffi::ModInfo {
            name: arena.allocate_cstring(self.name, ENCODING),
            desc: arena.allocate_cstring(self.desc, ENCODING),
            fctInit: todo!(),
            gfId: crate::ffi::ROB_IDENT,
            index,
            prio: 0,
            magic: 0,
        };
        res
    }
}

struct RobotModule<Rob: Robot>(PhantomData<Rob>);

impl<Rob: Robot> crate::module::ModuleInfo for RobotModule<Rob> {
    fn init_module(tf_mod_info: &mut *mut crate::ffi::ModInfo) {
        let mut builder = RobotModuleBuilder {
            fixed_drivers: Vec::new(),
            free_driver: None,
        };
        <Rob as Robot>::init_module(&mut builder);
        let number_of_instances = builder.fixed_drivers.len()
            + builder
                .free_driver
                .as_ref()
                .and_then(|_| Some(1usize))
                .unwrap_or(0usize);
        let mut array = Vec::with_capacity(number_of_instances);
        let arena = Bump::new();
        for robot in builder.fixed_drivers.into_iter() {
            array.push(robot.into_modinfo(&arena, array.len() as i32));
        }
        if let Some(robot) = builder.free_driver {
            array.push(robot.into_modinfo(&arena, array.len() as i32));
        }
        *tf_mod_info = Box::leak(array.into_boxed_slice()).as_mut_ptr();
        // TODO: store arena
    }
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

trait Robot {
    type SharedModuleData<'module>: Default;
    type SharedTrackData<'module: 'track, 'track>: Default;
    type ModuleData<'module>;
    type TrackData<'module: 'track, 'track>;

    fn init_module<'module>(builder: &mut RobotModuleBuilder) -> Self::ModuleData<'module>;
    fn init_track<'module: 'track, 'track>(
        &mut self,
        carXml: MutCCarFile,
    ) -> (Self::TrackData<'module, 'track>, RCarSetupFile);
}

macro_rules! module {
    ({ name: $name:ident, info_type: $info_type:ty }) => {
        extern "C" {
            fn $name(tfModInfo *modInfo)
            {
                module_entry<<$info_type as ModuleInfo>>(modInfo);
            }
        }
    };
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
