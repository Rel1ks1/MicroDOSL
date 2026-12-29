use crate::keyboard;
use crate::{print, println};
use crate::ports::{inb, outb, outw};
use crate::vga_buffer::{self, Color};

const MAX_INPUT: usize = 128;

pub fn run() {
    draw_desktop();
    prompt_loop();
}

fn draw_desktop() {
    vga_buffer::set_color(Color::LightGray, Color::Black);
    vga_buffer::clear_screen();

    // Верхняя панель
    vga_buffer::fill_row(0, b' ', Color::Black, Color::LightCyan);
    vga_buffer::write_at(0, 1, " Rust OS Desktop v0.1.0 ", Color::Black, Color::LightCyan);
    vga_buffer::write_at(0, 52, " help | ls | clear | shutdown ", Color::Black, Color::LightCyan);

    // Нижняя панель
    vga_buffer::fill_row(24, b' ', Color::Black, Color::DarkGray);
    vga_buffer::write_at(24, 1, "F1-подсказка: help  |  Рабочий режим: shell  |  VGA 80x25", Color::White, Color::DarkGray);

    // Рабочая область
    vga_buffer::set_region(2, 24);
    vga_buffer::set_color(Color::LightGray, Color::Black);
    vga_buffer::clear_region();

    vga_buffer::set_color(Color::Yellow, Color::Black);
    println!("Добро пожаловать в Rust OS Desktop.");
    vga_buffer::set_color(Color::LightGray, Color::Black);
    println!("Введите 'help' для списка команд.");
    println!();
}

fn prompt_loop() {
    let mut buf = [0u8; MAX_INPUT];
    loop {
        vga_buffer::set_color(Color::LightGreen, Color::Black);
        print!("rustos> ");
        vga_buffer::set_color(Color::White, Color::Black);

        // очистка буфера
        let mut i = 0;
        while i < buf.len() {
            buf[i] = 0;
            i += 1;
        }

        let len = keyboard::read_line(&mut buf);
        let line = core::str::from_utf8(&buf[..len]).unwrap_or("");
        let line = trim(line);

        if line.is_empty() {
            continue;
        }

        handle_command(line);
    }
}

fn handle_command(line: &str) {
    let (cmd, args) = split_first(line);
    match cmd {
        "help" => cmd_help(),
        "clear" | "cls" => cmd_clear(),
        "about" => cmd_about(),
        "uname" => cmd_uname(),
        "echo" => {
            println!("{}", args);
        }
        "ls" => cmd_ls(),
        "cat" => cmd_cat(args),
        "time" => cmd_time(),
        "color" => cmd_color(args),
        "reboot" => cmd_reboot(),
        "shutdown" | "poweroff" => cmd_shutdown(),
        "desktop" => draw_desktop(),
        "pwd" => println!("/"),
        "whoami" => println!("root"),
        "calc" => cmd_calc(args),
        _ => {
            vga_buffer::set_color(Color::LightRed, Color::Black);
            print!("Неизвестная команда: ");
            vga_buffer::set_color(Color::White, Color::Black);
            println!("{}", cmd);
            println!("Введите 'help' для списка команд.");
        }
    }
}

fn cmd_help() {
    vga_buffer::set_color(Color::LightCyan, Color::Black);
    println!("Доступные команды:");
    vga_buffer::set_color(Color::White, Color::Black);
    println!("  help          - показать список команд");
    println!("  clear         - очистить рабочую область");
    println!("  about         - информация об ОС");
    println!("  uname         - информация о системе");
    println!("  echo <text>   - вывести текст");
    println!("  ls            - показать файлы (демо)");
    println!("  cat <file>    - показать содержимое файла");
    println!("  time          - показать время RTC (UTC)");
    println!("  calc <a op b> - калькулятор (пример: calc 7 * 8)");
    println!("  color <name>  - изменить цвет текста");
    println!("  desktop       - перерисовать рабочий стол");
    println!("  whoami        - текущий пользователь");
    println!("  pwd           - текущий путь");
    println!("  reboot        - перезагрузка");
    println!("  shutdown      - выключение (QEMU)");
}

fn cmd_about() {
    vga_buffer::set_color(Color::Yellow, Color::Black);
    println!("Rust OS v0.1.0");
    vga_buffer::set_color(Color::LightGray, Color::Black);
    println!("Минимальная учебная ОС на Rust.");
    println!("Архитектура: i686 (x86 protected mode)");
    println!("Загрузка: Multiboot1 (QEMU -kernel)");
    println!("Возможности: VGA-вывод, serial, клавиатура, shell.");
}

fn cmd_uname() {
    println!("RustOS 0.1.0 i686 bare-metal (rustc nightly)");
}

fn cmd_ls() {
    vga_buffer::set_color(Color::LightBlue, Color::Black);
    println!("docs/");
    vga_buffer::set_color(Color::White, Color::Black);
    println!("readme.txt");
    println!("hello.txt");
    println!("system.info");
}

fn cmd_cat(name: &str) {
    let name = trim(name);
    match name {
        "" => println!("Использование: cat <file>"),
        "readme.txt" => {
            println!("Rust OS - минимальная учебная операционная система.");
            println!("Написана на Rust без стандартной библиотеки.");
        }
        "hello.txt" => {
            println!("Привет из Rust OS!");
            println!("Этот файл хранится внутри ядра как демо-контент.");
        }
        "system.info" => {
            println!("kernel=rust-os");
            println!("version=0.1.0");
            println!("arch=i686");
            println!("mode=protected");
        }
        "docs/" => println!("cat: docs/ это каталог"),
        _ => {
            vga_buffer::set_color(Color::LightRed, Color::Black);
            print!("cat: файл не найден: ");
            vga_buffer::set_color(Color::White, Color::Black);
            println!("{}", name);
        }
    }
}

