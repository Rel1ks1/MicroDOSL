#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[1/5] Building kernel"
if ! command -v cargo >/dev/null 2>&1; then
  if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
fi
cargo +nightly build

mkdir -p build/boot/grub
cp target/i686-unknown-none/debug/rust-os build/boot/kernel.elf
cp target/i686-unknown-none/debug/rust-os build/boot/microdosl.elf
cp target/i686-unknown-none/debug/rust-os build/vmlinuz-microdosl

cat > build/boot/grub/grub.cfg << 'CFG'
set timeout=0
set default=0
menuentry "MicroDOSL" {
    multiboot /boot/kernel.elf
    boot
}
CFG

cat > build/early.cfg << 'CFG'
set root=(hd0,msdos1)
set timeout=0
set default=0
menuentry "MicroDOSL" {
    multiboot /boot/kernel.elf
    boot
}
CFG

echo "[2/5] Building GRUB core image"
GRUB_PC=/usr/lib/grub/i386-pc
if [ ! -d "$GRUB_PC" ]; then
  echo "grub i386-pc modules not found at $GRUB_PC" >&2
  exit 1
fi

grub-mkimage -O i386-pc -o build/core.img -c build/early.cfg -p "(hd0,msdos1)/boot/grub" \
  biosdisk part_msdos fat normal multiboot

echo "[3/5] Creating raw disk image"
python3 tools/make_fat16_image.py

echo "[4/5] Installing GRUB boot code"
dd if="$GRUB_PC/boot.img" of=build/microdosl.img bs=440 count=1 conv=notrunc >/dev/null 2>&1
dd if=build/core.img of=build/microdosl.img bs=512 seek=1 conv=notrunc >/dev/null 2>&1

echo "[5/5] Done"
echo "Image: build/microdosl.img"
echo "Write to USB (REAL HARDWARE, CAREFUL): sudo dd if=build/microdosl.img of=/dev/sdX bs=4M status=progress conv=fsync"
