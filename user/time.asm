BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov eax, SYS_GET_TIME
    xor ebx, ebx
    xor ecx, ecx
    xor edx, edx
    int 0x80
    ; eax packed hh:mm:ss in bytes (hh<<16 | mm<<8 | ss)
    mov ebx, eax
    shr eax, 16
    and eax, 0xFF
    call put2
    PUTS_PTRLEN colon, 1
    mov eax, ebx
    shr eax, 8
    and eax, 0xFF
    call put2
    PUTS_PTRLEN colon, 1
    mov eax, ebx
    and eax, 0xFF
    call put2
    PUTS_PTRLEN nl, 1
    EXIT 0

put2:
    xor edx, edx
    mov ecx, 10
    div ecx          ; al=tens, dl=ones (eax small)
    add al, '0'
    add dl, '0'
    mov [buf], al
    mov [buf+1], dl
    mov eax, SYS_PUTS
    mov ebx, buf
    mov ecx, 2
    int 0x80
    ret

section .rodata
colon: db ":"
nl: db 10

section .bss
buf: resb 2
