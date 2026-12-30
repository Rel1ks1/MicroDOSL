BITS 32
global _start

section .text
_start:
    mov esi, [esp]      ; argc
    cmp esi, 2
    jb .usage
    mov edi, [esp+8]    ; argv[1]

    ; compute strlen(argv[1])
    xor ecx, ecx
.strlen:
    cmp byte [edi+ecx], 0
    je .gotlen
    inc ecx
    cmp ecx, 64
    jb .strlen
.gotlen:
    mov [name_len], ecx
    mov dword [params], filebuf
    mov dword [params+4], 1024

    ; SYS_READ_FILE (3): ebx=name_ptr, ecx=name_len, edx=params_ptr
    mov eax, 3
    mov ebx, edi
    mov ecx, [name_len]
    mov edx, params
    int 0x80
    cmp eax, 0xFFFFFFFF
    je .notfound

    ; eax = bytes read
    mov ecx, eax
    mov eax, 7
    mov ebx, filebuf
    int 0x80

    mov eax, 6
    xor ebx, ebx
    int 0x80

.usage:
    mov eax, 7
    mov ebx, usage
    mov ecx, usage_len
    int 0x80
    mov eax, 6
    mov ebx, 1
    int 0x80

.notfound:
    mov eax, 7
    mov ebx, nf
    mov ecx, nf_len
    int 0x80
    mov eax, 6
    mov ebx, 2
    int 0x80

.hang: jmp .hang

section .rodata
usage: db "usage: cat <file>", 10
usage_len equ $ - usage
nf: db "file not found", 10
nf_len equ $ - nf

section .bss
name_len: resd 1
params: resd 2
filebuf: resb 1024
