use core::{fmt::Debug, marker::PhantomData};

use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

pub mod elf_flags {
    pub const WRITABLE: u64 = 1 << 0;
    pub const ALLOCATED: u64 = 1 << 1;
    pub const EXECUTABLE: u64 = 1 << 2;
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SectionType {
    Null,
    ProgBits,
    SymTab,
    StrTab,
    Rela,
    Hash,
    Dynamic,
    Note,
    NoBits,
    Rel,
    ShLib,
    DynSym,
    InitArray,
    FiniArray,
    PreInitArray,
    Group,
    SymTabShndx,
    Num,
    Loos,
    Unknown(u32),
}

#[repr(C)]
#[derive(Debug)]
pub struct ElfSection {
    pub name: u32,
    pub type_: u32,
    pub flags: u64,
    pub addr: u64,
    pub offset: u64,
    pub size: u64,
    pub link: u32,
    pub info: u32,
    pub addralign: u64,
    pub entry_size: u64,
}

impl ElfSection {
    pub fn type_(&self) -> SectionType {
        use SectionType::*;
        match self.type_ {
            0x0 => Null,
            0x1 => ProgBits,
            0x2 => SymTab,
            0x3 => StrTab,
            0x4 => Rela,
            0x5 => Hash,
            0x6 => Dynamic,
            0x7 => Note,
            0x8 => NoBits,
            0x9 => Rel,
            0x0A => ShLib,
            0x0B => DynSym,
            0x0E => InitArray,
            0x0F => FiniArray,
            0x10 => PreInitArray,
            0x11 => Group,
            0x12 => SymTabShndx,
            0x13 => Num,
            0x14 => Loos,
            _ => Unknown(self.type_),
        }
    }

    pub fn size(&self) -> usize {
        self.size as usize
    }

    pub fn start_addr(&self) -> usize {
        self.addr as usize
    }

    pub fn end_addr(&self) -> usize {
        (self.addr + self.size) as usize
    }

    pub fn is_allocated(&self) -> bool {
        (self.flags & elf_flags::ALLOCATED) != 0
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct ElfSections {
    type_: MultibootTagType,
    size: u32,
    pub num_entries: u32,
    pub entry_size: u32,
    pub shndx: u32,
}

#[derive(Copy, Clone)]
pub struct SectionIterator<'a> {
    sections_start: usize,
    sections_end: usize,
    section_size: usize,
    _phantom: PhantomData<&'a ()>,
}

impl ElfSections {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }

    pub fn sections<'a>(&'a self) -> SectionIterator<'a> {
        let addr = addr_of!(*self) as usize;
        let sections_start = addr + core::mem::size_of::<Self>();
        let sections_end = addr + self.size as usize;
        SectionIterator {
            sections_start,
            sections_end,
            section_size: self.entry_size as usize,
            _phantom: PhantomData,
        }
    }

    pub fn min_addr(&self) -> Option<usize> {
        self.sections().map(ElfSection::start_addr).min()
    }

    pub fn max_addr(&self) -> Option<usize> {
        self.sections().map(ElfSection::end_addr).max()
    }
}

impl<'a> Iterator for SectionIterator<'a> {
    type Item = &'a ElfSection;
    fn next(&mut self) -> Option<Self::Item> {
        if self.sections_end <= self.sections_start {
            return None;
        }

        let curr = unsafe { &*(self.sections_start as *const ElfSection) };
        self.sections_start += self.section_size;
        if curr.type_() == SectionType::Null {
            return self.next();
        }
        Some(curr)
    }
}
