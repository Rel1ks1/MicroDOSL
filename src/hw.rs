use crate::ports::{inb, inl, outb, outl};

pub struct CpuInfo {
    pub vendor: [u8; 12],
    pub brand: [u8; 48],
    pub has_sse: bool,
    pub has_sse2: bool,
    pub has_apic: bool,
}

pub fn cpu_info() -> CpuInfo {
    let mut info = CpuInfo {
        vendor: [0; 12],
        brand: [0; 48],
        has_sse: false,
        has_sse2: false,
        has_apic: false,
    };
    unsafe {
        let a: u32 = 0;
        let mut b: u32;
        let mut c: u32;
        let mut d: u32;
        // vendor
        core::arch::asm!(
            "push ebx; cpuid; mov {0:e}, ebx; pop ebx",
            out(reg) b,
            inout("eax") a => _,
            out("ecx") c,
            out("edx") d,
        );
        info.vendor[0..4].copy_from_slice(&b.to_le_bytes());
        info.vendor[4..8].copy_from_slice(&d.to_le_bytes());
        info.vendor[8..12].copy_from_slice(&c.to_le_bytes());

        // features
        let a1: u32 = 1;
        let c1: u32 = 0;
        let mut d1: u32;
        core::arch::asm!(
            "push ebx; cpuid; mov {0:e}, ebx; pop ebx",
            out(reg) _,
            inout("eax") a1 => _,
            inout("ecx") c1 => _,
            out("edx") d1,
        );
        info.has_sse = (d1 & (1 << 25)) != 0;
        info.has_sse2 = (d1 & (1 << 26)) != 0;
        info.has_apic = (d1 & (1 << 9)) != 0;

        // brand
        let max_ext_in: u32 = 0x8000_0000;
        let mut max_ext: u32;
        core::arch::asm!(
            "push ebx; cpuid; mov {0:e}, ebx; pop ebx",
            out(reg) _,
            inout("eax") max_ext_in => max_ext,
            out("ecx") _,
            out("edx") _,
        );
        if max_ext >= 0x8000_0004 {
            for i in 0..3u32 {
                let ea_in = 0x8000_0002 + i;
                let mut ea: u32;
                let mut eb: u32;
                let mut ec: u32;
                let mut ed: u32;
                core::arch::asm!(
                    "push ebx; cpuid; mov {0:e}, ebx; pop ebx",
                    out(reg) eb,
                    inout("eax") ea_in => ea,
                    out("ecx") ec,
                    out("edx") ed,
                );
                let off = (i as usize) * 16;
                info.brand[off..off + 4].copy_from_slice(&ea.to_le_bytes());
                info.brand[off + 4..off + 8].copy_from_slice(&eb.to_le_bytes());
                info.brand[off + 8..off + 12].copy_from_slice(&ec.to_le_bytes());
                info.brand[off + 12..off + 16].copy_from_slice(&ed.to_le_bytes());
            }
        }
    }
    info
}

pub fn pci_read(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    let address: u32 = (1u32 << 31)
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xFC);
    outl(0xCF8, address);
    inl(0xCFC)
}

#[derive(Clone, Copy)]
pub struct PciDevice {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor: u16,
    pub device_id: u16,
    pub class: u8,
    pub subclass: u8,
}

pub fn pci_scan(out: &mut [PciDevice; 32]) -> usize {
    let mut count = 0usize;
    for bus in 0u16..256u16 {
        for dev in 0u8..32 {
            let id = pci_read(bus as u8, dev, 0, 0x00);
            let vendor = (id & 0xFFFF) as u16;
            if vendor == 0xFFFF { continue; }
            let device_id = ((id >> 16) & 0xFFFF) as u16;
            let class_reg = pci_read(bus as u8, dev, 0, 0x08);
            let class = ((class_reg >> 24) & 0xFF) as u8;
            let subclass = ((class_reg >> 16) & 0xFF) as u8;
            if count < out.len() {
                out[count] = PciDevice { bus: bus as u8, device: dev, function: 0, vendor, device_id, class, subclass };
                count += 1;
            }
        }
        if bus > 0 { break; } // scan bus 0 for speed
    }
    count
}

pub fn rtc_time() -> (u16,u8,u8,u8,u8,u8) {
    fn r(reg:u8)->u8{ outb(0x70,reg); inb(0x71) }
    fn b(v:u8)->u8{ (v&0x0F)+((v/16)*10) }
    (b(r(0x09)) as u16 + 2000, b(r(0x08)), b(r(0x07)), b(r(0x04)), b(r(0x02)), b(r(0x00)))
}
