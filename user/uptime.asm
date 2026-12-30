BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov eax, SYS_GET_TICKS
    xor ebx, ebx
    xor ecx, ecx
    xor edx, edx
    int 0x80
    ; eax = ticks (100Hz)
    xor edx, edx
    mov ecx, 100
    div ecx             ; eax=secs, edx=hundredths
    push edx
    push eax

    PUTS_PTRLEN prefix, prefix_len

    pop eax             ; secs
    call print_dec

    PUTS_PTRLEN dot, dot_len

    pop eax             ; hundredths
    cmp eax, 10
    jae .two
    ; leading zero
    push eax
    PUTS_PTRLEN zero, 1
    pop eax
.two:
    call print_dec
    PUTS_PTRLEN suffix, suffix_len
    EXIT 0

; print decimal in EAX
print_dec:
    mov ecx, 10
    mov edi, numend
    mov byte [edi], 0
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
prefix: db "uptime: "
prefix_len equ $-prefix
dot: db "."
dot_len equ $-dot
zero: db "0"
suffix: db "s",10
suffix_len equ $-suffix

section .bss
numbuf: resb 16
numend:
