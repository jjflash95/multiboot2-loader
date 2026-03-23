use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

#[repr(C)]
#[derive(Debug)]
pub struct Bootdev {
    type_: MultibootTagType,
    size: u32,
    pub biosdev: u32,
    pub partition: u32,
    pub sub_partition: u32,
}
impl Bootdev {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}
