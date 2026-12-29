use crate::font::FONT_8X16;

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

pub const BLACK: Color = Color::rgb(0, 0, 0);
pub const WHITE: Color = Color::rgb(255, 255, 255);
pub const BLUE: Color = Color::rgb(30, 80, 160);
pub const DARK_BLUE: Color = Color::rgb(16, 32, 64);
pub const LIGHT_BLUE: Color = Color::rgb(80, 140, 220);
pub const GRAY: Color = Color::rgb(200, 200, 200);
pub const DARK_GRAY: Color = Color::rgb(70, 70, 80);
pub const LIGHT_GRAY: Color = Color::rgb(235, 235, 235);
pub const GREEN: Color = Color::rgb(60, 170, 90);
pub const RED: Color = Color::rgb(200, 60, 60);
pub const YELLOW: Color = Color::rgb(240, 210, 80);
pub const CYAN: Color = Color::rgb(70, 200, 200);
pub const WINDOW_BG: Color = Color::rgb(245, 245, 245);
pub const TITLE_BAR: Color = Color::rgb(30, 90, 170);

static mut FB_ADDR: usize = 0;
static mut FB_PITCH: usize = 0;
static mut FB_WIDTH: usize = 0;
static mut FB_HEIGHT: usize = 0;
static mut FB_BPP: u8 = 0;
static mut FB_READY: bool = false;

pub fn init_from_multiboot(magic: u32, info_addr: u32) -> bool {
    if magic != 0x2BADB002 {
        return false;
    }
    unsafe {
        let info = info_addr as *const u32;
        let flags = core::ptr::read_unaligned(info);
        // bit 12: framebuffer info
        if flags & (1 << 12) == 0 {
            return false;
        }
        let fb_addr_low = core::ptr::read_unaligned((info_addr as usize + 88) as *const u32);
        let fb_addr_high = core::ptr::read_unaligned((info_addr as usize + 92) as *const u32);
        let fb_pitch = core::ptr::read_unaligned((info_addr as usize + 96) as *const u32);
        let fb_width = core::ptr::read_unaligned((info_addr as usize + 100) as *const u32);
        let fb_height = core::ptr::read_unaligned((info_addr as usize + 104) as *const u32);
        let fb_bpp = core::ptr::read_unaligned((info_addr as usize + 108) as *const u8);
        let fb_type = core::ptr::read_unaligned((info_addr as usize + 109) as *const u8);

        let addr = ((fb_addr_high as usize) << 32) | (fb_addr_low as usize);
        if addr == 0 || fb_width == 0 || fb_height == 0 || fb_pitch == 0 {
            return false;
        }
        // Support RGB framebuffer (type 1) and direct color
        if fb_type != 1 && fb_type != 0 {
            // type 0 is indexed sometimes on qemu; but usually 1
            // allow anyway for qemu
        }
        if fb_bpp != 32 && fb_bpp != 24 {
            return false;
        }

        FB_ADDR = addr;
        FB_PITCH = fb_pitch as usize;
        FB_WIDTH = fb_width as usize;
        FB_HEIGHT = fb_height as usize;
        FB_BPP = fb_bpp;
        FB_READY = true;
        true
    }
}

pub fn is_ready() -> bool {
    unsafe { FB_READY }
}

pub fn width() -> usize { unsafe { FB_WIDTH } }
pub fn height() -> usize { unsafe { FB_HEIGHT } }

#[inline]
pub fn put_pixel(x: i32, y: i32, color: Color) {
    unsafe {
        if !FB_READY { return; }
        if x < 0 || y < 0 { return; }
        let x = x as usize;
        let y = y as usize;
        if x >= FB_WIDTH || y >= FB_HEIGHT { return; }
        let offset = y * FB_PITCH + x * ((FB_BPP as usize) / 8);
        let ptr = (FB_ADDR + offset) as *mut u8;
        // BGRX for 32bpp
        core::ptr::write_volatile(ptr, color.b);
        core::ptr::write_volatile(ptr.add(1), color.g);
        core::ptr::write_volatile(ptr.add(2), color.r);
        if FB_BPP == 32 {
            core::ptr::write_volatile(ptr.add(3), 0);
        }
    }
}

pub fn fill_rect(x: i32, y: i32, w: i32, h: i32, color: Color) {
    if w <= 0 || h <= 0 { return; }
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(width() as i32);
    let y1 = (y + h).min(height() as i32);
    let mut yy = y0;
    while yy < y1 {
        let mut xx = x0;
        while xx < x1 {
            put_pixel(xx, yy, color);
            xx += 1;
        }
        yy += 1;
    }
}

