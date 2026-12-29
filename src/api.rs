use crate::fs;
use crate::ports::{inb, outb};

pub const API_VERSION: u32 = 1;
pub const OS_NAME: &str = "MicroDOSL";
pub const OS_VERSION: &str = "0.4.0";

pub struct Time {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

fn read_rtc(register: u8) -> u8 {
    outb(0x70, register);
    inb(0x71)
}
fn bcd_to_bin(value: u8) -> u8 { (value & 0x0F) + ((value / 16) * 10) }

pub fn get_time() -> Time {
    Time {
        second: bcd_to_bin(read_rtc(0x00)),
        minute: bcd_to_bin(read_rtc(0x02)),
        hour: bcd_to_bin(read_rtc(0x04)),
        day: bcd_to_bin(read_rtc(0x07)),
        month: bcd_to_bin(read_rtc(0x08)),
        year: bcd_to_bin(read_rtc(0x09)) as u16 + 2000,
    }
}

pub fn system_info() -> (&'static str, &'static str, u32) {
    (OS_NAME, OS_VERSION, API_VERSION)
}

pub fn fs_list_root(out: &mut [fs::DirEntry; 32]) -> usize {
    fs::list_root(out)
}

pub fn fs_read_file(name: &str, out: &mut [u8]) -> Option<usize> {
    fs::read_file(name, out)
}

pub fn fs_create_file(name: &str, data: &[u8]) -> bool {
    fs::create_file_public(name, data)
}

// Simple syscall IDs (for future int 0x80 interface)
pub const SYS_GET_TIME: u32 = 1;
pub const SYS_LIST_FILES: u32 = 2;
pub const SYS_READ_FILE: u32 = 3;
pub const SYS_SYSINFO: u32 = 4;
