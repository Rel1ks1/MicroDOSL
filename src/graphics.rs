use crate::font;
use crate::ports::{inl, inw, outl, outw};

pub const WIDTH: usize = 800;
pub const HEIGHT: usize = 600;

const VBE_DISPI_IOPORT_INDEX: u16 = 0x01CE;
const VBE_DISPI_IOPORT_DATA: u16 = 0x01CF;
const VBE_DISPI_INDEX_ID: u16 = 0x0;
const VBE_DISPI_INDEX_XRES: u16 = 0x1;
const VBE_DISPI_INDEX_YRES: u16 = 0x2;
const VBE_DISPI_INDEX_BPP: u16 = 0x3;
const VBE_DISPI_INDEX_ENABLE: u16 = 0x4;
const VBE_DISPI_DISABLED: u16 = 0x00;
const VBE_DISPI_ENABLED: u16 = 0x01;
const VBE_DISPI_LFB_ENABLED: u16 = 0x40;

static mut FB_ADDR: usize = 0;
static mut BACKBUFFER: [u32; WIDTH * HEIGHT] = [0; WIDTH * HEIGHT];

const CURSOR_W: usize = 12;
const CURSOR_H: usize = 16;
static mut CURSOR_BG: [u32; CURSOR_W * CURSOR_H] = [0; CURSOR_W * CURSOR_H];
static mut CURSOR_SAVED_X: i32 = -1;
static mut CURSOR_SAVED_Y: i32 = -1;
static mut CURSOR_SAVED: bool = false;

fn bga_write(index: u16, value: u16) {
    outw(VBE_DISPI_IOPORT_INDEX, index);
    outw(VBE_DISPI_IOPORT_DATA, value);
}
fn bga_read(index: u16) -> u16 {
    outw(VBE_DISPI_IOPORT_INDEX, index);
    inw(VBE_DISPI_IOPORT_DATA)
}

fn pci_read(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    let address: u32 = (1u32 << 31)
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xFC);
    outl(0xCF8, address);
    inl(0xCFC)
}

fn find_lfb() -> usize {
    for dev in 0u8..32 {
        let id = pci_read(0, dev, 0, 0x00);
        let vendor = (id & 0xFFFF) as u16;
        let device = ((id >> 16) & 0xFFFF) as u16;
        if vendor == 0x1234 && device == 0x1111 {
            let bar0 = pci_read(0, dev, 0, 0x10);
            return (bar0 & 0xFFFF_FFF0) as usize;
        }
    }
    0xFD00_0000
}

pub fn lfb_addr() -> usize {
    unsafe { FB_ADDR }
}

pub fn init() {
    let fb = find_lfb();
    unsafe { FB_ADDR = fb; }
    bga_write(VBE_DISPI_INDEX_ENABLE, VBE_DISPI_DISABLED);
    bga_write(VBE_DISPI_INDEX_XRES, WIDTH as u16);
    bga_write(VBE_DISPI_INDEX_YRES, HEIGHT as u16);
    bga_write(VBE_DISPI_INDEX_BPP, 32);
    bga_write(VBE_DISPI_INDEX_ENABLE, VBE_DISPI_ENABLED | VBE_DISPI_LFB_ENABLED);
    let _ = bga_read(VBE_DISPI_INDEX_ID);
}

#[inline]
pub fn put_pixel(x: i32, y: i32, color: u32) {
    if x < 0 || y < 0 { return; }
    let (x, y) = (x as usize, y as usize);
    if x >= WIDTH || y >= HEIGHT { return; }
    unsafe { BACKBUFFER[y * WIDTH + x] = color; }
}

#[inline]
fn put_pixel_front(x: i32, y: i32, color: u32) {
    if x < 0 || y < 0 { return; }
    let (x, y) = (x as usize, y as usize);
    if x >= WIDTH || y >= HEIGHT { return; }
    unsafe {
        let fb = FB_ADDR as *mut u32;
        if fb.is_null() { return; }
        core::ptr::write_volatile(fb.add(y * WIDTH + x), color);
    }
}

#[inline]
fn get_pixel_back(x: i32, y: i32) -> u32 {
    if x < 0 || y < 0 { return 0; }
    let (x, y) = (x as usize, y as usize);
    if x >= WIDTH || y >= HEIGHT { return 0; }
    unsafe { BACKBUFFER[y * WIDTH + x] }
}

pub fn fill_rect(x: i32, y: i32, w: i32, h: i32, color: u32) {
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = ((x + w).min(WIDTH as i32)).max(0) as usize;
    let y1 = ((y + h).min(HEIGHT as i32)).max(0) as usize;
    if x1 <= x0 || y1 <= y0 { return; }
    unsafe {
        for yy in y0..y1 {
            let row = yy * WIDTH;
            let mut xx = x0;
            while xx < x1 {
                BACKBUFFER[row + xx] = color;
                xx += 1;
            }
        }
    }
}

pub fn draw_rect(x: i32, y: i32, w: i32, h: i32, color: u32) {
    fill_rect(x, y, w, 1, color);
    fill_rect(x, y + h - 1, w, 1, color);
    fill_rect(x, y, 1, h, color);
    fill_rect(x + w - 1, y, 1, h, color);
}

