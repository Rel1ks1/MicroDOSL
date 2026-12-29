#!/usr/bin/env python3
import os, struct, math

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUILD = os.path.join(ROOT, 'build')
IMG_PATH = os.path.join(BUILD, 'microdosl.img')

DISK_SIZE = 32 * 1024 * 1024
SECTOR = 512
PART_START = 2048  # sectors
PART_SECTORS = (DISK_SIZE // SECTOR) - PART_START

# FAT16 layout
BYTES_PER_SECTOR = 512
SECTORS_PER_CLUSTER = 4  # 2KB clusters
RESERVED = 8
FATS = 2
ROOT_ENTRIES = 512
ROOT_DIR_SECTORS = (ROOT_ENTRIES * 32 + BYTES_PER_SECTOR - 1) // BYTES_PER_SECTOR

# compute sectors per FAT
# total clusters approx
spc = SECTORS_PER_CLUSTER
# rough
for spf in range(32, 512):
    data = PART_SECTORS - RESERVED - FATS * spf - ROOT_DIR_SECTORS
    clusters = data // spc
    if clusters < 65525 and 16 * spf * SECTOR >= (clusters + 2) * 2:
        SECTORS_PER_FAT = spf
        break
else:
    SECTORS_PER_FAT = 64

DATA_START = RESERVED + FATS * SECTORS_PER_FAT + ROOT_DIR_SECTORS
CLUSTER_COUNT = (PART_SECTORS - DATA_START) // spc

img = bytearray(b'\x00' * DISK_SIZE)

# MBR partition entry
# bootable, CHS dummy, type 0x0E, CHS dummy, lba start, lba size
def put_u16_le(buf, off, v):
    buf[off:off+2] = struct.pack('<H', v)
def put_u32_le(buf, off, v):
    buf[off:off+4] = struct.pack('<I', v)

# Partition table entry 1 at 0x1BE
pe = 0x1BE
img[pe] = 0x80  # bootable
img[pe+1] = 0x00; img[pe+2] = 0x02; img[pe+3] = 0x00  # CHS start dummy
img[pe+4] = 0x0E  # FAT16 LBA
img[pe+5] = 0xFF; img[pe+6] = 0xFF; img[pe+7] = 0xFF  # CHS end dummy
put_u32_le(img, pe+8, PART_START)
put_u32_le(img, pe+12, PART_SECTORS)
img[510] = 0x55
img[511] = 0xAA

# FAT16 boot sector
p = PART_START * SECTOR
bs = bytearray(b'\x00' * SECTOR)
bs[0:3] = bytes([0xEB, 0x3C, 0x90])
bs[3:11] = b'MSDOS5.0'
put_u16_le(bs, 11, BYTES_PER_SECTOR)
bs[13] = spc
put_u16_le(bs, 14, RESERVED)
bs[16] = FATS
put_u16_le(bs, 17, ROOT_ENTRIES)
if PART_SECTORS < 65536:
    put_u16_le(bs, 19, PART_SECTORS)
else:
    put_u32_le(bs, 32, PART_SECTORS)
bs[21] = 0xF8
put_u16_le(bs, 22, SECTORS_PER_FAT)
put_u16_le(bs, 24, 63)
put_u16_le(bs, 26, 255)
put_u32_le(bs, 28, PART_START)
if PART_SECTORS >= 65536:
    put_u32_le(bs, 32, PART_SECTORS)
bs[36] = 0x80
bs[38] = 0x29
put_u32_le(bs, 39, 0x4D44534C)  # volume id
bs[43:54] = b'MICRODOSL  '
bs[54:62] = b'FAT16   '
bs[510] = 0x55
bs[511] = 0xAA
img[p:p+SECTOR] = bs

# FAT tables
for fat_i in range(FATS):
    fat_start = p + (RESERVED + fat_i * SECTORS_PER_FAT) * SECTOR
    img[fat_start] = 0xF8
    img[fat_start+1] = 0xFF
    img[fat_start+2] = 0xFF
    img[fat_start+3] = 0xFF

root_start = p + (RESERVED + FATS * SECTORS_PER_FAT) * SECTOR
data_start = p + DATA_START * SECTOR

next_cluster = 2

def alloc_cluster():
    global next_cluster
    c = next_cluster
    next_cluster += 1
    # mark EOC
    for fat_i in range(FATS):
        fat_start = p + (RESERVED + fat_i * SECTORS_PER_FAT) * SECTOR
        off = fat_start + c * 2
        img[off:off+2] = struct.pack('<H', 0xFFFF)
    return c

def set_fat(cluster, value):
    for fat_i in range(FATS):
        fat_start = p + (RESERVED + fat_i * SECTORS_PER_FAT) * SECTOR
        off = fat_start + cluster * 2
        img[off:off+2] = struct.pack('<H', value)

def cluster_off(cluster):
    return data_start + (cluster - 2) * spc * SECTOR

def write_chain(data):
    if not data:
        return 0, 0
    clusters = []
    remaining = len(data)
    offset = 0
    while remaining > 0:
        c = alloc_cluster()
        clusters.append(c)
        to_write = min(remaining, spc * SECTOR)
        dst = cluster_off(c)
        img[dst:dst+to_write] = data[offset:offset+to_write]
        offset += to_write
        remaining -= to_write
    for i in range(len(clusters)-1):
        set_fat(clusters[i], clusters[i+1])
    set_fat(clusters[-1], 0xFFFF)
    return clusters[0], len(data)

def name83(name):
    name = name.upper()
    if '.' in name:
        base, ext = name.rsplit('.', 1)
    else:
        base, ext = name, ''
    base = (base[:8]).ljust(8)
    ext = (ext[:3]).ljust(3)
    return (base + ext).encode('ascii')

root_entries = []

def add_root_entry(name, attr, first_cluster, size):
    e = bytearray(32)
    e[0:11] = name83(name)
    e[11] = attr
    e[26:28] = struct.pack('<H', first_cluster & 0xFFFF)
    e[28:32] = struct.pack('<I', size)
    root_entries.append(e)

def add_dir(parent_cluster, name, attr, first_cluster, size):
    e = bytearray(32)
    e[0:11] = name83(name)
    e[11] = attr
    e[26:28] = struct.pack('<H', first_cluster & 0xFFFF)
    e[28:32] = struct.pack('<I', size)
    return e

# Create /BOOT directory
boot_cluster = alloc_cluster()
# . and .. entries
boot_dir_data = bytearray(spc * SECTOR)
# .
dot = add_dir(boot_cluster, '.', 0x10, boot_cluster, 0)
dotdot = add_dir(boot_cluster, '..', 0x10, 0, 0)
boot_dir_data[0:32] = dot
boot_dir_data[32:64] = dotdot
img[cluster_off(boot_cluster):cluster_off(boot_cluster)+len(boot_dir_data)] = boot_dir_data
add_root_entry('BOOT', 0x10, boot_cluster, 0)

# /BOOT/GRUB directory
grub_cluster = alloc_cluster()
grub_dir_data = bytearray(spc * SECTOR)
grub_dir_data[0:32] = add_dir(grub_cluster, '.', 0x10, grub_cluster, 0)
grub_dir_data[32:64] = add_dir(grub_cluster, '..', 0x10, boot_cluster, 0)
img[cluster_off(grub_cluster):cluster_off(grub_cluster)+len(grub_dir_data)] = grub_dir_data
# add GRUB entry into BOOT dir
boot_dir = bytearray(img[cluster_off(boot_cluster):cluster_off(boot_cluster)+spc*SECTOR])
boot_dir[64:96] = add_dir(boot_cluster, 'GRUB', 0x10, grub_cluster, 0)
img[cluster_off(boot_cluster):cluster_off(boot_cluster)+spc*SECTOR] = boot_dir

# Copy files
def add_file_to_dir(dir_cluster, filename, data):
    first, size = write_chain(data)
    # find free entry in dir cluster
    d = bytearray(img[cluster_off(dir_cluster):cluster_off(dir_cluster)+spc*SECTOR])
    for i in range(0, len(d), 32):
        if d[i] == 0 or d[i] == 0xE5:
            d[i:i+32] = add_dir(dir_cluster, filename, 0x20, first, size)
            img[cluster_off(dir_cluster):cluster_off(dir_cluster)+spc*SECTOR] = d
            return
    raise RuntimeError('directory full')

kernel = open(os.path.join(BUILD, 'boot', 'microdosl.elf'), 'rb').read()
grub_cfg = open(os.path.join(BUILD, 'boot', 'grub', 'grub.cfg'), 'rb').read()

add_file_to_dir(boot_cluster, 'KERNEL.ELF', kernel)
add_file_to_dir(grub_cluster, 'GRUB.CFG', grub_cfg)

# Write root entries
pos = root_start
for e in root_entries:
    img[pos:pos+32] = e
    pos += 32

with open(IMG_PATH, 'wb') as f:
    f.write(img)

print('Image created:', IMG_PATH)
print('Partition start sector:', PART_START)
print('Sectors per FAT:', SECTORS_PER_FAT)
