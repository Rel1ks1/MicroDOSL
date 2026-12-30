BITS 32
global _start
%include "user/lib.inc"

section .text
_start:
    mov eax, SYS_LIST_FILES
    mov ebx, dirbuf
    mov ecx, 32
    xor edx, edx
    int 0x80
    cmp eax, 0
    jle .empty
    mov [count], eax
    xor esi, esi
.loop:
    cmp esi, [count]
    jge .done
    ; entry = dirbuf + esi*16
    mov eax, esi
    shl eax, 4
    lea edi, [dirbuf + eax]

    ; build line: "  NAME    SIZE bytes"
    mov edx, linebuf
    mov byte [edx], ' '
    mov byte [edx+1], ' '
    add edx, 2
    ; name 8
    mov ecx, 0
.name:
    cmp ecx, 8
    jge .ext
    mov al, [edi+ecx]
    cmp al, ' '
    je .ext
    mov [edx], al
    inc edx
    inc ecx
    jmp .name
.ext:
    ; check ext
    mov al, [edi+8]
    cmp al, ' '
    je .pad
    mov byte [edx], '.'
    inc edx
    mov ecx, 8
.extl:
    cmp ecx, 11
    jge .pad
    mov al, [edi+ecx]
    cmp al, ' '
    je .pad
    mov [edx], al
    inc edx
    inc ecx
    jmp .extl
.pad:
    ; pad to column 20
.padl:
    mov eax, edx
    sub eax, linebuf
    cmp eax, 20
    jge .size
    mov byte [edx], ' '
    inc edx
    jmp .padl
.size:
    ; size is u32 at offset 12
    mov eax, [edi+12]
    push edx
    call append_dec ; appends to EDX, returns new EDX
    pop ebx
    ; append " bytes"
    mov ecx, suffix
    mov ebx, suffix_len
.copy:
    test ebx, ebx
    jz .print
    mov al, [ecx]
    mov [edx], al
    inc ecx
    inc edx
    dec ebx
    jmp .copy
.print:
    mov byte [edx], 10
    inc edx
    mov eax, SYS_PUTS
    mov ebx, linebuf
    mov ecx, edx
    sub ecx, linebuf
    int 0x80

    inc esi
    jmp .loop

.empty:
    PUTS_PTRLEN emptymsg, emptymsg_len
.done:
    EXIT 0

; append decimal of EAX to buffer at EDX, return EDX = new end
append_dec:
    push esi
    push edi
    mov esi, edx        ; save start? no, need to append
    mov ecx, 10
    mov edi, numtmp_end
    cmp eax, 0
    jne .dloop
    dec edi
    mov byte [edi], '0'
    jmp .dout
.dloop:
    xor edx, edx
    div ecx
    add dl, '0'
    dec edi
    mov [edi], dl
    test eax, eax
    jne .dloop
.dout:
    ; copy to ESI (original EDX)
    mov eax, numtmp_end
    sub eax, edi        ; len
    mov ecx, eax
.copyd:
    test ecx, ecx
    jz .dret
    mov al, [edi]
    mov [esi], al
    inc edi
    inc esi
    dec ecx
    jmp .copyd
.dret:
    mov edx, esi
    pop edi
    pop esi
    ret

section .rodata
suffix: db " bytes"
suffix_len equ $-suffix
emptymsg: db "(empty)",10
emptymsg_len equ $-emptymsg

section .bss
dirbuf: resb 512
linebuf: resb 80
numtmp: resb 16
numtmp_end:
count: resd 1
