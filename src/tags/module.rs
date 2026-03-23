use core::fmt::Debug;

use super::common::StrContainer;
use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

#[repr(C)]
#[derive(Debug)]
pub struct Module {
    type_: MultibootTagType,
    size: u32,
    pub mod_start: u32,
    pub mod_end: u32,
}

impl Module {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }
}

impl StrContainer for Module {
    fn str_length(&self) -> usize {
        self.size as usize - core::mem::size_of::<Self>()
    }
}
