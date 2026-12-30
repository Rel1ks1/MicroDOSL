use crate::serial;
use core::arch::asm;

const PAGE_SIZE: usize = 4096;
const PAGE_ENTRIES: usize = 1024;
pub const FLAG_PRESENT: u32 = 1 << 0;
pub const FLAG_WRITABLE: u32 = 1 << 1;
pub const FLAG_USER: u32 = 1 << 2;

#[repr(align(4096))]
struct PageTable([u32; PAGE_ENTRIES]);
#[repr(align(4096))]
struct PageDirectory([u32; PAGE_ENTRIES]);

static mut KERNEL_PD: PageDirectory = PageDirectory([0; PAGE_ENTRIES]);
static mut ID_PT_0_4M: PageTable = PageTable([0; PAGE_ENTRIES]);   // 0x00000000..0x003FFFFF
static mut ID_PT_4_8M: PageTable = PageTable([0; PAGE_ENTRIES]);   // 0x00400000..0x007FFFFF
static mut ID_PT_8_12M: PageTable = PageTable([0; PAGE_ENTRIES]);  // 0x00800000..0x00BFFFFF
static mut ID_PT_12_16M: PageTable = PageTable([0; PAGE_ENTRIES]); // 0x00C00000..0x00FFFFFF
// LFB is usually around 0xFD000000 (QEMU stdvga bochs). Map 16MB window there.
static mut LFB_PT_0: PageTable = PageTable([0; PAGE_ENTRIES]);
static mut LFB_PT_1: PageTable = PageTable([0; PAGE_ENTRIES]);
static mut LFB_PT_2: PageTable = PageTable([0; PAGE_ENTRIES]);
static mut LFB_PT_3: PageTable = PageTable([0; PAGE_ENTRIES]);

static mut PAGING_ENABLED: bool = false;

const FRAME_POOL_START: u32 = 0x0040_0000; // 4MB
const FRAME_POOL_END: u32   = 0x0100_0000; // 16MB (exclusive)
const FRAME_COUNT: usize = ((FRAME_POOL_END - FRAME_POOL_START) / PAGE_SIZE as u32) as usize;
static mut FRAME_BITMAP: [u32; 1024] = [0; 1024]; // supports 32768 frames

unsafe extern "C" {
    static __user_builtins_start: u8;
    static __user_builtins_end: u8;
}

pub fn user_builtins_range() -> (u32, u32) {
    unsafe {
        let start = core::ptr::addr_of!(__user_builtins_start) as u32;
        let end = core::ptr::addr_of!(__user_builtins_end) as u32;
        (start, end)
    }
}

fn frame_index(addr: u32) -> Option<usize> {
    if addr < FRAME_POOL_START || addr >= FRAME_POOL_END { return None; }
    if addr & 0xFFF != 0 { return None; }
    Some(((addr - FRAME_POOL_START) / PAGE_SIZE as u32) as usize)
}

pub fn alloc_frame() -> Option<u32> {
    // simple scan; not locked here, caller should be in controlled context.
    unsafe {
        let mut i = 0usize;
        while i < FRAME_COUNT {
            let word = i / 32;
            let bit = i % 32;
            if (FRAME_BITMAP[word] & (1u32 << bit)) == 0 {
                FRAME_BITMAP[word] |= 1u32 << bit;
                let addr = FRAME_POOL_START + (i as u32) * PAGE_SIZE as u32;
                // zero frame
                core::ptr::write_bytes(addr as *mut u8, 0, PAGE_SIZE);
                return Some(addr);
            }
            i += 1;
        }
    }
    None
}

pub fn free_frame(addr: u32) {
    unsafe {
        if let Some(i) = frame_index(addr) {
            let word = i / 32;
            let bit = i % 32;
            FRAME_BITMAP[word] &= !(1u32 << bit);
        }
    }
}

pub fn kernel_pd_phys() -> u32 {
    unsafe { &KERNEL_PD.0 as *const _ as u32 }
}

fn pde(table_phys: u32, flags: u32) -> u32 { (table_phys & 0xFFFFF000) | flags }
fn pte(frame_phys: u32, flags: u32) -> u32 { (frame_phys & 0xFFFFF000) | flags }

