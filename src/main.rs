#![no_std]
#![no_main]

mod api;
mod archive;
mod desktop;
mod font;
mod fs;
mod gdt;
mod graphics;
mod hw;
mod icons;
mod init;
mod keyboard;
mod mouse;
mod ports;
mod serial;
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
stack_bottom:
    .skip 16384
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
