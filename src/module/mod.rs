pub trait ModuleInfo {
    fn init_module(tf_mod_info: &mut *mut crate::ffi::ModInfo);
}

fn module_entry<MI: ModuleInfo>(tf_mod_info: &mut *mut crate::ffi::ModInfo) {
    <MI as ModuleInfo>::init_module(tf_mod_info)
}
