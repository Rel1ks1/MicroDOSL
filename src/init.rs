use crate::fs;
use crate::graphics::{self, *};
use crate::mouse;
use crate::serial;

pub struct BootStatus {
    pub graphics_ok: bool,
    pub mouse_ok: bool,
    pub fs_ok: bool,
}

pub fn run() -> BootStatus {
    serial::init();
    serial_log("MicroDOSL init: starting\n");

    graphics::init();
    draw_boot_screen("Initializing graphics...", 0);
    serial_log("[OK] graphics\n");

    draw_boot_screen("Loading GDT (ring 0/3)...", 1);
    crate::gdt::init();
    serial_log("[OK] gdt/rings\n");

    draw_boot_screen("Initializing PS/2 mouse...", 2);
    mouse::init();
    serial_log("[OK] mouse\n");

    draw_boot_screen("Mounting FAT12 filesystem...", 3);
    fs::init();
    serial_log("[OK] fat12\n");

    draw_boot_screen("Starting systemd-like services...", 4);
    serial_log("[OK] microdosl-init.target\n");

    draw_boot_screen("Starting login service...", 5);
    serial_log("[OK] init complete\n");

    // small delay so user sees boot screen
    for _ in 0..5_000_000 {
        core::hint::spin_loop();
    }

    BootStatus { graphics_ok: true, mouse_ok: true, fs_ok: true }
}

fn serial_log(s: &str) {
    crate::serial::_print(format_args!("{}", s));
}

fn draw_boot_screen(status: &str, step: usize) {
    graphics::clear(0x0F172A);
    graphics::draw_text_scaled(180, 120, "MicroDOSL", 0xE5E7EB, 4);
    graphics::draw_text(220, 190, "Minimal Disk Operating System in Rust", 0x93C5FD, None);

    let items = [
        "serial      : ready",
        "graphics    : VBE 800x600x32",
        "mouse       : PS/2",
        "filesystem  : FAT12 (RAM disk)",
        "login       : pending",
    ];

    let mut y = 260i32;
    let mut i = 0usize;
    while i < items.len() {
        let color = if i < step + 1 { 0x86EFAC } else { 0x9CA3AF };
        let prefix = if i < step + 1 { "[OK] " } else { "[..] " };
        // draw prefix
        graphics::draw_text(220, y, prefix, color, None);
        graphics::draw_text(260, y, items[i], color, None);
        y += 24;
        i += 1;
    }

    graphics::fill_rect(180, 420, 440, 18, 0x1F2937);
    graphics::draw_rect(180, 420, 440, 18, 0x64748B);
    let progress = ((step + 1) * 100 / 5) as i32;
    let w = (440 - 4) * progress / 100;
    graphics::fill_rect(182, 422, w, 14, 0x3B82F6);
    graphics::draw_text(180, 450, status, 0xCBD5E1, None);
    graphics::draw_text(180, 520, "MicroDOSL init system v0.4", 0x64748B, None);

    graphics::present();
}
