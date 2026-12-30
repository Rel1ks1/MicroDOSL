# MicroDOSL

A minimal graphical x86 operating system written in Rust (`no_std`, bare metal, i686 protected mode).

> For continuation/handoff details, see [HANDOFF.md](./HANDOFF.md).

## Current architecture

- **Kernel:** Rust `no_std` / `no_main`, Multiboot1 entry, GDT+TSS, IDT, PIC remap, PIT 100Hz.
- **Multitasking:** preemptive scheduler (timer IRQ), kernel task + idle task + user tasks.
- **User/kernel isolation:** paging enabled (CR3 per task). ELF user processes run in **Ring 3** with strict address spaces: kernel identity map (0..16MB) and LFB are **supervisor-only**; user mappings are ELF PT_LOAD segments + user stack.
- **Syscalls:** `int 0x80` API (`src/api.rs`) with user-buffer validation (`0x4000_0000..0xC000_0000` for user pointers).
- **Filesystem/storage:** ATA PIO driver + persistent **FAT12** disk image (`build/fs.img`), loaded/synced by the OS.
- **Userland:** ELF32 loader (`src/elf.rs`) with SysV i386 stack setup (`argc/argv`). External `.elf` utilities are stored on the FAT12 disk and auto-run from the terminal.
- **GUI:** VBE 800x600x32 framebuffer desktop, login screen, terminal window, PS/2 keyboard/mouse (IRQ-driven).

## Build

```bash
# bash/zsh
source ~/.cargo/env

# fish
set -gx PATH $HOME/.cargo/bin $PATH

cargo +nightly build
# or
make build
```

## Run in QEMU

Direct kernel boot (no persistent disk attached):

```bash
make run
# qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os
```

Build persistent FAT12 disk image and boot with ATA disk attached (recommended for ELF apps / FS persistence):

```bash
make fs-image
make run-fs
# qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os \
#   -drive file=build/fs.img,format=raw,if=ide,index=0,media=disk
```

## Bootable GRUB BIOS image (optional)

```bash
make image
make run-image
# produces build/microdosl.img
```

Write to a USB drive (real BIOS hardware, **check device name carefully**):

```bash
sudo dd if=build/microdosl.img of=/dev/sdX bs=4M status=progress conv=fsync
```

## Login

- Username: `root`
- Password: `root`

## Terminal commands

Kernel-resident commands:

- `help`, `clear`, `reboot`, `shutdown`, `exec <file.elf> [args]`

Disk ELF commands (auto-run as `<NAME>.ELF` from FAT12 root):

- `hello`
- `sysinfo`
- `cat <file>`
- `ls`
- `write <file> <text>`
- `rm <file>`
- `stat <file>`
- `df`
- `uptime`
- `time`
- `calc <a> <op> <b>`
- `pftest` (negative test: user-mode read of kernel address should trigger `#PF` and kill the task)

Examples:

```text
hello
sysinfo
ls
write t.txt hello
cat t.txt
stat t.txt
df
calc 2 + 3
pftest
```

## Project layout

- `src/` — kernel (boot/init, GDT/IDT, paging, scheduler, syscalls, ATA/FAT, ELF loader, desktop)
- `user/` — userland ELF sources (`*.asm`, `lib.inc`, `linker.ld`)
- `tools/` — disk/image builders (`make_fs_image.py`, GRUB image scripts)
- `linker.ld` — kernel linker script
- `Makefile` — build/run targets

## Notes

- This is an educational bare-metal project.
- The OS currently boots into a kernel-owned desktop/terminal; commands run as isolated Ring 3 ELF processes via syscalls.
- FAT12 persistence is provided by the attached ATA disk image (`build/fs.img`) in the `run-fs` flow.
