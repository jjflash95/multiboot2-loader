use core::{fmt::Debug, marker::PhantomData};

use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum MemAreaType {
    Unknown(u32),
    Available,
    Reserved,
    AcpiAvailable,
    ReservedHibernate,
    Defective,
}

#[repr(C)]
#[derive(Debug, Eq, PartialEq)]
pub struct MmapEntry {
    pub base_addr: u64,
    pub length: u64,
    pub type_: u32,
    reserved: u32,
}

impl MmapEntry {

    pub fn get_type(&self) -> MemAreaType {
        match self.type_ {
            1 => MemAreaType::Available,
            2 => MemAreaType::Reserved,
            3 => MemAreaType::AcpiAvailable,
            4 => MemAreaType::ReservedHibernate,
            5 => MemAreaType::Defective,
            _ => MemAreaType::Unknown(self.type_),
        }
    }
    pub fn start_addr(&self) -> usize {
        (self.base_addr) as usize
    }

    pub fn end_addr(&self) -> usize {
        (self.base_addr + self.length) as usize
    }
}

#[repr(C)]
pub struct EntryData {
    pub size: u32,
    pub vers: u32,
}

pub struct Entries {
    pub ptr: usize,
    pub size: usize,
}

#[derive(Clone, Copy,Debug)]
pub struct EntriesIterator<'a> {
    pub addr_start: usize,
    pub addr_end: usize,
    pub entry_size: u32,
    _phantom: PhantomData<&'a ()>,
}

#[repr(C)]
#[derive(Debug)]
pub struct Mmap {
    type_: MultibootTagType,
    size: u32,
    pub entry_size: u32,
    pub entry_vers: u32,
}
impl Mmap {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }

    pub fn entries<'a>(&'a self) -> EntriesIterator<'a> {
        let addr = addr_of!(*self) as usize;
        let entries_start = addr + core::mem::size_of::<Self>();
        let entries_end = addr + self.size as usize;
        EntriesIterator {
            addr_start: entries_start,
            addr_end: entries_end,
            entry_size: self.entry_size,
            _phantom: PhantomData,
        }
    }
}

impl MmapEntry {
    pub fn type_(&self) -> MemAreaType {
        match self.type_ {
            1 => MemAreaType::Available,
            2 => MemAreaType::Reserved,
            3 => MemAreaType::AcpiAvailable,
            4 => MemAreaType::ReservedHibernate,
            5 => MemAreaType::Defective,
            _ => MemAreaType::Unknown(self.type_),
        }
    }
}

impl<'a> Iterator for EntriesIterator<'a> {
    type Item = &'a MmapEntry;
    fn next(&mut self) -> Option<Self::Item> {
        if self.addr_end <= self.addr_start {
            return None;
        }

        let entry = unsafe { &*(self.addr_start as *const MmapEntry) };
        self.addr_start += self.entry_size as usize;
        Some(entry)
    }
}
