use core::ptr::addr_of;

use crate::{MultibootTagType, RawTag};

#[repr(C)]
#[derive(Debug)]
pub struct LoadBaseAddr {
    pub type_: MultibootTagType,
    pub size: u32,
    pub load_base_addr: u32,
}

impl LoadBaseAddr {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}
