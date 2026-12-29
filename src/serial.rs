use core::fmt;

use crate::ports::{inb, outb};

const COM1: u16 = 0x3F8;

pub fn init() {
    outb(COM1 + 1, 0x00); // Disable interrupts
    outb(COM1 + 3, 0x80); // Enable DLAB
    outb(COM1 + 0, 0x03); // Baud divisor low (38400)
    outb(COM1 + 1, 0x00); // Baud divisor high
    outb(COM1 + 3, 0x03); // 8N1
    outb(COM1 + 2, 0xC7); // FIFO
    outb(COM1 + 4, 0x0B); // IRQs enabled, RTS/DSR
}

fn is_transmit_empty() -> bool {
    inb(COM1 + 5) & 0x20 != 0
}

fn write_byte(byte: u8) {
    while !is_transmit_empty() {
        core::hint::spin_loop();
    }
    outb(COM1, byte);
}

struct SerialPort;

impl fmt::Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                write_byte(b'\r');
            }
            write_byte(byte);
        }
        Ok(())
    }
}

pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    SerialPort.write_fmt(args).ok();
}
