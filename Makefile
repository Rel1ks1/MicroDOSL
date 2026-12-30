PATH := $(HOME)/.cargo/bin:$(PATH)

.PHONY: build run image fs-image run-image clean fmt check

build:
	cargo +nightly build

release:
	cargo +nightly build --release

run: build
	qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os

fs-image:
	python3 tools/make_fs_image.py

image:
	bash tools/make_disk_image.sh

run-image: image
	qemu-system-x86_64 -drive format=raw,file=build/microdosl.img

# Boot kernel directly but attach persistent ATA data disk (primary master + slave)
run-fs: build fs-image
	qemu-system-x86_64 -kernel target/i686-unknown-none/debug/rust-os -drive file=build/fs.img,format=raw,if=ide,index=0,media=disk

clean:
	cargo clean
	rm -rf build

check:
	cargo +nightly check
