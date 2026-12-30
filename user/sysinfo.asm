BITS 32
global _start

section .text
_start:
    ; print title
    mov eax, 7
    mov ebx, msg
    mov ecx, msg_len
    int 0x80

    ; get API version (syscall 4)
    mov eax, 4
    xor ebx, ebx
    xor ecx, ecx
    xor edx, edx
    int 0x80
    ; eax = version number, convert to decimal string
    mov edi, numbuf_end
    mov byte [edi], 10
    dec edi
    mov byte [edi], 0
    mov ecx, 10
    mov ebx, eax
    cmp ebx, 0
    jne .conv
    dec edi
    mov byte [edi], '0'
    jmp .printn
.conv:
    xor edx, edx
    mov eax, ebx
    div ecx
    add dl, '0'
    dec edi
    mov [edi], dl
    mov ebx, eax
    test ebx, ebx
    jne .conv
.printn:
    ; print "API: "
    mov eax, 7
    mov ebx, apip
    mov ecx, apip_len
    int 0x80
    ; print number
    mov eax, 7
    mov ebx, edi
    ; len = numbuf_end - edi
    mov ecx, numbuf_end
    sub ecx, edi
    int 0x80

    ; exit
    mov eax, 6
    xor ebx, ebx
    int 0x80
.hang: jmp .hang

section .rodata
msg: db "SYSINFO.ELF (usermode)", 10
msg_len equ $ - msg
apip: db "API: "
apip_len equ $ - apip

section .bss
numbuf: resb 16
numbuf_end:
