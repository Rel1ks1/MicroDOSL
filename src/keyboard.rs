use crate::mouse;

static mut SHIFT: bool = false;
static mut CAPS: bool = false;

pub const KEY_UP: char = '\x11';
pub const KEY_DOWN: char = '\x12';
pub const KEY_LEFT: char = '\x13';
pub const KEY_RIGHT: char = '\x14';
pub const KEY_PGUP: char = '\x15';
pub const KEY_PGDN: char = '\x16';
pub const KEY_HOME: char = '\x01';
pub const KEY_END: char = '\x05';
pub const KEY_DELETE: char = '\x7f';

pub fn read_char() -> Option<char> {
    let scancode = mouse::pop_key()?;

    // Extended scancode prefix
    if scancode == 0xE0 {
        let ext = mouse::pop_key()?;
        if ext & 0x80 != 0 {
            return None; // extended key release
        }
        return match ext {
            0x48 => Some(KEY_UP),
            0x50 => Some(KEY_DOWN),
            0x4B => Some(KEY_LEFT),
            0x4D => Some(KEY_RIGHT),
            0x49 => Some(KEY_PGUP),
            0x51 => Some(KEY_PGDN),
            0x47 => Some(KEY_HOME),
            0x4F => Some(KEY_END),
            0x53 => Some(KEY_DELETE),
            _ => None,
        };
    }

    // Key release
    if scancode & 0x80 != 0 {
        let released = scancode & 0x7F;
        unsafe {
            if released == 0x2A || released == 0x36 {
                SHIFT = false;
            }
        }
        return None;
    }

    unsafe {
        match scancode {
            0x2A | 0x36 => {
                SHIFT = true;
                return None;
            }
            0x3A => {
                CAPS = !CAPS;
                return None;
            }
            _ => {}
        }

        let shift = SHIFT;
        let caps = CAPS;
        let ch = match scancode {
            0x02 => if shift { '!' } else { '1' },
            0x03 => if shift { '@' } else { '2' },
            0x04 => if shift { '#' } else { '3' },
            0x05 => if shift { '$' } else { '4' },
            0x06 => if shift { '%' } else { '5' },
            0x07 => if shift { '^' } else { '6' },
            0x08 => if shift { '&' } else { '7' },
            0x09 => if shift { '*' } else { '8' },
            0x0A => if shift { '(' } else { '9' },
            0x0B => if shift { ')' } else { '0' },
            0x0C => if shift { '_' } else { '-' },
            0x0D => if shift { '+' } else { '=' },
            0x0E => '\x08', // backspace
            0x0F => '\t',
            0x10 => letter('q', shift, caps),
            0x11 => letter('w', shift, caps),
            0x12 => letter('e', shift, caps),
            0x13 => letter('r', shift, caps),
            0x14 => letter('t', shift, caps),
            0x15 => letter('y', shift, caps),
            0x16 => letter('u', shift, caps),
            0x17 => letter('i', shift, caps),
            0x18 => letter('o', shift, caps),
            0x19 => letter('p', shift, caps),
            0x1A => if shift { '{' } else { '[' },
            0x1B => if shift { '}' } else { ']' },
            0x1C => '\n',
            0x1E => letter('a', shift, caps),
            0x1F => letter('s', shift, caps),
            0x20 => letter('d', shift, caps),
            0x21 => letter('f', shift, caps),
            0x22 => letter('g', shift, caps),
            0x23 => letter('h', shift, caps),
            0x24 => letter('j', shift, caps),
            0x25 => letter('k', shift, caps),
            0x26 => letter('l', shift, caps),
            0x27 => if shift { ':' } else { ';' },
            0x28 => if shift { '"' } else { '\'' },
            0x29 => if shift { '~' } else { '`' },
            0x2B => if shift { '|' } else { '\\' },
            0x2C => letter('z', shift, caps),
            0x2D => letter('x', shift, caps),
            0x2E => letter('c', shift, caps),
            0x2F => letter('v', shift, caps),
            0x30 => letter('b', shift, caps),
            0x31 => letter('n', shift, caps),
            0x32 => letter('m', shift, caps),
            0x33 => if shift { '<' } else { ',' },
            0x34 => if shift { '>' } else { '.' },
            0x35 => if shift { '?' } else { '/' },
            0x39 => ' ',
            _ => return None,
        };
        Some(ch)
    }
}

fn letter(base: char, shift: bool, caps: bool) -> char {
    let upper = shift ^ caps;
    if upper { base.to_ascii_uppercase() } else { base }
}
