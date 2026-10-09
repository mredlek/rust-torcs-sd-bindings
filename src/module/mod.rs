use std::{
    any::Any,
    cell::{Cell, RefCell},
    ffi::c_void,
};

use bumpalo::Bump;

/*fn module_entry<'lifetime: 'this, 'this, T: SelfRefArena>(
    instance: &'static *mut SelfRefInstance<T>,
    tf_mod_info: <T as SelfRefArena>::InitArgs<'lifetime, 'this>,
) {
    unsafe { std::ptr::write(*instance, SelfRefInstance::new(tf_mod_info)) }
}*/
