use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

#[repr(C)]
#[derive(Debug)]
pub struct Apm {
    type_: MultibootTagType,
    size: u32,
    pub version: u16,
    pub cseg: u16,
    pub offset: u32,
    pub cset_16: u16,
    pub dset: u16,
    pub flags: u16,
    pub cseg_len: u16,
    pub cseg_16_len: u16,
    pub dseg_len: u16,
}
impl Apm {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}
