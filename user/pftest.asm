BITS 32
global _start
%include "user/lib.inc"
section .text
_start:
    PUTS_PTRLEN msg, msg_len
    mov eax, [0x00100000] ; kernel address, must fault in strict user PD
    PUTS_PTRLEN bad, bad_len
    EXIT 1
section .rodata
msg: db "pf_test: reading kernel addr 0x00100000 from ring3",10
msg_len equ $-msg
bad: db "pf_test: ERROR no fault",10
bad_len equ $-bad
