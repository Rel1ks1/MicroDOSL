#[repr(C, packed)]
struct GdtPtr {
    limit: u16,
    base: u32,
}

#[repr(C, align(8))]
struct Gdt {
    entries: [u64; 6], // null, kcode, kdata, ucode, udata, tss
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Tss {
    pub prev_tss: u32,
    pub esp0: u32,
    pub ss0: u32,
    pub esp1: u32,
    pub ss1: u32,
    pub esp2: u32,
    pub ss2: u32,
    pub cr3: u32,
    pub eip: u32,
    pub eflags: u32,
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: u32,
    pub esp: u32,
    pub ebp: u32,
    pub esi: u32,
    pub edi: u32,
    pub es: u32,
    pub cs: u32,
    pub ss: u32,
    pub ds: u32,
    pub fs: u32,
    pub gs: u32,
    pub ldt: u32,
    pub trap: u16,
    pub iomap_base: u16,
}

impl Tss {
    const fn new() -> Self {
        Self {
            prev_tss: 0,
            esp0: 0,
            ss0: 0x10, // kernel data
            esp1: 0,
            ss1: 0,
            esp2: 0,
            ss2: 0,
            cr3: 0,
            eip: 0,
            eflags: 0,
            eax: 0,
            ecx: 0,
            edx: 0,
            ebx: 0,
            esp: 0,
            ebp: 0,
            esi: 0,
            edi: 0,
            es: 0x10,
            cs: 0x08,
            ss: 0x10,
            ds: 0x10,
            fs: 0x10,
            gs: 0x10,
            ldt: 0,
            trap: 0,
            iomap_base: core::mem::size_of::<Tss>() as u16,
        }
    }
}

static mut GDT: Gdt = Gdt { entries: [0; 6] };
static mut GDT_PTR: GdtPtr = GdtPtr { limit: 0, base: 0 };
static mut TSS: Tss = Tss::new();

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

        let tss_base = core::ptr::addr_of!(TSS) as u32;
        let tss_limit = (core::mem::size_of::<Tss>() - 1) as u32;
        // 32-bit available TSS: access=0x89, flags=0x0 (byte granularity)
        GDT.entries[5] = entry(tss_base, tss_limit, 0x89, 0x0);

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

        // Load TSS (selector 0x28 = index 5 * 8)
        core::arch::asm!(
            "mov $0x28, %ax",
            "ltr %ax",
            out("eax") _,
            options(att_syntax)
        );
    }
}

pub fn set_kernel_stack(esp0: u32) {
    unsafe {
        TSS.esp0 = esp0;
    }
}

pub fn current_ring() -> u16 {
    let cs: u16;
    unsafe {
        core::arch::asm!("mov {0:x}, cs", out(reg) cs);
    }
    cs & 0x3
}
