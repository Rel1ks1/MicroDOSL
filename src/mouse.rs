use crate::ports::{inb, outb};

const STATUS_PORT: u16 = 0x64;
const DATA_PORT: u16 = 0x60;

static mut PACKET: [u8; 3] = [0; 3];
static mut PACKET_INDEX: usize = 0;
static mut MOUSE_X: i32 = 400;
static mut MOUSE_Y: i32 = 300;
static mut MOUSE_BUTTONS: u8 = 0;

fn wait_write() {
    for _ in 0..100_000 {
        if inb(STATUS_PORT) & 0x02 == 0 {
            return;
        }
    }
}

fn wait_read() -> bool {
    for _ in 0..100_000 {
        if inb(STATUS_PORT) & 0x01 != 0 {
            return true;
        }
    }
    false
}

fn mouse_write(cmd: u8) {
    wait_write();
    outb(STATUS_PORT, 0xD4);
    wait_write();
    outb(DATA_PORT, cmd);
}

fn mouse_read() -> u8 {
    wait_read();
    inb(DATA_PORT)
}

pub fn init() {
    // Enable auxiliary mouse device
    wait_write();
    outb(STATUS_PORT, 0xA8);

    // Enable IRQ12 in controller command byte (helps on some setups)
    wait_write();
    outb(STATUS_PORT, 0x20);
    if wait_read() {
        let mut status = inb(DATA_PORT);
        status |= 0x02;  // enable IRQ12
        status &= !0x20; // enable mouse clock
        wait_write();
        outb(STATUS_PORT, 0x60);
        wait_write();
        outb(DATA_PORT, status);
    }

    // Set defaults
    mouse_write(0xF6);
    let _ack = mouse_read();

    // Enable packet streaming
    mouse_write(0xF4);
    let _ack = mouse_read();

    unsafe {
        PACKET_INDEX = 0;
        MOUSE_X = 400;
        MOUSE_Y = 300;
        MOUSE_BUTTONS = 0;
    }
}

static mut KEY_QUEUE: [u8; 32] = [0; 32];
static mut KEY_HEAD: usize = 0;
static mut KEY_TAIL: usize = 0;

pub fn push_key(sc: u8) {
    unsafe {
        let next = (KEY_HEAD + 1) % 32;
        if next != KEY_TAIL {
            KEY_QUEUE[KEY_HEAD] = sc;
            KEY_HEAD = next;
        }
    }
}

pub fn pop_key() -> Option<u8> {
    unsafe {
        if KEY_HEAD == KEY_TAIL { return None; }
        let v = KEY_QUEUE[KEY_TAIL];
        KEY_TAIL = (KEY_TAIL + 1) % 32;
        Some(v)
    }
}

pub fn poll() {
    // Legacy polling mode (disabled when IRQ-driven input is active).
    // Kept for fallback/debug.
    for _ in 0..64 {
        let status = inb(STATUS_PORT);
        if status & 0x01 == 0 {
            break;
        }
        let byte = inb(DATA_PORT);
        if status & 0x20 == 0 {
            push_key(byte);
            continue;
        }
        unsafe {
            handle_mouse_byte(byte);
        }
    }
}

pub unsafe fn handle_mouse_byte(byte: u8) {
    // sync: first byte must have bit 3 set
    if PACKET_INDEX == 0 && (byte & 0x08) == 0 {
        return;
    }
    PACKET[PACKET_INDEX] = byte;
    PACKET_INDEX += 1;
    if PACKET_INDEX < 3 {
        return;
    }
    PACKET_INDEX = 0;

    let flags = PACKET[0];
    let x_raw = PACKET[1] as i32;
    let y_raw = PACKET[2] as i32;

    // discard overflow packets
    if flags & 0x40 != 0 || flags & 0x80 != 0 {
        return;
    }

    let mut dx = x_raw;
    let mut dy = y_raw;
    if flags & 0x10 != 0 { dx |= !0xFF; } // sign extend
    if flags & 0x20 != 0 { dy |= !0xFF; }

    MOUSE_X += dx;
    MOUSE_Y -= dy; // PS/2 Y is inverted

    if MOUSE_X < 0 { MOUSE_X = 0; }
    if MOUSE_Y < 0 { MOUSE_Y = 0; }
    if MOUSE_X >= crate::graphics::WIDTH as i32 { MOUSE_X = crate::graphics::WIDTH as i32 - 1; }
    if MOUSE_Y >= crate::graphics::HEIGHT as i32 { MOUSE_Y = crate::graphics::HEIGHT as i32 - 1; }

    MOUSE_BUTTONS = flags & 0x07;
    crate::events::push_event(crate::events::InputEvent::Mouse {
        x: MOUSE_X,
        y: MOUSE_Y,
        buttons: MOUSE_BUTTONS,
    });
    crate::sched::wake_input_task();
}

pub fn state() -> (i32, i32, u8) {
    unsafe { (MOUSE_X, MOUSE_Y, MOUSE_BUTTONS) }
}

pub fn left_pressed() -> bool {
    unsafe { MOUSE_BUTTONS & 0x01 != 0 }
}
