# MicroDOSL — Handoff

This document is for the next agent/session to continue work without losing context.

## Project summary

**MicroDOSL** is a minimal bare-metal x86 operating system/kernel written in Rust (`no_std`, `no_main`) for `i686-unknown-none`, booted via Multiboot1 (QEMU `-kernel` or GRUB BIOS disk image).

- Repo: `https://github.com/Rel1ks1/MicroDOSL` (private)
- Branch: `master`
- Toolchain: Rust nightly (`rust-toolchain.toml`)

## Current status (working)

The project builds (`cargo +nightly build`) and boots in QEMU (`make run-fs`).

### Implemented

- **Boot/entry:** Multiboot1 header + 32-bit entry (`_start32`) -> Rust `rust_main` (`src/main.rs`, `linker.ld`).
- **Init:** boot-stage/service status output (`src/init.rs`).
- **GDT/TSS/rings:** GDT with ring0/ring3 segments + TSS (`src/gdt.rs`).
- **IDT/interrupts/timer:** IDT, PIC remap, PIT 100Hz (IRQ0), exception handlers, IRQ-driven PS/2 keyboard/mouse (`src/idt.rs`).
- **Syscalls:** `int 0x80` dispatcher (`src/api.rs`) with IDs for time/files/info/exec-related services (`SYS_GET_TIME`, `SYS_LIST_FILES`, `SYS_READ_FILE`, `SYS_WRITE_FILE`, `SYS_DELETE_FILE`, `SYS_STAT_FILE`, `SYS_DF`, `SYS_PUTS`, `SYS_EXIT`, `SYS_YIELD`, `SYS_WAIT_EVENT`, etc.). User pointer validation enforces user range `0x4000_0000..0xC000_0000`.
- **Paging / memory isolation:** paging enabled (`src/paging.rs`), kernel PD identity-maps 0..16MB + LFB as **supervisor-only**. Per-task address spaces (`CR3`) are created for ELF user processes; user mappings include ELF PT_LOAD segments and a user stack (`0xBFFFC000..0xC0000000`). `#PF` handler kills faulting user task (kernel survives).
- **Scheduler/tasks:** preemptive scheduler (`src/sched.rs`, timer IRQ), kernel/bootstrap task + idle task + user tasks, context switch via trap frame/ESP, task exit/wait.
- **ELF loader/userland:** ELF32 loader (`src/elf.rs`) loads PT_LOAD segments, creates user PD mappings, builds SysV i386-style initial stack with `argc/argv`. Userland apps are NASM-built ELF binaries (`user/*.asm`, shared `user/lib.inc`).
- **Persistent storage / FAT12:** ATA PIO driver (`src/ata.rs`) + FAT12 filesystem (`src/fs.rs`) backed by attached disk image (`build/fs.img`), loaded at boot and synced on mutations.
- **Desktop/terminal UI:** graphical login (`root/root`) and desktop terminal UI (`src/desktop.rs`) on VBE 800x600x32 framebuffer (`src/graphics.rs`).
- **Command model:**
  - Kernel-resident: `help`, `clear`, `reboot`, `shutdown`, `exec <file.elf> [args]`
  - Auto-run from FAT12 disk: `<cmd> [args]` resolves to `<CMD>.ELF` and runs as isolated Ring 3 process
  - Disk ELF apps (seeded into `build/fs.img`): `hello`, `sysinfo`, `cat`, `ls`, `write`, `rm`, `stat`, `df`, `uptime`, `time`, `calc`, `pftest`
- **Boot image tools:** GRUB BIOS disk image scripts (`tools/make_disk_image.sh`, `tools/make_fat16_image.py`) and persistent FAT12 FS image builder (`tools/make_fs_image.py`).

## Build / run

### Shell setup (fish)

```fish
set -gx PATH $HOME/.cargo/bin $PATH
cd /home/user/Документы/Project
```

### Build

```bash
make build
# or
cargo +nightly build
```

### Run (recommended, with persistent FS image)

```bash
make run-fs
```

This builds the kernel, creates `build/fs.img`, and starts QEMU with:

```bash
qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os \
  -drive file=build/fs.img,format=raw,if=ide,index=0,media=disk
```

### Run (kernel only, no ATA disk attached)

```bash
make run
```

### GRUB BIOS image (optional)

```bash
make image
make run-image
```

## Code map (key files)

- `src/main.rs` — kernel entry/module wiring
- `src/init.rs` — boot/init sequence
- `src/gdt.rs` — GDT/TSS/ring setup
- `src/idt.rs` — IDT, PIC/PIT, IRQs, exceptions, syscall entry
- `src/paging.rs` — paging, frame alloc, user PD/CR3, `#PF`
- `src/sched.rs` — scheduler/tasks/context switch
- `src/api.rs` — syscall IDs/dispatch/validation
- `src/ata.rs` — ATA PIO disk driver
- `src/fs.rs` — FAT12 filesystem (ATA-backed image)
- `src/elf.rs` — ELF32 loader + user stack/argv setup
- `src/desktop.rs` — login/desktop/terminal UI + command dispatch
- `src/graphics.rs` — VBE framebuffer rendering
- `src/keyboard.rs`, `src/mouse.rs`, `src/events.rs` — input/event handling
- `user/*.asm`, `user/lib.inc` — userland ELF apps/shared syscall macros
- `tools/make_fs_image.py` — builds persistent FAT12 image with ELF apps
- `Makefile` — build/run targets

## Known limitations / technical debt

- **Desktop/window manager/login are still kernel-owned** (not a userland shell/GUI process).
- **No real process model beyond basic tasks** (no fork/execve ABI, no process table/IDs exposed as Unix-like API, no signals).
- **ELF loader is minimal** (static ELF32 ET_EXEC, no dynamic linking, no ELF relocations, limited validation).
- **Syscall ABI is simple/custom** (not Linux ABI; limited error model).
- **Filesystem is simple FAT12** (no directories UI beyond root operations, minimal metadata/permissions model).
- **ATA driver is basic PIO** (no IRQ-driven IO/DMA/AHCI, limited device handling).
- **Memory management is basic** (fixed frame pool, identity-map assumptions for low memory).
- **`unsafe_op_in_unsafe_fn` is suppressed** in `.cargo/config.toml` due pervasive `static mut`; refactor would improve safety/clarity.

## Recommended next steps

1. **Userland shell/process model**
   - Move terminal command loop into a userland shell ELF (kernel provides console/syscall services only).
   - Add a small process API (spawn/wait/exit codes, argv/envp conventions).
2. **Filesystem UX / ABI**
   - Add better path handling and directory support; improve error codes.
   - Add more ELF utilities (e.g. `mkdir`, `echo`, `pwd`, `edit`) as disk apps.
3. **Loader/syscall hardening**
   - Expand ELF validation and per-process memory layout controls.
   - Formalize syscall ABI/docs and add negative tests (bad pointers, bad ELF, OOM).
4. **Storage/driver robustness**
   - Improve ATA error handling and support more disk layouts/controllers over time.
5. **GUI/user-mode boundary**
   - Decide long-term model for GUI: kernel compositor + user apps via IPC, or keep kernel desktop and only user apps in terminal.

## Quick verification checklist

```bash
set -gx PATH $HOME/.cargo/bin $PATH
cd /home/user/Документы/Project
cargo +nightly build
make run-fs
```

In QEMU terminal (login `root` / `root`):

```text
ls
hello
sysinfo
write t.txt hello
cat t.txt
stat t.txt
df
calc 2 + 3
pftest
```

Expected: disk ELF commands run in Ring 3, `pftest` triggers `#PF` (user fault) and is killed, shell remains responsive.
