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

// Syscall IDs (int 0x80)
pub const SYS_GET_TIME: u32 = 1;
pub const SYS_LIST_FILES: u32 = 2;
pub const SYS_READ_FILE: u32 = 3;
pub const SYS_SYSINFO: u32 = 4;
pub const SYS_GET_TICKS: u32 = 5;
pub const SYS_EXIT: u32 = 6;
pub const SYS_PUTS: u32 = 7;
pub const SYS_WRITE_FILE: u32 = 8;
pub const SYS_DELETE_FILE: u32 = 9;
pub const SYS_STAT_FILE: u32 = 10;
pub const SYS_DF: u32 = 11;
pub const SYS_KERNEL_CMD: u32 = 12; // privileged/kernel cmd: arg1=cmd_id
pub const SYS_CLEAR: u32 = 13;
pub const SYS_YIELD: u32 = 14;
pub const SYS_WAIT_EVENT: u32 = 15;
pub const SYS_WAIT_TASK: u32 = 16;

pub const EFAULT: u32 = u32::MAX;
pub const EINVAL: u32 = u32::MAX - 1;
pub const MAX_SYSCALL_BUF: usize = 4096;

pub fn validate_user_buffer(ptr: u32, len: usize) -> Result<(), u32> {
    if len == 0 { return Ok(()); }
    if ptr == 0 { return Err(EFAULT); }
    let Some(end) = ptr.checked_add(len as u32) else { return Err(EFAULT); };

    const USER_START: u32 = 0x4000_0000;
    const USER_END: u32 = 0xC000_0000; // exclusive upper bound (kernel split)

    if ptr >= USER_START && end <= USER_END {
        return Ok(());
    }

    Err(EFAULT)
}

pub fn validate_user_buffer_mut(ptr: u32, len: usize) -> Result<(), u32> {
    validate_user_buffer(ptr, len)
}

unsafe fn slice_from_user<'a>(ptr: u32, len: u32) -> Option<&'a [u8]> {
    if ptr == 0 { return None; }
    Some(core::slice::from_raw_parts(ptr as *const u8, len as usize))
}
unsafe fn slice_from_user_mut<'a>(ptr: u32, len: u32) -> Option<&'a mut [u8]> {
    if ptr == 0 { return None; }
    Some(core::slice::from_raw_parts_mut(ptr as *mut u8, len as usize))
}
unsafe fn str_from_user<'a>(ptr: u32, len: u32) -> Option<&'a str> {
    let bytes = slice_from_user(ptr, len)?;
    core::str::from_utf8(bytes).ok()
}

/// Minimal syscall dispatcher (called from int 0x80 handler).
/// Calling convention (demo):
///   eax = syscall id
///   ebx = arg1, ecx = arg2, edx = arg3
/// Returns value in eax.
pub fn dispatch_syscall(id: u32, arg1: u32, arg2: u32, arg3: u32) -> u32 {
    match id {
        SYS_GET_TIME => {
            let t = get_time();
            ((t.hour as u32) << 16) | ((t.minute as u32) << 8) | (t.second as u32)
        }
        SYS_LIST_FILES => {
            // arg1 = ptr to buffer (entries * 16 bytes: 11 name + 1 attr + 4 size)
            // arg2 = max entries
            let max = (arg2 as usize).min(32);
            let mut entries: [fs::DirEntry; 32] =
                [fs::DirEntry { name: [b' '; 11], size: 0, attr: 0, first_cluster: 0 }; 32];
            let count = fs::list_root(&mut entries).min(max);
            if arg1 != 0 {
                unsafe {
                    let out = core::slice::from_raw_parts_mut(arg1 as *mut u8, count * 16);
                    let mut i = 0usize;
                    while i < count {
                        let base = i * 16;
                        let mut j = 0usize;
                        while j < 11 { out[base + j] = entries[i].name[j]; j += 1; }
                        out[base + 11] = entries[i].attr;
                        let sz = entries[i].size.to_le_bytes();
                        out[base + 12] = sz[0]; out[base + 13] = sz[1]; out[base + 14] = sz[2]; out[base + 15] = sz[3];
                        i += 1;
                    }
                }
            }
            count as u32
        }
        SYS_READ_FILE => {
            // arg1=name_ptr, arg2=name_len, arg3=out_ptr; out len is not passed (demo) -> assume 1024
            // Better: pack via structs; but keep simple: (name_ptr,name_len,out_ptr) and out_len in fixed register not available.
            // We'll use a static protocol: arg3 points to struct { out_ptr:u32, out_len:u32 }
            unsafe {
                let name = match str_from_user(arg1, arg2) { Some(s) => s, None => return u32::MAX };
                if arg3 == 0 { return u32::MAX; }
                let params = core::slice::from_raw_parts(arg3 as *const u32, 2);
                let out_ptr = params[0];
                let out_len = params[1];
                let out = match slice_from_user_mut(out_ptr, out_len) { Some(s) => s, None => return u32::MAX };
                match fs::read_file(name, out) {
                    Some(n) => n as u32,
                    None => u32::MAX,
                }
            }
        }
        SYS_SYSINFO => API_VERSION,
        SYS_GET_TICKS => (crate::idt::ticks() & 0xFFFF_FFFF) as u32,
        SYS_PUTS => {
            // arg1=ptr, arg2=len
            unsafe {
                if let Some(bytes) = slice_from_user(arg1, arg2) {
                    if let Ok(s) = core::str::from_utf8(bytes) {
                        crate::desktop::term_print_line(s);
                        crate::serial::_print(format_args!("[SYS_PUTS] {}\n", s));
                        return 0;
                    }
                }
            }
            u32::MAX
        }
        SYS_WRITE_FILE => {
            // arg1=name_ptr,arg2=name_len,arg3=ptr to {data_ptr,data_len}
            unsafe {
                let name = match str_from_user(arg1, arg2) { Some(s)=>s, None=>return u32::MAX };
                if arg3 == 0 { return u32::MAX; }
                let params = core::slice::from_raw_parts(arg3 as *const u32, 2);
                let data = match slice_from_user(params[0], params[1]) { Some(s)=>s, None=>return u32::MAX };
                if fs::write_file(name, data) { 0 } else { u32::MAX }
            }
        }
        SYS_DELETE_FILE => {
            unsafe {
                let name = match str_from_user(arg1, arg2) { Some(s)=>s, None=>return u32::MAX };
                if fs::delete_file(name) { 0 } else { u32::MAX }
            }
        }
        SYS_STAT_FILE => {
            // arg1=name_ptr,arg2=name_len,arg3=out_ptr (u32 size, u32 cluster)
            unsafe {
                let name = match str_from_user(arg1, arg2) { Some(s)=>s, None=>return u32::MAX };
                match fs::stat_file(name) {
                    Some((size, cluster)) => {
                        if arg3 != 0 {
                            let out = core::slice::from_raw_parts_mut(arg3 as *mut u32, 2);
                            out[0] = size;
                            out[1] = cluster as u32;
                        }
                        0
                    }
                    None => u32::MAX,
                }
            }
        }
        SYS_DF => {
            // arg1=out_ptr to [used,total] u32
            unsafe {
                if arg1 != 0 {
                    let out = core::slice::from_raw_parts_mut(arg1 as *mut u32, 2);
                    out[0] = fs::used_space() as u32;
                    out[1] = fs::total_space() as u32;
                }
            }
            0
        }
        SYS_KERNEL_CMD => {
            crate::desktop::kernel_cmd(arg1, arg2, arg3)
        }
        SYS_CLEAR => { crate::desktop::term_clear(); 0 }
        _ => u32::MAX,
    }
}
