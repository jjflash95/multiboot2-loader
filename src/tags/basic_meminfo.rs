use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

#[repr(C)]
#[derive(Debug)]
pub struct BasicMeminfo {
    type_: MultibootTagType,
    size: u32,
    pub mem_lower: u32,
    pub mem_upper: u32,
}

impl BasicMeminfo {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}
