ENTRY(_start32)

PHDRS
{
    load    PT_LOAD FLAGS(7);
    note    PT_NOTE FLAGS(4);
}

SECTIONS
{
    . = 1M;

    .boot ALIGN(8) :
    {
        KEEP(*(.multiboot_header))
    } :load

    .text ALIGN(4K) :
    {
        *(.text .text.*)
    } :load

    .rodata ALIGN(4K) :
    {
        *(.rodata .rodata.*)
    } :load

    .note ALIGN(4) :
    {
        *(.note .note.*)
    } :load :note

    .data ALIGN(4K) :
    {
        *(.data .data.*)
    } :load

    .bss ALIGN(4K) :
    {
        *(COMMON)
        *(.bss .bss.*)
    } :load
}
