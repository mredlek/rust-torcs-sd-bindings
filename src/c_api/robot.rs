use std::{ffi::c_void, marker::PhantomData};

use crate::prelude::*;

pub struct CSituation<'module: 'track, 'track: 'this, 'this>(
    #[allow(dead_code)] *const crate::ffi::tSituation,
    PhantomData<(&'this (), &'module (), &'track ())>,
);
pub struct CTrack<'track: 'this, 'this>(
    #[allow(dead_code)] *const crate::ffi::tTrack,
    PhantomData<&'track ()>,
    PhantomData<&'this ()>,
);

pub struct CCarSettings(*const c_void);

impl<'track: 'this, 'this> CTrack<'track, 'this> {
    pub unsafe fn from(f: *const crate::ffi::tTrack) -> Self {
        CTrack(f, PhantomData, PhantomData)
    }
}

impl<'module: 'track, 'track: 'this, 'this> CSituation<'module, 'track, 'this> {
    pub unsafe fn from(f: *const crate::ffi::tSituation) -> Self {
        CSituation(f, PhantomData)
    }
}
impl CCarSettings {
    pub unsafe fn from(f: *const c_void) -> Self {
        CCarSettings(f)
    }

    pub fn as_mut_ptr(&self) -> *const c_void {
        self.0
    }
}

#[derive(Clone, Eq, PartialEq, Debug, Copy)]
pub enum PitCmdCallbackResult {
    ReturnImmidiately,
    ReturnInMenu,
}

impl PitCmdCallbackResult {
    pub(crate) fn into_torcs_pitcmd_result(self) -> i32 {
        match self {
            PitCmdCallbackResult::ReturnImmidiately => crate::ffi::ROB_PIT_IM as i32,
            PitCmdCallbackResult::ReturnInMenu => crate::ffi::ROB_PIT_MENU as i32,
        }
    }
}
