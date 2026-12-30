#!/usr/bin/env python3
import os, struct

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUILD = os.path.join(ROOT, 'build')
os.makedirs(BUILD, exist_ok=True)
IMG = os.path.join(BUILD, 'fs.img')
SECTOR = 512
SECTORS = 256
RESERVED = 1
FATS = 2
SECTORS_PER_FAT = 2
ROOT_ENTRIES = 64
SECTORS_PER_CLUSTER = 1
ROOT_DIR_SECTORS = (ROOT_ENTRIES * 32 + SECTOR - 1) // SECTOR
FIRST_DATA = RESERVED + FATS * SECTORS_PER_FAT + ROOT_DIR_SECTORS
TOTAL_CLUSTERS = (SECTORS - FIRST_DATA) // SECTORS_PER_CLUSTER

img = bytearray(b'\x00' * SECTOR * SECTORS)
# boot sector
img[0:3] = bytes([0xEB, 0x3C, 0x90])
img[3:11] = b'MICRODOS'
struct.pack_into('<H', img, 11, 512)
img[13] = SECTORS_PER_CLUSTER
struct.pack_into('<H', img, 14, RESERVED)
img[16] = FATS
struct.pack_into('<H', img, 17, ROOT_ENTRIES)
struct.pack_into('<H', img, 19, SECTORS)
img[21] = 0xF8
struct.pack_into('<H', img, 22, SECTORS_PER_FAT)
struct.pack_into('<H', img, 24, 18)
struct.pack_into('<H', img, 26, 2)
img[36] = 0x80
img[38] = 0x29
struct.pack_into('<I', img, 39, 0x12345678)
img[43:54] = b'MICRODOSL  '
img[54:62] = b'FAT12   '
img[510] = 0x55
img[511] = 0xAA

# FATs
for f in range(FATS):
    start = (RESERVED + f * SECTORS_PER_FAT) * SECTOR
    img[start] = 0xF8
    img[start + 1] = 0xFF
    img[start + 2] = 0xFF

def fat_set(cluster, value):
    for f in range(FATS):
        start = (RESERVED + f * SECTORS_PER_FAT) * SECTOR
        off = (cluster * 3) // 2
        rem = (cluster * 3) % 2
        b1 = img[start + off]
        b2 = img[start + off + 1]
        if rem == 0:
            b1 = value & 0xFF
            b2 = (b2 & 0xF0) | ((value >> 8) & 0x0F)
        else:
            b1 = (b1 & 0x0F) | ((value & 0x0F) << 4)
            b2 = (value >> 4) & 0xFF
        img[start + off] = b1
        img[start + off + 1] = b2

def alloc_cluster():
    for c in range(2, 2 + TOTAL_CLUSTERS):
        off = (c * 3) // 2
        rem = (c * 3) % 2
        start = (RESERVED) * SECTOR
        b1 = img[start + off]
        b2 = img[start + off + 1]
        val = ((b2 & 0x0F) << 8 | b1) if rem == 0 else ((b2 << 4) | ((b1 & 0xF0) >> 4))
        if val == 0:
            fat_set(c, 0xFFF)
            return c
    raise RuntimeError('no space')

def cluster_to_off(cluster):
    sec = FIRST_DATA + (cluster - 2) * SECTORS_PER_CLUSTER
    return sec * SECTOR

root_off = (RESERVED + FATS * SECTORS_PER_FAT) * SECTOR
next_root = 0

def add_file(name83, data):
    global next_root
    if len(name83) != 11:
        raise ValueError(name83)
    first = 0
    prev = 0
    remaining = len(data)
    pos = 0
    while remaining > 0 or first == 0:
        c = alloc_cluster()
        if first == 0:
            first = c
        if prev != 0:
            fat_set(prev, c)
        fat_set(c, 0xFFF)
        to_copy = min(remaining, SECTOR * SECTORS_PER_CLUSTER)
        if to_copy > 0:
            dst = cluster_to_off(c)
            img[dst:dst+to_copy] = data[pos:pos+to_copy]
            pos += to_copy
            remaining -= to_copy
        prev = c
        if remaining <= 0:
            break
    e = root_off + next_root * 32
    img[e:e+11] = name83.encode('ascii')
    img[e+11] = 0x20
    struct.pack_into('<H', img, e+26, first)
    struct.pack_into('<I', img, e+28, len(data))
    next_root += 1

# Seed files
for name, fn in [
    ('HELLO   ELF','hello.elf'),
    ('SYSINFO ELF','sysinfo.elf'),
    ('CAT     ELF','cat.elf'),
    ('LS      ELF','ls.elf'),
    ('WRITE   ELF','write.elf'),
    ('RM      ELF','rm.elf'),
    ('STAT    ELF','stat.elf'),
    ('DF      ELF','df.elf'),
    ('UPTIME  ELF','uptime.elf'),
    ('TIME    ELF','time.elf'),
    ('CALC    ELF','calc.elf'),
    ('PFTEST  ELF','pftest.elf'),
]:
    p = os.path.join(BUILD, fn)
    if os.path.exists(p):
        add_file(name, open(p, 'rb').read())
add_file('README  TXT', b'Welcome to MicroDOSL!\nPersistent FAT12 disk.\n')
add_file('P       TXT', b'hello from disk file p.txt\n')
add_file('SYSTEM  INF', b'OS=MicroDOSL\nVERSION=0.4.0\nFS=FAT12\nARCH=i686\n')

with open(IMG, 'wb') as f:
    f.write(img)
print('fs image:', IMG)
