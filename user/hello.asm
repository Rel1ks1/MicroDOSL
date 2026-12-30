BITS 32
global _start

section .text
_start:
    ; SYS_PUTS (7), arg1=ptr, arg2=len
    mov eax, 7
    mov ebx, msg
    mov ecx, msg_len
    int 0x80

    ; SYS_EXIT (6)
    mov eax, 6
    xor ebx, ebx
    int 0x80

.hang:
    jmp .hang

section .rodata
msg: db "Hello from ELF userland!", 10
msg_len equ $ - msg
