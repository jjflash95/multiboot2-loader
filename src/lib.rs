#![no_std]

pub mod tags;

use core::fmt::Debug;
use core::marker::PhantomData;
use core::ptr::addr_of;
pub use tags::common::StrContainer;
pub use tags::Cmdline;

pub const MAGIC_NUM: usize = 0x36d76289;

#[derive(Debug)]
pub struct Multiboot2Info<'a> {
    header: &'a Multiboot2Header,
    load_base_addr: Option<&'a tags::LoadBaseAddr>,
    efi64_ih: Option<&'a tags::Efi64Ih>,
    cmdline: Option<&'a tags::Cmdline>,
    bl_name: Option<&'a tags::BootloaderName>,
    basic_meminfo: Option<&'a tags::BasicMeminfo>,
    bootdev: Option<&'a tags::Bootdev>,
    module: Option<&'a tags::Module>,
    mmap: Option<&'a tags::Mmap>,
    elf_sections: Option<&'a tags::ElfSections>,
    apm: Option<&'a tags::Apm>,
    framebuffer: Option<&'a tags::Framebuffer>,
}

#[repr(u32)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum MultibootTagType {
    End = 0,
    Cmdline = 1,
    BootLoaderName = 2,
    Module = 3,
    BasicMeminfo = 4,
    Bootdev = 5,
    Mmap = 6,
    Vbe = 7,
    Framebuffer = 8,
    ElfSections = 9,
    Apm = 10,
    Efi32 = 11,
    Efi64 = 12,
    Smbios = 13,
    AcpiOld = 14,
    AcpiNew = 15,
    Network = 16,
    EfiMmap = 17,
    EfiBs = 18,
    Efi32Ih = 19,
    Efi64Ih = 20,
    LoadBaseAddr = 21,
}

impl From<MultibootTagType> for &'static str {
    fn from(value: MultibootTagType) -> Self {
        use MultibootTagType::*;
        match value {
            End => "End",
            Cmdline => "Cmdline",
            BootLoaderName => "BootLoaderName",
            Module => "Module",
            BasicMeminfo => "BasicMeminfo",
            Bootdev => "Bootdev",
            Mmap => "Mmap",
            Vbe => "Vbe",
            Framebuffer => "Framebuffer",
            ElfSections => "ElfSections",
            Apm => "Apm",
            Efi32 => "Efi32",
            Efi64 => "Efi64",
            Smbios => "Smbios",
            AcpiOld => "AcpiOld",
            AcpiNew => "AcpiNew",
            Network => "Network",
            EfiMmap => "EfiMmap",
            EfiBs => "EfiBs",
            Efi32Ih => "Efi32Ih",
            Efi64Ih => "Efi64Ih",
            LoadBaseAddr => "LoadBaseAddr",
        }
    }
}

impl<'a> Multiboot2Info<'a> {
    fn from_header(header: &'a Multiboot2Header) -> Self {
        Self {
            header,
            load_base_addr: None,
            efi64_ih: None,
            cmdline: None,
            bl_name: None,
            basic_meminfo: None,
            bootdev: None,
            module: None,
            mmap: None,
            elf_sections: None,
            apm: None,
            framebuffer: None,
        }
    }

