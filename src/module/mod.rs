use std::{
    any::Any,
    cell::{Cell, RefCell},
    ffi::c_void,
};

use bumpalo::Bump;

pub trait SelfRefArena {
    type InitArgs<'lifetime: 'this, 'this>;
    type Instance<'lifetime>;

    fn init<'lifetime: 'this, 'this>(
        arena: &'lifetime Bump,
        init_args: Self::InitArgs<'lifetime, 'this>,
    ) -> bumpalo::boxed::Box<'lifetime, Self::Instance<'lifetime>>;
}

pub struct SelfRefInstance<T: SelfRefArena> {
    arena: Bump,
    cell: *mut T,
}

impl<T: SelfRefArena> Drop for SelfRefInstance<T> {
    fn drop<'this>(&'this mut self) {
        unsafe {
            std::ptr::drop_in_place(self.cell as *mut <T as SelfRefArena>::Instance<'this>);
        }
    }
}
impl<T: SelfRefArena + 'static> SelfRefInstance<T> {
    pub fn new<'lifetime: 'this, 'this>(
        init_args: <T as SelfRefArena>::InitArgs<'lifetime, 'this>,
    ) -> Self {
        let arena = Bump::new();
        let instance_ptr = {
            let arena: &'lifetime Bump = unsafe { std::mem::transmute(&arena) };
            bumpalo::boxed::Box::into_raw(<T as SelfRefArena>::init(&arena, init_args)) as *mut T
        };
        SelfRefInstance {
            arena,
            cell: instance_ptr,
        }
    }

    pub unsafe fn get_instance<'lifetime, 'this>(
        &'this self,
    ) -> &'this mut <T as SelfRefArena>::Instance<'lifetime> {
        &mut *(self.cell as *mut <T as SelfRefArena>::Instance<'lifetime>)
    }
}

fn module_entry<'lifetime: 'this, 'this, T: SelfRefArena>(
    instance: &'static *mut SelfRefInstance<T>,
    tf_mod_info: <T as SelfRefArena>::InitArgs<'lifetime, 'this>,
) {
    unsafe { std::ptr::write(*instance, SelfRefInstance::new(tf_mod_info)) }
}
