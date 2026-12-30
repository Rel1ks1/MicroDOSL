BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov esi, [esp]      ; argc
    cmp esi, 2
    jb .usage
    mov edi, [esp+8]    ; argv[1] = "<file> <text>"

    ; parse filename
    ; skip spaces
.skip:
    mov al, [edi]
    cmp al, ' '
    jne .fn
    inc edi
    jmp .skip
.fn:
    xor ecx, ecx
.nlen:
    mov al, [edi+ecx]
    cmp al, 0
    je .bad
    cmp al, ' '
    je .ngot
    inc ecx
    cmp ecx, 64
    jb .nlen
.ngot:
    mov [name_len], ecx
    ; copy filename
    xor ebx, ebx
.cfn:
    cmp ebx, ecx
    jge .fnend
    mov al, [edi+ebx]
    mov [namebuf+ebx], al
    inc ebx
    jmp .cfn
.fnend:
    mov byte [namebuf+ebx], 0
    ; edi -> start of text (skip space)
    add edi, ecx
.skip2:
    mov al, [edi]
    cmp al, ' '
    jne .txt
    inc edi
    jmp .skip2
.txt:
    mov ebp, edi
    ; copy text to buffer and append newline
    xor ecx, ecx
.copy:
    mov al, [ebp+ecx]
    cmp al, 0
    je .cend
    mov [databuf+ecx], al
    inc ecx
    cmp ecx, 500
    jb .copy
.cend:
    mov byte [databuf+ecx], 10
    inc ecx
    mov [data_len], ecx

    mov dword [params], databuf
    mov eax, [data_len]
    mov [params+4], eax

    mov eax, SYS_WRITE_FILE
    mov ebx, namebuf
    mov ecx, [name_len]
    mov edx, params
    int 0x80
    cmp eax, 0
    jne .fail
    PUTS_PTRLEN okmsg, okmsg_len
    EXIT 0
.usage:
    PUTS_PTRLEN usage, usage_len
    EXIT 1
.bad:
    PUTS_PTRLEN usage, usage_len
    EXIT 1
.fail:
    PUTS_PTRLEN failmsg, failmsg_len
    EXIT 2

section .rodata
usage: db "usage: write <file> <text>",10
usage_len equ $-usage
failmsg: db "write failed",10
failmsg_len equ $-failmsg
okmsg: db "ok",10
okmsg_len equ $-okmsg

section .bss
name_len: resd 1
data_len: resd 1
params: resd 2
namebuf: resb 64
databuf: resb 512
