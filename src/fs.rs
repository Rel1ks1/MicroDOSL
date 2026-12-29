const SECTOR_SIZE: usize = 512;
const SECTOR_COUNT: usize = 256; // 128KB RAM disk
const FAT_COUNT: usize = 2;
const ROOT_ENTRIES: usize = 64;
const RESERVED_SECTORS: usize = 1;
const SECTORS_PER_FAT: usize = 2;
const SECTORS_PER_CLUSTER: usize = 1;

static mut DISK: [u8; SECTOR_SIZE * SECTOR_COUNT] = [0; SECTOR_SIZE * SECTOR_COUNT];

fn root_dir_sectors() -> usize {
    (ROOT_ENTRIES * 32).div_ceil(SECTOR_SIZE)
}

fn first_data_sector() -> usize {
    RESERVED_SECTORS + FAT_COUNT * SECTORS_PER_FAT + root_dir_sectors()
}

fn total_clusters() -> usize {
    (SECTOR_COUNT - first_data_sector()) / SECTORS_PER_CLUSTER
}

fn dwrite_u16(off: usize, val: u16) {
    let bytes = val.to_le_bytes();
    unsafe { DISK[off] = bytes[0]; DISK[off+1] = bytes[1]; }
}
fn dwrite_u32(off: usize, val: u32) {
    let bytes = val.to_le_bytes();
    unsafe { DISK[off] = bytes[0]; DISK[off+1] = bytes[1]; DISK[off+2]=bytes[2]; DISK[off+3]=bytes[3]; }
}

pub fn init() {
    unsafe {
        let mut i = 0usize;
        while i < DISK.len() { DISK[i] = 0; i += 1; }
    }
    unsafe {
        DISK[0] = 0xEB; DISK[1] = 0x3C; DISK[2] = 0x90;
    }
    let name = b"MicroDOSL";
    let mut j=0; while j<name.len(){ unsafe{ DISK[3+j]=name[j]; } j+=1; }
    dwrite_u16(11, SECTOR_SIZE as u16);
    unsafe { DISK[13] = SECTORS_PER_CLUSTER as u8; }
    dwrite_u16(14, RESERVED_SECTORS as u16);
    unsafe { DISK[16] = FAT_COUNT as u8; }
    dwrite_u16(17, ROOT_ENTRIES as u16);
    dwrite_u16(19, SECTOR_COUNT as u16);
    unsafe { DISK[21] = 0xF8; }
    dwrite_u16(22, SECTORS_PER_FAT as u16);
    dwrite_u16(24, 18);
    dwrite_u16(26, 2);
    dwrite_u16(28, 0);
    unsafe { DISK[36] = 0x80; DISK[38] = 0x29; }
    dwrite_u32(39, 0x1234_5678);
    let label = b"MICRODOSL  ";
    j=0; while j<11 { unsafe{ DISK[43+j]=label[j]; } j+=1; }
    let fs_type = b"FAT12   ";
    j=0; while j<8 { unsafe{ DISK[54+j]=fs_type[j]; } j+=1; }
    unsafe { DISK[510] = 0x55; DISK[511] = 0xAA; }

    for f in 0..FAT_COUNT {
        let start = (RESERVED_SECTORS + f * SECTORS_PER_FAT) * SECTOR_SIZE;
        unsafe { DISK[start] = 0xF8; DISK[start + 1] = 0xFF; DISK[start + 2] = 0xFF; }
    }

    unsafe {
        create_file(b"README  TXT", b"Welcome to MicroDOSL!\nA tiny Rust operating system.\n");
        create_file(b"HELLO   TXT", b"Hello from FAT12 on MicroDOSL.\n");
        create_file(b"SYSTEM  INF", b"OS=MicroDOSL\nVERSION=0.4.0\nFS=FAT12\nARCH=i686\n");
    }
}

