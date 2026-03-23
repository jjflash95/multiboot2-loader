use core::ptr::addr_of;

pub trait StrContainer: Sized {
    fn str_length(&self) -> usize;

    fn str_start(&self) -> usize {
        addr_of!(*self) as usize
    }

    fn str_load(&self) -> &str {
        let bytes = unsafe {
            core::slice::from_raw_parts(
                (self.str_start() + core::mem::size_of::<Self>()) as *const u8,
                self.str_length() - 1,
            )
        };
        core::str::from_utf8(bytes).unwrap_or("<invalid-utf8>")
    }
}
