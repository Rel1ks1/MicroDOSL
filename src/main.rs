#![no_std]
#![no_main]

mod api;
mod ata;
mod archive;
mod desktop;
mod elf;
mod events;
mod font;
mod fs;
mod gdt;
mod graphics;
mod hw;
mod icons;
mod idt;
mod init;
mod keyboard;
mod mouse;
mod paging;
mod ports;
mod sched;
mod serial;
mod sync;
mod userapps;
mod usermode;
mod vga_buffer;

use core::panic::PanicInfo;

core::arch::global_asm!(
    r#"
    .section .multiboot_header, "a"
    .align 4
    /* Multiboot1 header (for QEMU -kernel) */
    .long 0x1BADB002
    .long 0x00000003            /* align + meminfo */
    .long -(0x1BADB002 + 0x00000003)

    .section .bss, "aw", @nobits
    .align 16
    .global stack_top
stack_bottom:
    .skip 65536
stack_top:

    .section .text
    .code32
    .global _start32
_start32:
    mov $stack_top, %esp
    call rust_main
.halt:
    hlt
    jmp .halt
"#,
    options(att_syntax)
);

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> ! {
    let _status = init::run();
    desktop::run();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    crate::serial::_print(format_args!("\nKERNEL PANIC: {}\n", info));
    loop {
        core::hint::spin_loop();
    }
}