fn write_u16(buf: &mut [u8], off: usize, val: u16) {
    let bytes = val.to_le_bytes();
    buf[off] = bytes[0]; buf[off+1] = bytes[1];
}
fn write_u32(buf: &mut [u8], off: usize, val: u32) {
    let bytes = val.to_le_bytes();
    buf[off] = bytes[0]; buf[off+1] = bytes[1]; buf[off+2]=bytes[2]; buf[off+3]=bytes[3];
}
unsafe fn read_u16_disk(off: usize) -> u16 {
    u16::from_le_bytes([DISK[off], DISK[off+1]])
}
unsafe fn read_u32_disk(off: usize) -> u32 {
    u32::from_le_bytes([DISK[off], DISK[off+1], DISK[off+2], DISK[off+3]])
}

fn fat_offset(cluster: u16) -> (usize, usize) {
    // FAT12: 12 bits per entry
    let off = (cluster as usize * 3) / 2;
    let rem = (cluster as usize * 3) % 2;
    (off, rem)
}

unsafe fn get_fat_entry(cluster: u16) -> u16 {
    let fat_start = RESERVED_SECTORS * SECTOR_SIZE;
    let (off, rem) = fat_offset(cluster);
    let b1 = DISK[fat_start + off] as u16;
    let b2 = DISK[fat_start + off + 1] as u16;
    let val = if rem == 0 { (b2 & 0x0F) << 8 | b1 } else { (b2 << 4) | ((b1 & 0xF0) >> 4) };
    val & 0x0FFF
}

unsafe fn set_fat_entry(cluster: u16, value: u16) {
    for f in 0..FAT_COUNT {
        let fat_start = (RESERVED_SECTORS + f * SECTORS_PER_FAT) * SECTOR_SIZE;
        let (off, rem) = fat_offset(cluster);
        let b1 = DISK[fat_start + off];
        let b2 = DISK[fat_start + off + 1];
        let (n1, n2) = if rem == 0 {
            ((value & 0xFF) as u8, (b2 & 0xF0) | (((value >> 8) & 0x0F) as u8))
        } else {
            ((b1 & 0x0F) | (((value & 0x0F) as u8) << 4), ((value >> 4) & 0xFF) as u8)
        };
        DISK[fat_start + off] = n1;
        DISK[fat_start + off + 1] = n2;
    }
}

fn free_cluster() -> Option<u16> {
    unsafe {
        let total = total_clusters() as u16;
        let mut c = 2u16;
        while c < total + 2 {
            if get_fat_entry(c) == 0 { return Some(c); }
            c += 1;
        }
    }
    None
}

fn cluster_to_sector(cluster: u16) -> usize {
    first_data_sector() + ((cluster as usize - 2) * SECTORS_PER_CLUSTER)
}

pub fn create_file_public(name: &str, data: &[u8]) -> bool {
    let mut name11 = [b' '; 11];
    encode_name(name, &mut name11);
    unsafe { create_file(&name11, data) }
}

unsafe fn create_file(name11: &[u8; 11], data: &[u8]) -> bool {
    // find free root entry
    let root_start = (RESERVED_SECTORS + FAT_COUNT * SECTORS_PER_FAT) * SECTOR_SIZE;
    let mut entry_off = None;
    let mut e = 0usize;
    while e < ROOT_ENTRIES {
        let off = root_start + e * 32;
        let first = DISK[off];
        if first == 0x00 || first == 0xE5 {
            entry_off = Some(off);
            break;
        }
        e += 1;
    }
    let off = match entry_off { Some(v)=>v, None=>return false };

    // allocate clusters
    let mut first_cluster: u16 = 0;
    let mut prev: u16 = 0;
    let mut remaining = data.len();
    let mut pos = 0usize;
    let mut first = true;

    if remaining == 0 {
        // still create empty file
    } else {
        while remaining > 0 {
            let c = match free_cluster() { Some(v)=>v, None=>break };
            set_fat_entry(c, 0xFFF);
            if !first { set_fat_entry(prev, c); } else { first_cluster = c; first = false; }
            // write data
            let sec = cluster_to_sector(c);
            let dst = sec * SECTOR_SIZE;
            let to_copy = remaining.min(SECTOR_SIZE);
            let mut i=0usize;
            while i<to_copy { DISK[dst+i] = data[pos+i]; i+=1; }
            pos += to_copy;
            remaining -= to_copy;
            prev = c;
        }
    }

    // write directory entry
    let mut i=0usize; while i<11 { DISK[off+i]=name11[i]; i+=1; }
    DISK[off+11] = 0x20; // archive attribute
    // times/dates left as zero
    let bytes = first_cluster.to_le_bytes();
    DISK[off+26] = bytes[0]; DISK[off+27] = bytes[1];
    let bytes = (data.len() as u32).to_le_bytes();
    DISK[off+28] = bytes[0]; DISK[off+29] = bytes[1]; DISK[off+30] = bytes[2]; DISK[off+31] = bytes[3];
    true
}