fn cmd_clear() {
    vga_buffer::set_color(Color::LightGray, Color::Black);
    vga_buffer::clear_region();
}

fn cmd_color(args: &str) {
    let name = trim(args);
    let color = match name {
        "green" => Some(Color::LightGreen),
        "white" => Some(Color::White),
        "cyan" => Some(Color::LightCyan),
        "yellow" => Some(Color::Yellow),
        "red" => Some(Color::LightRed),
        "blue" => Some(Color::LightBlue),
        "magenta" | "pink" => Some(Color::Pink),
        "gray" | "grey" => Some(Color::LightGray),
        "" => {
            println!("Использование: color <green|white|cyan|yellow|red|blue|pink|gray>");
            return;
        }
        _ => None,
    };

    match color {
        Some(c) => {
            vga_buffer::set_color(c, Color::Black);
            println!("Цвет текста изменён.");
        }
        None => {
            println!("Неизвестный цвет: {}", name);
        }
    }
}

fn cmd_reboot() {
    println!("Перезагрузка...");
    // Keyboard controller reset
    unsafe {
        // wait until input buffer empty
        let mut i = 0;
        while i < 100000 {
            if inb(0x64) & 0x02 == 0 {
                break;
            }
            i += 1;
        }
    }
    outb(0x64, 0xFE);
    // fallback
    loop {
        core::hint::spin_loop();
    }
}

fn cmd_shutdown() {
    println!("Выключение...");
    // QEMU ACPI poweroff (works on many qemu machine types)
    outw(0x604, 0x2000);
    outw(0xB004, 0x2000);
    outw(0x4004, 0x3400);
    // If still running, halt
    vga_buffer::set_color(Color::Yellow, Color::Black);
    println!("(Если система не выключилась, закройте окно QEMU.)");
    loop {
        unsafe { core::arch::asm!("hlt"); }
    }
}

fn cmd_time() {
    // Read RTC (local/UTC depending on CMOS setting)
    let seconds = read_rtc(0x00);
    let minutes = read_rtc(0x02);
    let hours = read_rtc(0x04);
    let day = read_rtc(0x07);
    let month = read_rtc(0x08);
    let year = read_rtc(0x09);

    let sec = bcd_to_bin(seconds);
    let min = bcd_to_bin(minutes);
    let hour = bcd_to_bin(hours);
    let d = bcd_to_bin(day);
    let m = bcd_to_bin(month);
    let y = bcd_to_bin(year) as u16 + 2000;

    println!("RTC: {:04}-{:02}-{:02} {:02}:{:02}:{:02} (CMOS)", y, m, d, hour, min, sec);
}

fn read_rtc(register: u8) -> u8 {
    outb(0x70, register);
    inb(0x71)
}

fn bcd_to_bin(value: u8) -> u8 {
    (value & 0x0F) + ((value / 16) * 10)
}

fn cmd_calc(args: &str) {
    let args = trim(args);
    if args.is_empty() {
        println!("Использование: calc <a> <+|-|*|/> <b>");
        return;
    }

    // Parse: number op number
    let mut parts = [""; 3];
    let mut count = 0usize;
    let mut start = 0usize;
    let bytes = args.as_bytes();
    let mut i = 0usize;
    while i <= bytes.len() {
        let is_sep = i == bytes.len() || bytes[i] == b' ';
        if is_sep {
            if i > start && count < 3 {
                parts[count] = &args[start..i];
                count += 1;
            }
            start = i + 1;
        }
        i += 1;
    }

    if count != 3 {
        println!("Использование: calc <a> <+|-|*|/> <b>");
        return;
    }

    let a = match parse_i64(parts[0]) {
        Some(v) => v,
        None => { println!("Ошибка: неверное число '{}'", parts[0]); return; }
    };
    let b = match parse_i64(parts[2]) {
        Some(v) => v,
        None => { println!("Ошибка: неверное число '{}'", parts[2]); return; }
    };
    let op = parts[1];

    let result = match op {
        "+" => Some(a + b),
        "-" => Some(a - b),
        "*" => Some(a * b),
        "/" => {
            if b == 0 {
                println!("Ошибка: деление на ноль");
                return;
            }
            Some(a / b)
        }
        _ => None,
    };

    match result {
        Some(r) => println!("= {}", r),
        None => println!("Ошибка: неизвестная операция '{}'", op),
    }
}

fn parse_i64(s: &str) -> Option<i64> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut i = 0usize;
    let mut sign: i64 = 1;
    if bytes[0] == b'-' {
        sign = -1;
        i = 1;
    } else if bytes[0] == b'+' {
        i = 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let mut n: i64 = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < b'0' || b > b'9' {
            return None;
        }
        n = n * 10 + (b - b'0') as i64;
        i += 1;
    }
    Some(sign * n)
}

fn split_first(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] != b' ' {
        i += 1;
    }
    let cmd = &s[..i];
    let mut j = i;
    while j < bytes.len() && bytes[j] == b' ' {
        j += 1;
    }
    let args = if j < bytes.len() { &s[j..] } else { "" };
    (cmd, args)
}

fn trim(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut start = 0usize;
    let mut end = bytes.len();
    while start < end && (bytes[start] == b' ' || bytes[start] == b'\t') {
        start += 1;
    }
    while end > start && (bytes[end - 1] == b' ' || bytes[end - 1] == b'\t') {
        end -= 1;
    }
    &s[start..end]
}
