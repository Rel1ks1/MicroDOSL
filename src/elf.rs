use crate::paging;

#[repr(C)]
#[derive(Clone, Copy)]
struct ElfHeader {
    ident: [u8; 16],
    e_type: u16,
    e_machine: u16,
    e_version: u32,
    e_entry: u32,
    e_phoff: u32,
    e_shoff: u32,
    e_flags: u32,
    e_ehsize: u16,
    e_phentsize: u16,
    e_phnum: u16,
    e_shentsize: u16,
    e_shnum: u16,
    e_shstrndx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ProgHeader {
    p_type: u32,
    p_offset: u32,
    p_vaddr: u32,
    p_paddr: u32,
    p_filesz: u32,
    p_memsz: u32,
    p_flags: u32,
    p_align: u32,
}

const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const PF_W: u32 = 2;
const PF_R: u32 = 4;

pub struct LoadedElf {
    pub entry: u32,
    pub user_stack_top: u32,
    pub pd_phys: u32,
}

fn read_u16(b: &[u8], off: usize) -> u16 { u16::from_le_bytes([b[off], b[off+1]]) }
fn read_u32(b: &[u8], off: usize) -> u32 { u32::from_le_bytes([b[off], b[off+1], b[off+2], b[off+3]]) }

pub fn load_elf32(image: &[u8]) -> Option<LoadedElf> {
    load_elf32_with_args(image, &[])
}

pub fn load_elf32_with_args(image: &[u8], argv: &[&[u8]]) -> Option<LoadedElf> {
    if image.len() < core::mem::size_of::<ElfHeader>() { return None; }
    if &image[0..4] != b"\x7FELF" { return None; }
    if image[4] != 1 || image[5] != 1 { return None; } // 32-bit, little endian
    let e_type = read_u16(image, 16);
    let e_machine = read_u16(image, 18);
    if e_type != 2 || e_machine != 3 { return None; } // ET_EXEC, EM_386
    let e_entry = read_u32(image, 24);
    let e_phoff = read_u32(image, 28) as usize;
    let e_phentsize = read_u16(image, 42) as usize;
    let e_phnum = read_u16(image, 44) as usize;
    if e_phentsize < 32 || e_phnum == 0 { return None; }

    let pd_phys = paging::create_user_address_space()?;

    let mut i = 0usize;
    while i < e_phnum {
        let off = e_phoff + i * e_phentsize;
        if off + 32 > image.len() { paging::free_user_address_space(pd_phys); return None; }
        let p_type = read_u32(image, off);
        let p_offset = read_u32(image, off + 4) as usize;
        let p_vaddr = read_u32(image, off + 8);
        let _p_paddr = read_u32(image, off + 12);
        let p_filesz = read_u32(image, off + 16) as usize;
        let p_memsz = read_u32(image, off + 20) as usize;
        let p_flags = read_u32(image, off + 24);
        if p_type != PT_LOAD { i += 1; continue; }
        if p_memsz == 0 { i += 1; continue; }
        if p_filesz > p_memsz { paging::free_user_address_space(pd_phys); return None; }
        if p_offset.checked_add(p_filesz).is_none() || p_offset + p_filesz > image.len() {
            paging::free_user_address_space(pd_phys); return None;
        }
        if p_vaddr < 0x4000_0000 || p_vaddr.checked_add(p_memsz as u32).is_none() {
            paging::free_user_address_space(pd_phys); return None;
        }
        let seg_end = p_vaddr + p_memsz as u32;
        if seg_end > 0xC000_0000 { paging::free_user_address_space(pd_phys); return None; }

        let page_start = p_vaddr & !0xFFF;
        let page_end = (seg_end + 0xFFF) & !0xFFF;
        let writable = (p_flags & PF_W) != 0;
        let flags = if writable {
            paging::FLAG_PRESENT | paging::FLAG_WRITABLE | paging::FLAG_USER
        } else {
            paging::FLAG_PRESENT | paging::FLAG_USER
        };
        let mut va = page_start;
        while va < page_end {
            let frame = match paging::alloc_frame() { Some(f) => f, None => { paging::free_user_address_space(pd_phys); return None; } };
            let dst = frame as *mut u8;
            unsafe { core::ptr::write_bytes(dst, 0, 4096); }
            // copy overlap [va, va+4096) with [p_vaddr, p_vaddr+p_filesz)
            let copy_start = core::cmp::max(va, p_vaddr);
            let copy_end = core::cmp::min(va + 4096, p_vaddr + p_filesz as u32);
            if copy_end > copy_start {
                let dst_off = (copy_start - va) as usize;
                let src_off = p_offset + (copy_start - p_vaddr) as usize;
                let len = (copy_end - copy_start) as usize;
                unsafe { core::ptr::copy_nonoverlapping(image.as_ptr().add(src_off), dst.add(dst_off), len); }
            }
            if !paging::map_page_in_pd(pd_phys, va, frame, flags) {
                paging::free_frame(frame);
                paging::free_user_address_space(pd_phys);
                return None;
            }
            va += 4096;
        }
        i += 1;
    }

    // User stack: 4 pages at 0xBFFFC000..0xC0000000
    let stack_pages = 4u32;
    let stack_top_va = 0xC000_0000u32;
    let stack_base = stack_top_va - stack_pages * 4096;
    let mut stack_frames: [u32; 4] = [0; 4];
    let mut va = stack_base;
    let mut si = 0usize;
    while va < stack_top_va && si < 4 {
        let frame = match paging::alloc_frame() { Some(f) => f, None => { paging::free_user_address_space(pd_phys); return None; } };
        unsafe { core::ptr::write_bytes(frame as *mut u8, 0, 4096); }
        stack_frames[si] = frame;
        let flags = paging::FLAG_PRESENT | paging::FLAG_WRITABLE | paging::FLAG_USER;
        if !paging::map_page_in_pd(pd_phys, va, frame, flags) {
            paging::free_frame(frame);
            paging::free_user_address_space(pd_phys);
            return None;
        }
        va += 4096;
        si += 1;
    }

    // Build initial stack: [argc][argv0]...[argvN][NULL][strings...]
    // Write via physical frames (identity-mapped in kernel).
    let mut sp: u32 = stack_top_va;
    let mut argv_ptrs: [u32; 16] = [0; 16];
    let argc = core::cmp::min(argv.len(), 15);
    // place strings (top-down)
    let mut ai = argc;
    while ai > 0 {
        ai -= 1;
        let bytes = argv[ai];
        let needed = (bytes.len() + 1) as u32;
        sp -= needed;
        argv_ptrs[ai] = sp;
        // copy string to physical stack memory
        let mut off = 0usize;
        while off <= bytes.len() {
            let b = if off < bytes.len() { bytes[off] } else { 0 };
            let vaddr = sp + off as u32;
            let frame_idx = ((vaddr - stack_base) / 4096) as usize;
            let in_page = (vaddr & 0xFFF) as usize;
            if frame_idx >= stack_frames.len() { paging::free_user_address_space(pd_phys); return None; }
            unsafe { ((stack_frames[frame_idx] as *mut u8).add(in_page)).write_volatile(b); }
            off += 1;
        }
    }
    // align
    sp &= !0xF;
    // NULL terminator for argv
    sp -= 4; write_u32_to_stack(sp, 0, stack_base, &stack_frames, pd_phys)?;
    // argv pointers in reverse
    let mut j = argc;
    while j > 0 {
        j -= 1;
        sp -= 4;
        write_u32_to_stack(sp, argv_ptrs[j], stack_base, &stack_frames, pd_phys)?;
    }
    let argv0_ptr = sp;
    // argc
    sp -= 4; write_u32_to_stack(sp, argc as u32, stack_base, &stack_frames, pd_phys)?;
    // SysV-ish: keep argv0_ptr handy; also push argv pointer as second word for simple entrypoints
    // Current layout at sp: [argc][argv0_ptr][argv1_ptr]...[NULL]
    // Also pass argc in eax-like? No, entry uses _start; but we can also set registers later.
    // For our asm programs we'll read [esp]=argc, [esp+4]=argv0...
    let _ = argv0_ptr;
    sp &= !0xF;

    Some(LoadedElf { entry: e_entry, user_stack_top: sp, pd_phys })
}

fn write_u32_to_stack(vaddr: u32, value: u32, stack_base: u32, frames: &[u32; 4], pd_phys: u32) -> Option<()> {
    let bytes = value.to_le_bytes();
    let mut i = 0usize;
    while i < 4 {
        let va = vaddr + i as u32;
        if va < stack_base || va >= 0xC000_0000 { paging::free_user_address_space(pd_phys); return None; }
        let frame_idx = ((va - stack_base) / 4096) as usize;
        let in_page = (va & 0xFFF) as usize;
        if frame_idx >= frames.len() { paging::free_user_address_space(pd_phys); return None; }
        unsafe { ((frames[frame_idx] as *mut u8).add(in_page)).write_volatile(bytes[i]); }
        i += 1;
    }
    Some(())
}
