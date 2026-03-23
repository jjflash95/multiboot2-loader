use core::fmt::Debug;

use crate::{MultibootTagType, RawTag};
use core::ptr::addr_of;

#[repr(u8)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum FramebufferType {
    Indexed = 0,
    DirectRGB = 1,
    EgaText = 2,
}

impl From<u8> for FramebufferType {
    fn from(value: u8) -> Self {
        match value {
            0 => FramebufferType::Indexed,
            1 => FramebufferType::DirectRGB,
            2 => FramebufferType::EgaText,
            _ => FramebufferType::Indexed,
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct PaletteColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug)]
pub struct IndexedColorInfo {
    pub num_colors: u32,
    pub palette_start: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct DirectRgbColorInfo {
    pub red_field_position: u8,
    pub red_mask_size: u8,
    pub green_field_position: u8,
    pub green_mask_size: u8,
    pub blue_field_position: u8,
    pub blue_mask_size: u8,
}

#[derive(Debug)]
pub enum ColorInfo {
    Indexed(IndexedColorInfo),
    DirectRGB(DirectRgbColorInfo),
    EgaText,
}

pub struct PaletteIterator {
    current: usize,
    end: usize,
}

impl Iterator for PaletteIterator {
    type Item = PaletteColor;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current >= self.end {
            return None;
        }

        let color = unsafe {
            let red = *(self.current as *const u8);
            let green = *((self.current + 1) as *const u8);
            let blue = *((self.current + 2) as *const u8);
            PaletteColor { red, green, blue }
        };

        self.current += 3; // 3 bytes per color
        Some(color)
    }
}

impl IndexedColorInfo {
    pub fn palette(&self) -> PaletteIterator {
        PaletteIterator {
            current: self.palette_start,
            end: self.palette_start + (self.num_colors as usize * 3),
        }
    }
}

#[repr(C)]
pub struct Framebuffer {
    type_: MultibootTagType,
    size: u32,
    pub framebuffer_addr: u64,
    pub framebuffer_pitch: u32,
    pub framebuffer_width: u32,
    pub framebuffer_height: u32,
    pub framebuffer_bpp: u8,
    pub framebuffer_type: FramebufferType,
    pub reserved: u8,
    color_info_ptr: *const u8,
}

impl Debug for Framebuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Framebuffer")
            .field("framebuffer_addr", &format_args!("0x{:x}", self.framebuffer_addr))
            .field("framebuffer_pitch", &self.framebuffer_pitch)
            .field("framebuffer_width", &self.framebuffer_width)
            .field("framebuffer_height", &self.framebuffer_height)
            .field("framebuffer_bpp", &self.framebuffer_bpp)
            .field("framebuffer_type", &self.framebuffer_type)
            .field("color_info", &self.color_info())
            .finish()
    }
}

impl Framebuffer {
    pub fn from_tag(tag: &RawTag) -> &Self {
        unsafe { &*(addr_of!(*tag) as *const Self) }
    }

    pub fn color_info(&self) -> ColorInfo {
        match self.framebuffer_type {
            FramebufferType::Indexed => {
                let num_colors = unsafe { *(self.color_info_ptr as *const u32) };
                let palette_start = self.color_info_ptr as usize + 4;
                ColorInfo::Indexed(IndexedColorInfo {
                    num_colors,
                    palette_start,
                })
            }
            FramebufferType::DirectRGB => {
                let rgb_info = unsafe { *(self.color_info_ptr as *const DirectRgbColorInfo) };
                ColorInfo::DirectRGB(rgb_info)
            }
            FramebufferType::EgaText => ColorInfo::EgaText,
        }
    }
}
