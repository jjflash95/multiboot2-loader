
```rust
#[unsafe(no_mangle)]
pub extern "C" fn _kernel_start(mb2_info_addr: usize, mb_magic_n: usize) {
    // after initializing vga graphics

    if mb_magic_n != multiboot2::MAGIC_NUM {
        panic!("multiboot2 magic number mismatch");
    }

    let bootinfo = unsafe { multiboot2::load(&*(mb2_info_addr as *const Multiboot2Header)) }
        .expect("failed to load bootinfo");

    let elf_sections = bootinfo
        .elf_sections()
        .expect("missing kernel sections tag");

    let (kernel_start, kernel_end) = (
        elf_sections.min_addr().unwrap(),
        elf_sections.max_addr().unwrap(),
    );

    println!("kernel lives at:\n          0x{:x}\n          0x{:x}", kernel_start, kernel_end);

    let forbidden_areas = &[
        MemArea::new(kernel_start, kernel_end),
        MemArea::new(bootinfo.start_addr(), bootinfo.end_addr()),
    ];

    let memareas = bootinfo.mmap().expect("no mmap tag found").entries();
    println!("memareas: {:?}", memareas);
}
```
