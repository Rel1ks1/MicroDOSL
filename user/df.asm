BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov eax, SYS_DF
    mov ebx, info
    xor ecx, ecx
    xor edx, edx
    int 0x80

    PUTS_PTRLEN usedm, usedm_len
    mov eax, [info]
    call print_dec_nl

    PUTS_PTRLEN totalm, totalm_len
    mov eax, [info+4]
    call print_dec_nl

    PUTS_PTRLEN freem, freem_len
    mov eax, [info+4]
    sub eax, [info]
    call print_dec_nl
    EXIT 0

print_dec_nl:
    push eax
    call print_dec
    PUTS_PTRLEN nl, 1
    pop eax
    ret

print_dec:
    mov ecx, 10
    mov edi, numend
    cmp eax, 0
    jne .loop
    dec edi
    mov byte [edi], '0'
    jmp .out
.loop:
    xor edx, edx
    div ecx
    add dl, '0'
    dec edi
    mov [edi], dl
    test eax, eax
    jne .loop
.out:
    mov eax, SYS_PUTS
    mov ebx, edi
    mov ecx, numend
    sub ecx, edi
    int 0x80
    ret

section .rodata
usedm: db "used bytes: "
usedm_len equ $-usedm
totalm: db "total bytes: "
totalm_len equ $-totalm
freem: db "free bytes: "
freem_len equ $-freem
nl: db 10

section .bss
info: resd 2
numbuf: resb 16
numend:
