BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov esi, [esp]
    cmp esi, 2
    jb .usage
    mov edi, [esp+8]    ; argv[1]

    xor ecx, ecx
.slen:
    cmp byte [edi+ecx], 0
    je .got
    inc ecx
    cmp ecx, 64
    jb .slen
.got:
    mov eax, SYS_STAT_FILE
    mov ebx, edi
    ; ecx = name len
    mov edx, st
    int 0x80
    cmp eax, 0
    jne .nf

    PUTS_PTRLEN smsg, smsg_len
    mov eax, [st]
    call print_dec_nl
    PUTS_PTRLEN cmsg, cmsg_len
    mov eax, [st+4]
    call print_dec_nl
    EXIT 0

.usage:
    PUTS_PTRLEN usage, usage_len
    EXIT 1
.nf:
    PUTS_PTRLEN nf, nf_len
    EXIT 2

print_dec_nl:
    call print_dec
    PUTS_PTRLEN nl, 1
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
usage: db "usage: stat <file>",10
usage_len equ $-usage
nf: db "file not found",10
nf_len equ $-nf
smsg: db "size: "
smsg_len equ $-smsg
cmsg: db "first cluster: "
cmsg_len equ $-cmsg
nl: db 10

section .bss
st: resd 2
numbuf: resb 16
numend:
