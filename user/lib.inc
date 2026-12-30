; Common userland helpers for MicroDOSL ELF apps (i386, int 0x80 ABI)
; Syscall ABI: eax=id, ebx=a1, ecx=a2, edx=a3, return in eax

%define SYS_GET_TIME   1
%define SYS_LIST_FILES 2
%define SYS_READ_FILE  3
%define SYS_SYSINFO    4
%define SYS_GET_TICKS  5
%define SYS_EXIT       6
%define SYS_PUTS       7
%define SYS_WRITE_FILE 8
%define SYS_DELETE_FILE 9
%define SYS_STAT_FILE  10
%define SYS_DF         11
%define SYS_CLEAR      13

%macro SYSCALL4 4
    mov eax, %1
    mov ebx, %2
    mov ecx, %3
    mov edx, %4
    int 0x80
%endmacro

%macro EXIT 1
    mov eax, SYS_EXIT
    mov ebx, %1
    int 0x80
%%.hang:
    jmp %%.hang
%endmacro

; writes string at EBX, length ECX
%macro PUTS_PTRLEN 2
    mov eax, SYS_PUTS
    mov ebx, %1
    mov ecx, %2
    int 0x80
%endmacro

; expects label: db "...", 0? no, we use len constants