unsafe fn map_identity(pt: &mut PageTable, base_phys: u32, flags: u32) {
    let mut i = 0usize;
    while i < PAGE_ENTRIES {
        let phys = base_phys + (i as u32) * (PAGE_SIZE as u32);
        pt.0[i] = pte(phys, flags);
        i += 1;
    }
}

unsafe fn map_range(pt: &mut PageTable, virt_base: u32, phys_base: u32, flags: u32) {
    let _ = virt_base;
    let mut i = 0usize;
    while i < PAGE_ENTRIES {
        let phys = phys_base + (i as u32) * (PAGE_SIZE as u32);
        pt.0[i] = pte(phys, flags);
        i += 1;
    }
}

pub unsafe fn init() {
    // Identity map low memory (kernel, stacks, BIOS/VGA, MMIO windows) 0..16MB.
    // Supervisor-only: usermode must not access kernel/LFB directly.
    let kflags = FLAG_PRESENT | FLAG_WRITABLE;
    map_identity(&mut ID_PT_0_4M, 0x0000_0000, kflags);
    map_identity(&mut ID_PT_4_8M, 0x0040_0000, kflags);
    map_identity(&mut ID_PT_8_12M, 0x0080_0000, kflags);
    map_identity(&mut ID_PT_12_16M, 0x00C0_0000, kflags);

    KERNEL_PD.0[0] = pde(&ID_PT_0_4M.0 as *const _ as u32, kflags);
    KERNEL_PD.0[1] = pde(&ID_PT_4_8M.0 as *const _ as u32, kflags);
    KERNEL_PD.0[2] = pde(&ID_PT_8_12M.0 as *const _ as u32, kflags);
    KERNEL_PD.0[3] = pde(&ID_PT_12_16M.0 as *const _ as u32, kflags);

    // Map LFB (QEMU stdvga default 0xFD000000). Map 16MB window (supervisor-only).
    let lfb = crate::graphics::lfb_addr() as u32;
    let lfb_base = lfb & 0xFFC0_0000; // align to 4MB
    let pd_start = (lfb_base >> 22) as usize;
    let pt0_phys = lfb_base;
    let pt1_phys = lfb_base + 0x0040_0000;
    let pt2_phys = lfb_base + 0x0080_0000;
    let pt3_phys = lfb_base + 0x00C0_0000;
    map_range(&mut LFB_PT_0, 0, pt0_phys, kflags);
    map_range(&mut LFB_PT_1, 0, pt1_phys, kflags);
    map_range(&mut LFB_PT_2, 0, pt2_phys, kflags);
    map_range(&mut LFB_PT_3, 0, pt3_phys, kflags);
    if pd_start + 3 < PAGE_ENTRIES {
        KERNEL_PD.0[pd_start] = pde(&LFB_PT_0.0 as *const _ as u32, kflags);
        KERNEL_PD.0[pd_start + 1] = pde(&LFB_PT_1.0 as *const _ as u32, kflags);
        KERNEL_PD.0[pd_start + 2] = pde(&LFB_PT_2.0 as *const _ as u32, kflags);
        KERNEL_PD.0[pd_start + 3] = pde(&LFB_PT_3.0 as *const _ as u32, kflags);
    }

    let pd_phys = &KERNEL_PD.0 as *const _ as u32;
    asm!(
        "mov cr3, {pd}",
        "mov {tmp}, cr0",
        "or {tmp}, 0x80000000",
        "mov cr0, {tmp}",
        pd = in(reg) pd_phys,
        tmp = out(reg) _,
        options(nostack)
    );
    PAGING_ENABLED = true;
    serial::_print(format_args!("Paging enabled (identity 0..16MB + LFB @ {:#x}), CR3={:#x}\n", lfb_base, pd_phys));
}

pub fn is_enabled() -> bool { unsafe { PAGING_ENABLED } }

pub fn create_user_address_space() -> Option<u32> {
    unsafe {
        let pd_phys = alloc_frame()?;
        let new_pd = pd_phys as *mut u32;
        let kern_pd = &KERNEL_PD.0 as *const u32;
        // Clone kernel mappings (supervisor-only). User mappings are added explicitly.
        let mut i = 0usize;
        while i < PAGE_ENTRIES {
            core::ptr::write_volatile(new_pd.add(i), core::ptr::read_volatile(kern_pd.add(i)));
            i += 1;
        }
        Some(pd_phys)
    }
}