pub fn draw_char(x: i32, y: i32, ch: u8, fg: u32, bg: Option<u32>) {
    let idx = if ch >= font::FONT_FIRST && ch <= font::FONT_LAST {
        (ch - font::FONT_FIRST) as usize
    } else {
        ('?' as u8 - font::FONT_FIRST) as usize
    };
    let glyph = font::FONT_DATA[idx];
    for row in 0..font::FONT_H {
        let bits = glyph[row];
        for col in 0..font::FONT_W {
            let on = (bits & (1 << (7 - col))) != 0;
            if on {
                put_pixel(x + col as i32, y + row as i32, fg);
            } else if let Some(bg) = bg {
                put_pixel(x + col as i32, y + row as i32, bg);
            }
        }
    }
}

pub fn draw_text(x: i32, y: i32, text: &str, fg: u32, bg: Option<u32>) {
    let mut cx = x;
    let mut cy = y;
    for &b in text.as_bytes() {
        if b == b'\n' {
            cx = x;
            cy += font::FONT_H as i32;
            continue;
        }
        draw_char(cx, cy, b, fg, bg);
        cx += font::FONT_W as i32;
    }
}

pub fn draw_text_scaled(x: i32, y: i32, text: &str, fg: u32, scale: i32) {
    let mut cx = x;
    for &b in text.as_bytes() {
        let idx = if b >= font::FONT_FIRST && b <= font::FONT_LAST {
            (b - font::FONT_FIRST) as usize
        } else {
            ('?' as u8 - font::FONT_FIRST) as usize
        };
        let glyph = font::FONT_DATA[idx];
        for row in 0..font::FONT_H {
            let bits = glyph[row];
            for col in 0..font::FONT_W {
                if (bits & (1 << (7 - col))) != 0 {
                    fill_rect(cx + col as i32 * scale, y + row as i32 * scale, scale, scale, fg);
                }
            }
        }
        cx += (font::FONT_W as i32) * scale;
    }
}

pub fn present() {
    unsafe {
        let fb = FB_ADDR as *mut u32;
        if fb.is_null() { return; }
        core::ptr::copy_nonoverlapping(BACKBUFFER.as_ptr(), fb, WIDTH * HEIGHT);
        CURSOR_SAVED = false;
    }
}

pub fn clear(color: u32) {
    unsafe {
        let mut i = 0usize;
        let total = WIDTH * HEIGHT;
        while i < total {
            BACKBUFFER[i] = color;
            i += 1;
        }
    }
}

pub fn draw_cursor(x: i32, y: i32) {
    unsafe {
        // restore previous cursor background
        if CURSOR_SAVED {
            let sx = CURSOR_SAVED_X;
            let sy = CURSOR_SAVED_Y;
            let mut j = 0usize;
            let mut row = 0i32;
            while row < CURSOR_H as i32 {
                let mut col = 0i32;
                while col < CURSOR_W as i32 {
                    put_pixel_front(sx + col, sy + row, CURSOR_BG[j]);
                    j += 1;
                    col += 1;
                }
                row += 1;
            }
        }

        // save new background
        let mut j = 0usize;
        let mut row = 0i32;
        while row < CURSOR_H as i32 {
            let mut col = 0i32;
            while col < CURSOR_W as i32 {
                CURSOR_BG[j] = get_pixel_back(x + col, y + row);
                j += 1;
                col += 1;
            }
            row += 1;
        }
        CURSOR_SAVED_X = x;
        CURSOR_SAVED_Y = y;
        CURSOR_SAVED = true;

        // draw cursor on front
        let cursor: [&[u8]; 16] = [
            b"X           ",
            b"XX          ",
            b"X.X         ",
            b"X..X        ",
            b"X...X       ",
            b"X....X      ",
            b"X.....X     ",
            b"X......X    ",
            b"X.......X   ",
            b"X........X  ",
            b"X.....XXXXX ",
            b"X..X..X     ",
            b"X.X X..X    ",
            b"XX  X..X    ",
            b"     X..X   ",
            b"      XX    ",
        ];
        let mut cy = 0i32;
        for row in cursor.iter() {
            let mut cx = 0i32;
            for &ch in row.iter() {
                if ch == b'X' {
                    put_pixel_front(x + cx, y + cy, 0x000000);
                } else if ch == b'.' {
                    put_pixel_front(x + cx, y + cy, 0xFFFFFF);
                }
                cx += 1;
            }
            cy += 1;
        }
    }
}

pub fn draw_bitmap_32(x: i32, y: i32, icon: &[u32; 32], color: u32) {
    let mut row = 0i32;
    while row < 32 {
        let bits = icon[row as usize];
        let mut col = 0i32;
        while col < 32 {
            let mask = 1u32 << (31 - col);
            if (bits & mask) != 0 {
                put_pixel(x + col, y + row, color);
            }
            col += 1;
        }
        row += 1;
    }
}

pub fn draw_bitmap_32_scaled(x: i32, y: i32, icon: &[u32; 32], color: u32, scale: i32) {
    let mut row = 0i32;
    while row < 32 {
        let bits = icon[row as usize];
        let mut col = 0i32;
        while col < 32 {
            let mask = 1u32 << (31 - col);
            if (bits & mask) != 0 {
                fill_rect(x + col * scale, y + row * scale, scale, scale, color);
            }
            col += 1;
        }
        row += 1;
    }
}

pub const WHITE: u32 = 0xFFFFFF;
pub const GRAY: u32 = 0xC0C0C0;
pub const DARK_GRAY: u32 = 0x404040;
pub const LIGHT_GRAY: u32 = 0xE5E5E5;
pub const RED: u32 = 0xD14A4A;
pub const TASKBAR: u32 = 0x1F2937;
pub const WINDOW_BG: u32 = 0xF7F7F7;
pub const TITLE_BLUE: u32 = 0x2563EB;
