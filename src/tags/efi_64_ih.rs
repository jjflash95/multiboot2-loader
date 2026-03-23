use core::ptr::addr_of;

use crate::{MultibootTagType, RawTag};

#[repr(C)]
#[derive(Debug)]
pub struct Efi64Ih {
    type_: MultibootTagType,
    size: u32,
    ptr: u64,
}

impl Efi64Ih {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}