pub fn draw_rect(x: i32, y: i32, w: i32, h: i32, color: Color) {
    draw_hline(x, y, w, color);
    draw_hline(x, y + h - 1, w, color);
    draw_vline(x, y, h, color);
    draw_vline(x + w - 1, y, h, color);
}

pub fn draw_hline(x: i32, y: i32, w: i32, color: Color) {
    let mut i = 0;
    while i < w {
        put_pixel(x + i, y, color);
        i += 1;
    }
}

pub fn draw_vline(x: i32, y: i32, h: i32, color: Color) {
    let mut i = 0;
    while i < h {
        put_pixel(x, y + i, color);
        i += 1;
    }
}

pub fn clear(color: Color) {
    fill_rect(0, 0, width() as i32, height() as i32, color);
}

pub fn draw_char(x: i32, y: i32, ch: char, fg: Color, bg: Option<Color>) {
    let c = ch as usize;
    let idx = if c < 256 { c } else { b'?' as usize };
    let glyph = &FONT_8X16[idx * 16..idx * 16 + 16];
    let mut row = 0;
    while row < 16 {
        let bits = glyph[row];
        let mut col = 0;
        while col < 8 {
            let on = (bits & (0x80 >> col)) != 0;
            if on {
                put_pixel(x + col as i32, y + row as i32, fg);
            } else if let Some(bg) = bg {
                put_pixel(x + col as i32, y + row as i32, bg);
            }
            col += 1;
        }
        row += 1;
    }
}

pub fn draw_string(x: i32, y: i32, s: &str, fg: Color, bg: Option<Color>) {
    let mut cx = x;
    for ch in s.chars() {
        draw_char(cx, y, ch, fg, bg);
        cx += 8;
    }
}

pub fn draw_string_scaled(x: i32, y: i32, s: &str, fg: Color, bg: Option<Color>, scale: i32) {
    let mut cx = x;
    for ch in s.chars() {
        draw_char_scaled(cx, y, ch, fg, bg, scale);
        cx += 8 * scale;
    }
}

pub fn draw_char_scaled(x: i32, y: i32, ch: char, fg: Color, bg: Option<Color>, scale: i32) {
    let c = ch as usize;
    let idx = if c < 256 { c } else { b'?' as usize };
    let glyph = &FONT_8X16[idx * 16..idx * 16 + 16];
    let mut row = 0;
    while row < 16 {
        let bits = glyph[row];
        let mut col = 0;
        while col < 8 {
            let on = (bits & (0x80 >> col)) != 0;
            let px = x + col as i32 * scale;
            let py = y + row as i32 * scale;
            if on {
                fill_rect(px, py, scale, scale, fg);
            } else if let Some(bg) = bg {
                fill_rect(px, py, scale, scale, bg);
            }
            col += 1;
        }
        row += 1;
    }
}

pub fn draw_shadow_rect(x: i32, y: i32, w: i32, h: i32, color: Color) {
    fill_rect(x + 4, y + 4, w, h, Color::rgb(20, 20, 20));
    fill_rect(x, y, w, h, color);
}

pub fn blit_rect(src_x: i32, src_y: i32, w: i32, h: i32, dst_x: i32, dst_y: i32) {
    // simple copy (works for non-overlapping; for simplicity assume ok)
    let mut y = 0;
    while y < h {
        let mut x = 0;
        while x < w {
            let color = get_pixel(src_x + x, src_y + y);
            put_pixel(dst_x + x, dst_y + y, color);
            x += 1;
        }
        y += 1;
    }
}

pub fn get_pixel(x: i32, y: i32) -> Color {
    unsafe {
        if !FB_READY { return BLACK; }
        if x < 0 || y < 0 { return BLACK; }
        let x = x as usize;
        let y = y as usize;
        if x >= FB_WIDTH || y >= FB_HEIGHT { return BLACK; }
        let offset = y * FB_PITCH + x * ((FB_BPP as usize) / 8);
        let ptr = (FB_ADDR + offset) as *const u8;
        let b = core::ptr::read_volatile(ptr);
        let g = core::ptr::read_volatile(ptr.add(1));
        let r = core::ptr::read_volatile(ptr.add(2));
        Color::rgb(r, g, b)
    }
}
