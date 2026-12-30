# MicroDOSL

A minimal graphical operating system (kernel) written in Rust for `i686` (x86 protected mode).

> For continuation/handoff details, see [HANDOFF.md](./HANDOFF.md).

## Features

- MicroDOSL init system (boot stages + service startup)
- Graphical login screen (default: `root` / `root`)
- Graphical desktop with bitmap icons, windows, and taskbar
- VBE graphics mode (800x600x32)
- PS/2 mouse (cursor save/restore, no full-scene redraw on mouse move) and PS/2 keyboard
- In-memory FAT12 filesystem (boot sector, FAT tables, root directory, file read)
- Terminal commands: `help`, `clear`, `about`, `uname`, `ls/dir`, `cat/type`, `echo`, `calc`, `time`, `whoami`, `pwd`, `reboot`, `shutdown`
- Bootable disk image builder for real BIOS hardware (GRUB + raw MBR image)

## Build (kernel)

```bash
# bash/zsh
source ~/.cargo/env

# fish
set -gx PATH $HOME/.cargo/bin $PATH

cargo +nightly build
```

## Run in QEMU

```bash
qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os
```

## Build bootable disk image (real hardware / BIOS)

```bash
bash tools/make_disk_image.sh
```

This creates `build/microdosl.img` (MBR + FAT16 partition + GRUB + MicroDOSL kernel).

Run the image in QEMU:

```bash
qemu-system-x86_64 -drive format=raw,file=build/microdosl.img
```

Write to a USB drive (real hardware, **check the device name carefully**):

```bash
sudo dd if=build/microdosl.img of=/dev/sdX bs=4M status=progress conv=fsync
```

## Login

- Username: `root`
- Password: `root`

## Notes

- FAT12 is implemented as an in-memory RAM disk formatted at boot.
- The bootable disk image uses GRUB (i386-pc) to load the Multiboot kernel on BIOS hardware.
- This is an educational bare-metal project.
