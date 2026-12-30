# MicroDOSL — Handoff

This document is for the next agent/session to continue work without losing context.

## Project summary

**MicroDOSL** is a minimal bare-metal x86 operating system/kernel written in Rust (`no_std`, `no_main`), booted via Multiboot1 (QEMU `-kernel` or GRUB BIOS disk image). It includes a graphical desktop, mouse/keyboard input, a simple in-memory FAT12 filesystem, a Linux-like shell/init feel, and a bootable raw disk image builder.

- Repo: `https://github.com/Rel1ks1/MicroDOSL` (private)
- Branch: `master` (tracks `origin/master`)
- Last pushed commit: `1dc4d75 Initial MicroDOSL OS project`
- OS target: `i686-unknown-none`
- Toolchain: Rust nightly (`rust-toolchain.toml`)

## Current status (working)

The project currently builds and boots.

### Implemented
- **Boot/entry:** Multiboot1 header + 32-bit entry (`_start32`) -> Rust `rust_main` (`src/main.rs`, `linker.ld`).
- **Init (systemd-like style):** boot stages/service status messages (`src/init.rs`), `initctl` command.
- **GDT / rings:** GDT with ring 0 and ring 3 segments loaded; `rings` command shows current CPL (`src/gdt.rs`).
- **Graphics:** VBE 800x600x32 framebuffer via Bochs VBE ports, software rendering to backbuffer, `copy_nonoverlapping` present, cursor save/restore on front buffer (no full scene redraw on mouse move) (`src/graphics.rs`).
- **GUI desktop:** login screen (`root` / `root`) then desktop with taskbar, icons, windows (`src/desktop.rs`).
- **Input:** PS/2 keyboard + PS/2 mouse polling (`src/keyboard.rs`, `src/mouse.rs`, `src/ports.rs`).
- **Filesystem:** in-memory FAT12 RAM disk formatted at boot (BPB/FAT/root dir/file read/create) (`src/fs.rs`).
- **Files app:** shows FAT12 root entries, allows creating a new file by typing name + Enter (`src/desktop.rs`).
- **Terminal app:** commands: `help`, `clear`, `about`, `uname`, `ls/dir`, `cat/type`, `echo`, `calc`, `time`, `whoami`, `pwd`, `api`, `cpuinfo`, `lspci`, `hwinfo`, `gpuinfo`, `rings`, `initctl`, `tar ...`, `reboot`, `shutdown`.
- **Hardware info:** CPUID + PCI scan (`src/hw.rs`).
- **Kernel API module:** basic API (`src/api.rs`, syscall IDs defined, no `int 0x80` handler wired yet).
- **Archive demo:** embedded tar + `tar ls` / `tar cat <path>` (`src/archive.rs`).
- **Boot image:** GRUB BIOS bootable raw disk image builder (`tools/make_disk_image.sh`, `tools/make_fat16_image.py`) produces `build/microdosl.img`.
- **Own bootloader source:** minimal stage1 MBR source (`boot/stage1.asm`) (not the default boot path).

## Build / run (important)

The shell on this machine may be `fish`. `source ~/.cargo/env` fails in fish.

```fish
# fish
set -gx PATH $HOME/.cargo/bin $PATH
cd /home/user/Документы/Project
cargo +nightly build
```

```bash
# bash/zsh
source ~/.cargo/env
cd /home/user/Документы/Project
cargo +nightly build
```

### Run (QEMU, kernel direct)
```bash
qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os
```

### Build + run BIOS disk image (GRUB)
```bash
bash tools/make_disk_image.sh
qemu-system-x86_64 -drive format=raw,file=build/microdosl.img
```

### Real hardware (BIOS/USB)
```bash
sudo dd if=build/microdosl.img of=/dev/sdX bs=4M status=progress conv=fsync
```
**Be careful with device name.**

## Code map