    fn load_iter(self, iterator: TagIter<'a>) -> Result<Self, &'static str> {
        use MultibootTagType::*;
        let mut this = self;
        for tag in iterator {
            let type_ = unsafe { core::mem::transmute::<u32, MultibootTagType>(tag.type_) };
            match type_ {
                LoadBaseAddr => {
                    this.load_base_addr = Some(tags::LoadBaseAddr::from_tag(&tag));
                }
                Efi64Ih => {
                    this.efi64_ih = Some(tags::Efi64Ih::from_tag(&tag));
                }
                Cmdline => {
                    this.cmdline = Some(tags::Cmdline::from_tag(&tag));
                }
                BootLoaderName => {
                    this.bl_name = Some(tags::BootloaderName::from_tag(&tag));
                }
                BasicMeminfo => {
                    this.basic_meminfo = Some(tags::BasicMeminfo::from_tag(&tag));
                }
                Bootdev => {
                    this.bootdev = Some(tags::Bootdev::from_tag(&tag));
                }
                Module => {
                    this.module = Some(tags::Module::from_tag(&tag));
                }
                Mmap => {
                    this.mmap = Some(tags::Mmap::from_tag(&tag));
                }
                ElfSections => {
                    this.elf_sections = Some(tags::ElfSections::from_tag(&tag));
                }
                Apm => {
                    this.apm = Some(tags::Apm::from_tag(&tag));
                }
                Framebuffer => {
                    this.framebuffer = Some(tags::Framebuffer::from_tag(&tag));
                }
                _ => {}
            }
        }

        Ok(this)
    }

    pub fn total_reserved(&self) -> u32 {
        self.header.total_reserved
    }

    pub fn load_base_addr(&self) -> Option<&tags::LoadBaseAddr> {
        self.load_base_addr
    }

    pub fn efi64_ih(&self) -> Option<&tags::Efi64Ih> {
        self.efi64_ih
    }

    pub fn cmdline(&self) -> Option<&tags::Cmdline> {
        self.cmdline
    }

    pub fn bootloader_name(&self) -> Option<&tags::BootloaderName> {
        self.bl_name
    }

    pub fn basic_meminfo(&self) -> Option<&tags::BasicMeminfo> {
        self.basic_meminfo
    }

    pub fn bootdev(&self) -> Option<&tags::Bootdev> {
        self.bootdev
    }

    pub fn module(&self) -> Option<&tags::Module> {
        self.module
    }

    pub fn mmap(&self) -> Option<&tags::Mmap> {
        self.mmap
    }

    pub fn elf_sections(&self) -> Option<&tags::ElfSections> {
        self.elf_sections
    }

    pub fn apm(&self) -> Option<&tags::Apm> {
        self.apm
    }

    pub fn framebuffer(&self) -> Option<&tags::Framebuffer> {
        self.framebuffer
    }

    pub fn start_addr(&self) -> usize {
        addr_of!(*self.header) as usize
    }

    pub fn end_addr(&self) -> usize {
        self.start_addr() + self.total_reserved() as usize
    }
}

pub struct TagIter<'a> {
    current: *const u8,
    end: *const u8,
    _phantom: core::marker::PhantomData<&'a ()>,
}

impl<'a> TagIter<'a> {
    pub fn from_header(header: &'a Multiboot2Header) -> Result<Self, &'static str> {
        if header.reserved != 0 {
            return Err("header::reserved checksum is non-zero");
        }
        let addr = header as *const _ as usize;
        let offset_start = addr + core::mem::size_of::<Multiboot2Header>();
        let offset_end = addr + (header.total_reserved as usize);
        Ok(Self {
            current: offset_start as *const u8,
            end: offset_end as *const u8,
            _phantom: PhantomData::<&'a ()>,
        })
    }
}

impl<'a> Iterator for TagIter<'a> {
    type Item = &'a RawTag;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current >= self.end {
            return None;
        }

        let tag = unsafe { &*(self.current as *const RawTag) };

        if tag.type_ == 0 {
            return None;
        }

        let size = (tag.size + 7) & !7;
        self.current = unsafe { self.current.add(size as usize) };

        Some(tag)
    }
}

#[repr(C)]
pub struct Multiboot2Header {
    pub total_reserved: u32,
    pub reserved: u32,
}

#[repr(C)]
pub struct RawTag {
    pub type_: u32,
    pub size: u32,
}

impl Debug for Multiboot2Header {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Multiboot2Header")
            .field(
                "total_reserved",
                &format_args!("0x{:x}", self.total_reserved),
            )
            .field("reserved", &self.reserved)
            .finish()
    }
}

impl Debug for RawTag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RawTag")
            .field("type", &format_args!("{:?}", self.type_))
            .field("size", &format_args!("0x{:x}", &self.size))
            .finish()
    }
}

pub unsafe fn load<'a>(header: &'a Multiboot2Header) -> Result<Multiboot2Info<'a>, &'static str> {
    Multiboot2Info::from_header(header).load_iter(TagIter::from_header(header)?)
}