pub fn free_user_address_space(pd_phys: u32) {
    free_user_address_space_full(pd_phys);
}

pub fn switch_address_space(cr3: u32) {
    unsafe {
        asm!("mov cr3, {}", in(reg) cr3, options(nostack, preserves_flags));
    }
}

pub fn current_cr3() -> u32 {
    let v: u32;
    unsafe { asm!("mov {}, cr3", out(reg) v, options(nomem, nostack, preserves_flags)); }
    v
}

pub fn map_page_in_pd(pd_phys: u32, virt: u32, phys: u32, flags: u32) -> bool {
    unsafe {
        let pd = pd_phys as *mut u32;
        let pdi = ((virt >> 22) & 0x3FF) as usize;
        let pti = ((virt >> 12) & 0x3FF) as usize;
        let pde_val = core::ptr::read_volatile(pd.add(pdi));
        let pt_phys = if pde_val & FLAG_PRESENT != 0 {
            pde_val & 0xFFFFF000
        } else {
            let new_pt = match alloc_frame() { Some(a) => a, None => return false };
            // zeroed by alloc_frame
            core::ptr::write_volatile(pd.add(pdi), pde(new_pt, FLAG_PRESENT | FLAG_WRITABLE | FLAG_USER));
            new_pt
        };
        let pt = pt_phys as *mut u32;
        core::ptr::write_volatile(pt.add(pti), pte(phys, flags));
        let _ = pde_val;
        true
    }
}

pub fn unmap_page_in_pd(pd_phys: u32, virt: u32) {
    unsafe {
        let pd = pd_phys as *mut u32;
        let pdi = ((virt >> 22) & 0x3FF) as usize;
        let pti = ((virt >> 12) & 0x3FF) as usize;
        let pde_val = core::ptr::read_volatile(pd.add(pdi));
        if pde_val & FLAG_PRESENT == 0 { return; }
        let pt_phys = pde_val & 0xFFFFF000;
        let pt = pt_phys as *mut u32;
        core::ptr::write_volatile(pt.add(pti), 0);
    }
}

pub fn free_user_address_space_full(pd_phys: u32) {
    unsafe {
        if pd_phys == 0 || pd_phys == kernel_pd_phys() { return; }
        let pd = pd_phys as *mut u32;
        // free PDEs whose PTs/frames were allocated from frame pool (safe: static kernel PTs not in pool)
        let mut pdi = 0usize;
        while pdi < PAGE_ENTRIES {
            let pde_val = core::ptr::read_volatile(pd.add(pdi));
            if pde_val & FLAG_PRESENT != 0 {
                let pt_phys = pde_val & 0xFFFFF000;
                // only free PTs that are in our frame pool (not shared kernel static PTs)
                if frame_index(pt_phys).is_some() {
                    let pt = pt_phys as *mut u32;
                    let mut pti = 0usize;
                    while pti < PAGE_ENTRIES {
                        let ent = core::ptr::read_volatile(pt.add(pti));
                        if ent & FLAG_PRESENT != 0 {
                            let phys = ent & 0xFFFFF000;
                            if frame_index(phys).is_some() { free_frame(phys); }
                        }
                        pti += 1;
                    }
                    free_frame(pt_phys);
                }
            }
            pdi += 1;
        }
        // free PD itself
        if frame_index(pd_phys).is_some() { free_frame(pd_phys); }
    }
}

pub fn page_fault_handler(err_code: u32, eip: u32) -> bool {
    let cr2: u32;
    unsafe { asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack, preserves_flags)); }
    let p = err_code & 1 != 0;
    let w = err_code & 2 != 0;
    let u = err_code & 4 != 0;
    serial::_print(format_args!(
        "\n#PF cr2={:#x} eip={:#x} err={:#x} [P={} W={} U={}]\n",
        cr2, eip, err_code, p as u8, w as u8, u as u8
    ));
    if u {
        // User-mode fault: kill current task (negative-test friendly).
        serial::_print(format_args!("Killing user task due to #PF\n"));
        return true;
    }
    panic!("Page fault in kernel");
}