- `src/main.rs` - kernel entry, module wiring, panic handler
- `src/init.rs` - boot/init sequence (systemd-like status)
- `src/gdt.rs` - GDT setup (ring0/ring3), current ring
- `src/graphics.rs` - VBE framebuffer, drawing primitives, text, cursor, present
- `src/desktop.rs` - login screen, desktop UI, windows/apps, terminal, command handling
- `src/fs.rs` - in-memory FAT12 implementation
- `src/hw.rs` - CPUID + PCI scan + RTC helper
- `src/api.rs` - kernel API functions/constants
- `src/archive.rs` - embedded tar demo + parser
- `src/mouse.rs` - PS/2 mouse init/poll
- `src/keyboard.rs` - scancode decode
- `src/ports.rs` - port I/O
- `src/serial.rs` - COM1 debug output
- `src/font.rs` - bitmap font
- `src/icons.rs` - bitmap desktop icons
- `src/vga_buffer.rs` - legacy VGA text helpers/macros (still present)
- `src/shell.rs` - old text shell (legacy, not used by `main.rs`)
- `src/framebuffer.rs` - legacy/unused file present in repo (check before using)
- `boot/stage1.asm` - custom MBR stage1 source (minimal)
- `tools/make_disk_image.sh` - builds bootable GRUB disk image
- `tools/make_fat16_image.py` - creates FAT16 partition image layout

## Known limitations / technical debt

- **No real process/userland:** no scheduler, no user processes, no ELF loader.
- **No real `int 0x80` syscall dispatcher/IDT:** API IDs exist, but syscall interrupt handler is not implemented.
- **Ring 3 not used for user programs:** GDT has ring3 segments only.
- **FAT12 is in-memory only:** created at boot, changes are lost on reboot.
- **No persistent disk filesystem driver in OS:** disk image builder creates FAT16 for boot on host; OS itself does not mount disk FAT partitions.
- **No ATA/AHCI driver for real disk I/O inside OS.**
- **No networking.**
- **Terminal has limited history/scrollback UI** (no PgUp/PgDn scrollback yet).
- **Input is polling-based** (no IDT/IRQs).
- **Graphics are software-rendered** via VBE LFB (no GPU acceleration).
- **`src/framebuffer.rs` and `src/shell.rs` appear legacy/unused**; verify before refactor/removal.
- **Build warnings are suppressed** in `.cargo/config.toml` (`-Awarnings`) for speed; re-enable when stabilizing.

## Recommended next steps (priority)

1. **Stabilize/cleanup**
   - Remove or integrate legacy files (`src/shell.rs`, `src/framebuffer.rs`) after confirming unused.
   - Re-enable warnings and fix real warnings.
   - Add small `make`/just commands for build/run/image.

2. **Input/terminal UX**
   - Add terminal scrollback (`PgUp/PgDn`) and command history (`Up/Down`).
   - Improve text wrapping and cursor behavior.

3. **Filesystem**
   - Add `rm`, `mkdir` (if directories added), `write` command.
   - Persist files to disk (ATA PIO + FAT16/12 on disk) instead of RAM-only.

4. **Kernel architecture**
   - Add IDT + IRQs + timer.
   - Implement `int 0x80` syscall handler wired to `src/api.rs`.
   - Add basic task scheduler and ring3 usermode demo process.

5. **Bootloader/hardware**
   - Improve custom bootloader (`boot/stage1.asm`) from stub to real loader (or keep GRUB as primary).
   - Expand hardware detection (memory map via multiboot info, PCI class names, storage controllers).

## Environment notes (this machine)

- Linux (Debian trixie), QEMU installed.
- `gh` is installed and authenticated as `Rel1ks1`.
- Git is configured locally in this repo for commits.
- No sudo password available in agent shell sessions (but user may run sudo manually).

## Quick verification checklist

```bash
set -gx PATH $HOME/.cargo/bin $PATH
cd /home/user/Документы/Project
cargo +nightly build
bash tools/make_disk_image.sh
qemu-system-x86_64 -drive format=raw,file=build/microdosl.img
```

Expected: boots into MicroDOSL login screen (graphical), then desktop with working mouse/keyboard/terminal/files/apps.
