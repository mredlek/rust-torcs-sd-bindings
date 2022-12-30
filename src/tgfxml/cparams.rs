use crate::tgf::{TgfHead, TgfLink, TgfList};
use std::ffi::{c_char, c_double, c_int, c_void};

trait Section {
    //fn params(&'section self) -> &dyn Iterator<Item = &'section Param>;
    fn subsections<'section>(&self) -> &dyn Iterator<Item = &'section Self>;
}

pub struct RParmHeader {
    filename: String,
    name: String,
    dtd: String,
    major: i32,
    minor: i32,
    root_ection: RParam,
}

pub enum RParam {
    Number {
        val: f64,
        min: f64,
        max: f64,
        unit: &'static str,
    },
    String {
        val: String,
    },
    Formula {
        min: f64,
        max: f64,
        unit: &'static str,
    },
    Section {
        content: Vec<RParam>,
    },
}

#[repr(C)]
struct CParams {
    name: *mut c_char,
    full_name: *mut c_char,
    value: *mut c_char,
    valnum: c_double,
    formula: *mut c_void,
    ty: c_int,
    unit: *mut c_char,
    min: c_double,
    max: c_double,
    head: TgfHead<Self>,
    link: TgfLink<Self>,
}

#[repr(C)]
struct CSection {
    full_name: *mut c_char,
    /**< Name of the section including full path ('/' separated) */
    param_list: TgfHead<CSection>,
    link: TgfLink<CSection>,
    section_head: TgfHead<CSection>,
    cur_sub_section: *mut CSection,
    parent: *mut CSection,
}

impl Section for CSection {}

#[repr(C)]
struct CParmHeader {
    filename: *mut c_char,
    name: *mut c_char,
    dtd: *mut c_char,
    refcount: c_int,
    root_section: *mut CSection,
    hash: *mut c_void,
    section_hash: *mut c_void,
    major: c_int,
    minor: c_int,
    variable_hash: *mut c_void,
}
