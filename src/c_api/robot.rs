use std::{ffi::c_void, marker::PhantomData};

use crate::prelude::*;

pub struct CCarSettings(*const c_void);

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
