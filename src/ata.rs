use crate::ports::{inb, inw, outb, outw};
use crate::sync::IrqSpinLock;

const DATA: u16 = 0x1F0;
const ERROR: u16 = 0x1F1;
const SECCOUNT: u16 = 0x1F2;
const LBA_LO: u16 = 0x1F3;
const LBA_MID: u16 = 0x1F4;
const LBA_HI: u16 = 0x1F5;
const DRIVE_HEAD: u16 = 0x1F6;
const STATUS: u16 = 0x1F7;
const COMMAND: u16 = 0x1F7;
const CTRL: u16 = 0x3F6;

const SR_BSY: u8 = 0x80;
const SR_DRQ: u8 = 0x08;
const SR_ERR: u8 = 0x01;
const SR_DF: u8 = 0x20;

#[derive(Clone, Copy)]
pub struct AtaDisk {
    pub present: bool,
    pub is_slave: bool,
}

static ATA_LOCK: IrqSpinLock<AtaDisk> = IrqSpinLock::new(AtaDisk { present: false, is_slave: false });

fn io_wait() {
    // 400ns delay via control port read
    for _ in 0..4 { let _ = inb(CTRL); }
}

fn wait_not_bsy() -> bool {
    for _ in 0..100000 {
        let s = inb(STATUS);
        if s == 0xFF { return false; } // floating bus
        if (s & SR_BSY) == 0 { return true; }
    }
    false
}

fn wait_drq() -> bool {
    for _ in 0..100000 {
        let s = inb(STATUS);
        if s == 0xFF { return false; }
        if (s & SR_ERR) != 0 || (s & SR_DF) != 0 { return false; }
        if (s & SR_BSY) == 0 && (s & SR_DRQ) != 0 { return true; }
    }
    false
}

fn select_drive(slave: bool, lba: u32) {
    let head = ((lba >> 24) & 0x0F) as u8;
    let drv = if slave { 0xF0 } else { 0xE0 } | head; // LBA mode
    outb(DRIVE_HEAD, drv);
    io_wait();
}

pub fn init() -> bool {
    let mut d = ATA_LOCK.lock();
    // disable IRQs (nIEN=1)
    outb(CTRL, 0x02);
    // try master then slave
    for slave in [false, true] {
        select_drive(slave, 0);
        outb(SECCOUNT, 0);
        outb(LBA_LO, 0);
        outb(LBA_MID, 0);
        outb(LBA_HI, 0);
        outb(COMMAND, 0xEC); // IDENTIFY
        let status = inb(STATUS);
        if status == 0 || status == 0xFF { continue; }
        if !wait_not_bsy() { continue; }
        let lbam = inb(LBA_MID);
        let lbah = inb(LBA_HI);
        if lbam != 0 || lbah != 0 { continue; } // not ATA (ATAPI/SATA)
        if !wait_drq() { continue; }
        // read identify data
        for _ in 0..256 { let _ = inw(DATA); }
        d.present = true;
        d.is_slave = slave;
        crate::serial::_print(format_args!("ATA: detected {} drive on primary bus\n", if slave { "slave" } else { "master" }));
        return true;
    }
    d.present = false;
    crate::serial::_print(format_args!("ATA: no drive detected\n"));
    false
}

pub fn is_present() -> bool {
    let d = ATA_LOCK.lock();
    d.present
}

pub fn read_sector(lba: u32, buf: &mut [u8; 512]) -> bool {
    let mut d = ATA_LOCK.lock();
    if !d.present { return false; }
    if !wait_not_bsy() { d.present = false; return false; }
    select_drive(d.is_slave, lba);
    outb(SECCOUNT, 1);
    outb(LBA_LO, (lba & 0xFF) as u8);
    outb(LBA_MID, ((lba >> 8) & 0xFF) as u8);
    outb(LBA_HI, ((lba >> 16) & 0xFF) as u8);
    outb(COMMAND, 0x20); // READ SECTORS
    if !wait_drq() { return false; }
    let mut i = 0usize;
    while i < 256 {
        let w = inw(DATA);
        let b = w.to_le_bytes();
        buf[i*2] = b[0];
        buf[i*2+1] = b[1];
        i += 1;
    }
    io_wait();
    true
}

pub fn write_sector(lba: u32, buf: &[u8; 512]) -> bool {
    let mut d = ATA_LOCK.lock();
    if !d.present { return false; }
    if !wait_not_bsy() { d.present = false; return false; }
    select_drive(d.is_slave, lba);
    outb(SECCOUNT, 1);
    outb(LBA_LO, (lba & 0xFF) as u8);
    outb(LBA_MID, ((lba >> 8) & 0xFF) as u8);
    outb(LBA_HI, ((lba >> 16) & 0xFF) as u8);
    outb(COMMAND, 0x30); // WRITE SECTORS
    if !wait_drq() { return false; }
    let mut i = 0usize;
    while i < 256 {
        let w = u16::from_le_bytes([buf[i*2], buf[i*2+1]]);
        outw(DATA, w);
        i += 1;
    }
    // cache flush
    outb(COMMAND, 0xE7);
    if !wait_not_bsy() { return false; }
    let s = inb(STATUS);
    (s & (SR_ERR | SR_DF)) == 0
}
