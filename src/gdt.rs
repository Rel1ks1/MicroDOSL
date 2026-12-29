#[repr(C, packed)]
struct GdtPtr {
    limit: u16,
    base: u32,
}

#[repr(C, align(8))]
struct Gdt {
    entries: [u64; 5],
}

static mut GDT: Gdt = Gdt { entries: [0; 5] };
static mut GDT_PTR: GdtPtr = GdtPtr { limit: 0, base: 0 };

fn entry(base: u32, limit: u32, access: u8, flags: u8) -> u64 {
    let mut e: u64 = 0;
    e |= (limit as u64) & 0xFFFF;
    e |= ((base as u64) & 0xFFFFFF) << 16;
    e |= (access as u64) << 40;
    e |= (((limit >> 16) as u64) & 0x0F) << 48;
    e |= ((flags as u64) & 0x0F) << 52;
    e |= (((base >> 24) as u64) & 0xFF) << 56;
    e
}

pub fn init() {
    unsafe {
        GDT.entries[0] = 0;
        // kernel code/data (ring 0)
        GDT.entries[1] = entry(0, 0xFFFFF, 0x9A, 0xC); // code
        GDT.entries[2] = entry(0, 0xFFFFF, 0x92, 0xC); // data
        // user code/data (ring 3)
        GDT.entries[3] = entry(0, 0xFFFFF, 0xFA, 0xC); // code
        GDT.entries[4] = entry(0, 0xFFFFF, 0xF2, 0xC); // data

        GDT_PTR.limit = (core::mem::size_of::<Gdt>() - 1) as u16;
        GDT_PTR.base = core::ptr::addr_of!(GDT) as u32;

        let ptr = core::ptr::addr_of!(GDT_PTR) as u32;
        core::arch::asm!(
            "lgdtl ({0})",
            "mov $0x10, %ax",
            "mov %ax, %ds",
            "mov %ax, %es",
            "mov %ax, %fs",
            "mov %ax, %gs",
            "mov %ax, %ss",
            "ljmp $0x08, $2f",
            "2:",
            in(reg) ptr,
            out("eax") _,
            options(att_syntax)
        );
    }
}

pub fn current_ring() -> u16 {
    let cs: u16;
    unsafe { core::arch::asm!("mov {0:x}, cs", out(reg) cs); }
    cs & 0x3
}