#[derive(Clone, Copy)]
pub struct DirEntry {
    pub name: [u8; 11],
    pub size: u32,
    pub attr: u8,
    pub first_cluster: u16,
}

pub fn list_root(out: &mut [DirEntry; 32]) -> usize {
    unsafe {
        let root_start = (RESERVED_SECTORS + FAT_COUNT * SECTORS_PER_FAT) * SECTOR_SIZE;
        let mut count = 0usize;
        let mut e = 0usize;
        while e < ROOT_ENTRIES && count < out.len() {
            let off = root_start + e * 32;
            let first = DISK[off];
            if first == 0x00 { break; }
            if first != 0xE5 && DISK[off+11] & 0x08 == 0 { // skip volume label
                let mut name=[0u8;11];
                let mut i=0usize; while i<11 { name[i]=DISK[off+i]; i+=1; }
                out[count] = DirEntry {
                    name,
                    size: read_u32_disk(off+28),
                    attr: DISK[off+11],
                    first_cluster: read_u16_disk(off+26),
                };
                count += 1;
            }
            e += 1;
        }
        count
    }
}

pub fn read_file(name_query: &str, out: &mut [u8]) -> Option<usize> {
    let mut target = [b' '; 11];
    encode_name(name_query, &mut target);
    unsafe {
        let root_start = (RESERVED_SECTORS + FAT_COUNT * SECTORS_PER_FAT) * SECTOR_SIZE;
        let mut e = 0usize;
        while e < ROOT_ENTRIES {
            let off = root_start + e * 32;
            let first = DISK[off];
            if first == 0x00 { break; }
            if first != 0xE5 {
                let mut same = true;
                let mut i=0usize; while i<11 { if DISK[off+i] != target[i] { same=false; break; } i+=1; }
                if same {
                    let size = read_u32_disk(off+28) as usize;
                    let mut cluster = read_u16_disk(off+26);
                    let mut written = 0usize;
                    let mut remaining = size.min(out.len());
                    while cluster >= 2 && cluster < 0xFF8 && remaining > 0 {
                        let sec = cluster_to_sector(cluster);
                        let src = sec * SECTOR_SIZE;
                        let to_copy = remaining.min(SECTOR_SIZE);
                        let mut j=0usize; while j<to_copy { out[written+j]=DISK[src+j]; j+=1; }
                        written += to_copy;
                        remaining -= to_copy;
                        cluster = get_fat_entry(cluster);
                    }
                    return Some(written);
                }
            }
            e += 1;
        }
    }
    None
}

pub fn encode_name(name: &str, out: &mut [u8; 11]) {
    let mut i=0usize; while i<11 { out[i]=b' '; i+=1; }
    let bytes = name.as_bytes();
    let mut n=0usize;
    let mut ext=false;
    let mut ei=0usize;
    i=0;
    while i < bytes.len() {
        let mut c = bytes[i];
        if c >= b'a' && c <= b'z' { c = c - 32; }
        if c == b'.' { ext = true; i+=1; continue; }
        if !ext {
            if n < 8 { out[n]=c; n+=1; }
        } else {
            if ei < 3 { out[8+ei]=c; ei+=1; }
        }
        i+=1;
    }
}

pub fn name_to_string(name: &[u8;11], out: &mut [u8; 12]) -> usize {
    let mut n=0usize;
    let mut i=0usize;
    while i<8 && name[i] != b' ' { out[n]=name[i]; n+=1; i+=1; }
    // extension
    let mut has_ext=false;
    let mut j=8usize; while j<11 { if name[j]!=b' ' { has_ext=true; break; } j+=1; }
    if has_ext {
        out[n]=b'.'; n+=1;
        j=8; while j<11 && name[j]!=b' ' { out[n]=name[j]; n+=1; j+=1; }
    }
    n
}
