pub trait IntoTorcsOwned {
    type TorcsOwnedType;

    fn into_torcs_owned(self) -> Self::TorcsOwnedType;
}

impl<'a> IntoTorcsOwned for &'a str {
    type TorcsOwnedType = *mut i8;

    fn into_torcs_owned(self) -> Self::TorcsOwnedType {
        unsafe {
            let memory = libc::malloc(self.len() + 1) as *mut u8;
            std::ptr::copy_nonoverlapping(self.as_bytes().as_ptr(), memory, self.as_bytes().len());
            std::ptr::write(memory.offset(self.len() as isize), 0u8);
            memory as *mut i8
        }
    }
}
impl<'a> IntoTorcsOwned for String {
    type TorcsOwnedType = *mut i8;

    fn into_torcs_owned(self) -> Self::TorcsOwnedType {
        self.as_str().into_torcs_owned()
    }
}
