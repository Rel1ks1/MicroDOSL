; MicroDOSL stage1 bootloader (MBR, 16-bit real mode)
; Assembles with: nasm -f bin boot/stage1.asm -o build/stage1.bin
; This is a minimal custom bootloader stage. The default bootable image uses GRUB.

BITS 16
ORG 0x7C00

start:
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7C00
    sti

    mov si, msg
.print:
    lodsb
    test al, al
    jz .halt
    mov ah, 0x0E
    int 0x10
    jmp .print

.halt:
    hlt
    jmp .halt

msg db "MicroDOSL stage1: use GRUB disk image (build/microdosl.img) for full boot.", 0

times 510-($-$$) db 0
dw 0xAA55
