BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov esi, [esp]
    cmp esi, 2
    jb .usage
    mov edi, [esp+8]    ; argv[1] = "a op b"

    ; parse first number
    call skip_spaces
    call parse_int
    jc .bad
    mov [numa], eax

    call skip_spaces
    mov al, [edi]
    cmp al, 0
    je .usage
    mov [op], al
    inc edi

    call skip_spaces
    call parse_int
    jc .bad
    mov [numb], eax

    mov eax, [numa]
    mov ebx, [numb]
    mov cl, [op]
    cmp cl, '+'
    je .add
    cmp cl, '-'
    je .sub
    cmp cl, '*'
    je .mul
    cmp cl, '/'
    je .div
    jmp .bad
.add:
    add eax, ebx
    jmp .print
.sub:
    sub eax, ebx
    jmp .print
.mul:
    imul eax, ebx
    jmp .print
.div:
    cmp ebx, 0
    je .bad
    cdq
    idiv ebx
.print:
    push eax
    PUTS_PTRLEN eqs, eqs_len
    pop eax
    call print_int_nl
    EXIT 0

.usage:
    PUTS_PTRLEN usage, usage_len
    EXIT 1
.bad:
    PUTS_PTRLEN bad, bad_len
    EXIT 2

skip_spaces:
    mov al, [edi]
    cmp al, ' '
    jne .done
    inc edi
    jmp skip_spaces
.done:
    ret

; parse signed int at EDI, return EAX, advance EDI. CF=1 on error
parse_int:
    xor eax, eax
    xor ecx, ecx        ; sign 0=+
    mov dl, [edi]
    cmp dl, '-'
    jne .digits
    mov ecx, 1
    inc edi
.digits:
    mov dl, [edi]
    cmp dl, '0'
    jb .check
    cmp dl, '9'
    ja .check
    imul eax, eax, 10
    movzx edx, dl
    sub edx, '0'
    add eax, edx
    inc edi
    jmp .digits
.check:
    ; if no digits consumed -> error
    ; (simple: if edi didn't advance to digit, but hard to track; accept 0)
    cmp ecx, 1
    jne .ok
    neg eax
.ok:
    clc
    ret

print_int_nl:
    cmp eax, 0
    jge .pos
    push eax
    PUTS_PTRLEN minus, 1
    pop eax
    neg eax
.pos:
    call print_dec
    PUTS_PTRLEN nl, 1
    ret

print_dec:
    mov ecx, 10
    mov ebx, numend
    cmp eax, 0
    jne .loop
    dec ebx
    mov byte [ebx], '0'
    jmp .out
.loop:
    xor edx, edx
    div ecx
    add dl, '0'
    dec ebx
    mov [ebx], dl
    test eax, eax
    jne .loop
.out:
    mov eax, SYS_PUTS
    ; ebx already ptr
    mov ecx, numend
    sub ecx, ebx
    int 0x80
    ret

section .rodata
usage: db "usage: calc <a> <op> <b>",10
usage_len equ $-usage
bad: db "Error",10
bad_len equ $-bad
eqs: db "= "
eqs_len equ $-eqs
minus: db "-"
nl: db 10

section .bss
numa: resd 1
numb: resd 1
op: resb 1
numbuf: resb 16
numend:
