#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

#[cfg(not(feature = "speeddreams"))]
include!(concat!(env!("OUT_DIR"), "/ffi_torcs.rs"));
#[cfg(feature = "speeddreams")]
include!(concat!(env!("OUT_DIR"), "/ffi_speeddreams.rs"));
