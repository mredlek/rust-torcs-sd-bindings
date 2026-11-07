use std::{borrow::Borrow, marker::PhantomData, ops::Deref};

use crate::robot::RobotTypesModule;

pub mod car;
pub mod list;
pub mod parm;
pub mod raceman;
pub mod robot;
pub mod string;
pub mod tgf;
pub mod track;

pub unsafe trait CallScopable {}

pub struct CallScope<'call, T>(T, PhantomData<&'call ()>);

impl<'call, T: CallScopable> CallScope<'call, T> {
    pub fn borrow_for_call<'module: 'call, 'this, RT: RobotTypesModule<'module>>(
        &'this self,
        _types: &'call RT,
    ) -> &'call T
    where
        'call: 'this,
    {
        unsafe { std::mem::transmute(&self.0) }
    }

    pub(crate) fn new(val: T) -> Self {
        CallScope(val, PhantomData)
    }
}
impl<'call, T> AsRef<T> for CallScope<'call, T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

impl<'call, T> Borrow<T> for CallScope<'call, T> {
    fn borrow(&self) -> &T {
        &self.0
    }
}

impl<'call, T> Deref for CallScope<'call, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
