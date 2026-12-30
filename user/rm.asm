BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov esi, [esp]
    cmp esi, 2
    jb .usage
    mov edi, [esp+8]
    xor ecx, ecx
.slen:
    cmp byte [edi+ecx], 0
    je .got
    inc ecx
    cmp ecx, 64
    jb .slen
.got:
    mov eax, SYS_DELETE_FILE
    mov ebx, edi
    ; ecx name len
    xor edx, edx
    int 0x80
    cmp eax, 0
    jne .nf
    PUTS_PTRLEN okmsg, okmsg_len
    EXIT 0
.usage:
    PUTS_PTRLEN usage, usage_len
    EXIT 1
.nf:
    PUTS_PTRLEN nf, nf_len
    EXIT 2

section .rodata
usage: db "usage: rm <file>",10
usage_len equ $-usage
nf: db "file not found",10
nf_len equ $-nf
okmsg: db "deleted",10
okmsg_len equ $-okmsg
