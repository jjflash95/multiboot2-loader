use core::fmt::Debug;

use super::common::StrContainer;
use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;


#[repr(C)]
#[derive(Debug)]
pub struct Cmdline {
    type_: MultibootTagType,
    size: u32,
}


impl StrContainer for Cmdline {
    fn str_length(&self) -> usize {
        self.size as usize - core::mem::size_of::<Self>()
    }
}

impl Cmdline {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}
