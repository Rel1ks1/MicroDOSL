use core::fmt;
use core::ptr::{read_volatile, write_volatile};

pub const BUFFER_HEIGHT: usize = 25;
pub const BUFFER_WIDTH: usize = 80;
const VGA_BUFFER_ADDR: usize = 0xb8000;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct ColorCode(u8);

impl ColorCode {
    pub const fn new(foreground: Color, background: Color) -> Self {
        Self((background as u8) << 4 | (foreground as u8))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct ScreenChar {
    ascii_character: u8,
    color_code: ColorCode,
}

pub struct Writer {
    pub column: usize,
    pub row: usize,
    pub color_code: ColorCode,
    pub min_row: usize,
    pub max_row: usize,
}

impl Writer {
    pub const fn new() -> Self {
        Self {
            column: 0,
            row: 0,
            color_code: ColorCode::new(Color::LightGreen, Color::Black),
            min_row: 0,
            max_row: BUFFER_HEIGHT,
        }
    }

    pub fn set_color(&mut self, fg: Color, bg: Color) {
        self.color_code = ColorCode::new(fg, bg);
    }

    pub fn set_region(&mut self, min_row: usize, max_row: usize) {
        self.min_row = min_row;
        self.max_row = max_row.min(BUFFER_HEIGHT);
        if self.row < self.min_row || self.row >= self.max_row {
            self.row = self.min_row;
            self.column = 0;
        }
    }

    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            0x08 => self.backspace(),
            byte => {
                if self.column >= BUFFER_WIDTH {
                    self.new_line();
                }
                let row = self.row;
                let col = self.column;
                let color_code = self.color_code;
                write_screen_char(
                    row,
                    col,
                    ScreenChar {
                        ascii_character: byte,
                        color_code,
                    },
                );
                self.column += 1;
            }
        }
    }

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' | 0x08 => self.write_byte(byte),
                _ => self.write_byte(0xfe),
            }
        }
    }

    fn new_line(&mut self) {
        self.column = 0;
        if self.row + 1 < self.max_row {
            self.row += 1;
        } else {
            self.scroll_up();
        }
    }

    fn scroll_up(&mut self) {
        for row in (self.min_row + 1)..self.max_row {
            for col in 0..BUFFER_WIDTH {
                let character = read_screen_char(row, col);
                write_screen_char(row - 1, col, character);
            }
        }
        self.clear_row(self.max_row - 1);
    }

    pub fn clear_row(&mut self, row: usize) {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: self.color_code,
        };
        for col in 0..BUFFER_WIDTH {
            write_screen_char(row, col, blank);
        }
    }

    pub fn clear_screen(&mut self) {
        let old = self.color_code;
        let _ = old;
        for row in 0..BUFFER_HEIGHT {
            self.clear_row(row);
        }
        self.row = self.min_row;
        self.column = 0;
    }

    pub fn clear_region(&mut self) {
        for row in self.min_row..self.max_row {
            self.clear_row(row);
        }
        self.row = self.min_row;
        self.column = 0;
    }

    pub fn backspace(&mut self) {
        if self.column > 0 {
            self.column -= 1;
            let row = self.row;
            let col = self.column;
            let blank = ScreenChar {
                ascii_character: b' ',
                color_code: self.color_code,
            };
            write_screen_char(row, col, blank);
        }
    }

    pub fn write_at(&mut self, row: usize, col: usize, s: &str, fg: Color, bg: Color) {
        let saved_row = self.row;
        let saved_col = self.column;
        let saved_color = self.color_code;
        self.row = row.min(BUFFER_HEIGHT - 1);
        self.column = col.min(BUFFER_WIDTH - 1);
        self.color_code = ColorCode::new(fg, bg);
        for byte in s.bytes() {
            if self.column >= BUFFER_WIDTH || self.row >= BUFFER_HEIGHT {
                break;
            }
            match byte {
                0x20..=0x7e => {
                    write_screen_char(
                        self.row,
                        self.column,
                        ScreenChar {
                            ascii_character: byte,
                            color_code: self.color_code,
                        },
                    );
                    self.column += 1;
                }
                _ => {}
            }
        }
        self.row = saved_row;
        self.column = saved_col;
        self.color_code = saved_color;
    }

    pub fn fill_row(&mut self, row: usize, ch: u8, fg: Color, bg: Color) {
        let color = ColorCode::new(fg, bg);
        for col in 0..BUFFER_WIDTH {
            write_screen_char(row, col, ScreenChar { ascii_character: ch, color_code: color });
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

fn buffer_ptr(row: usize, col: usize) -> *mut ScreenChar {
    let offset = row * BUFFER_WIDTH + col;
    (VGA_BUFFER_ADDR as *mut ScreenChar).wrapping_add(offset)
}

fn read_screen_char(row: usize, col: usize) -> ScreenChar {
    unsafe { read_volatile(buffer_ptr(row, col)) }
}

fn write_screen_char(row: usize, col: usize, character: ScreenChar) {
    unsafe { write_volatile(buffer_ptr(row, col), character) }
}

struct GlobalWriter {
    inner: core::cell::UnsafeCell<Writer>,
}

unsafe impl Sync for GlobalWriter {}

static WRITER: GlobalWriter = GlobalWriter {
    inner: core::cell::UnsafeCell::new(Writer::new()),
};

fn with_writer<R>(f: impl FnOnce(&mut Writer) -> R) -> R {
    unsafe { f(&mut *WRITER.inner.get()) }
}

pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    with_writer(|w| {
        w.write_fmt(args).ok();
    });
    crate::serial::_print(args);
}

pub fn clear_screen() {
    with_writer(|w| w.clear_screen());
}

pub fn set_color(fg: Color, bg: Color) {
    with_writer(|w| w.set_color(fg, bg));
}

pub fn set_region(min_row: usize, max_row: usize) {
    with_writer(|w| w.set_region(min_row, max_row));
}

pub fn clear_region() {
    with_writer(|w| w.clear_region());
}

pub fn write_at(row: usize, col: usize, s: &str, fg: Color, bg: Color) {
    with_writer(|w| w.write_at(row, col, s, fg, bg));
}

pub fn fill_row(row: usize, ch: u8, fg: Color, bg: Color) {
    with_writer(|w| w.fill_row(row, ch, fg, bg));
}

pub fn backspace() {
    with_writer(|w| w.backspace());
}

pub fn set_cursor(row: usize, col: usize) {
    with_writer(|w| {
        w.row = row.min(BUFFER_HEIGHT - 1);
        w.column = col.min(BUFFER_WIDTH - 1);
    });
}

pub fn get_cursor() -> (usize, usize) {
    with_writer(|w| (w.row, w.column))
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga_buffer::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}
