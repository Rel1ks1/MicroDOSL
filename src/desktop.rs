use crate::fs;
use crate::hw;
use crate::archive;
use crate::icons;
use crate::graphics::{self, *};
use crate::keyboard;
use crate::mouse;
use crate::ports::{inb, outb, outw};

#[derive(Clone, Copy, PartialEq, Eq)]
enum App {
    None,
    About,
    Terminal,
    Files,
    Hardware,
    ClockApp,
}

static mut DIRTY: bool = true;
static mut PREV_LEFT: bool = false;
static mut OPEN_APP: App = App::None;
static mut LOGGED_IN: bool = false;
static mut LOGIN_USER: [u8; 16] = [0; 16];
static mut LOGIN_USER_LEN: usize = 0;
static mut LOGIN_PASS: [u8; 16] = [0; 16];
static mut LOGIN_PASS_LEN: usize = 0;
static mut LOGIN_FOCUS_PASS: bool = false;
static mut LOGIN_ERROR: bool = false;

// Terminal
const TERM_LINES: usize = 17;
const TERM_COLS: usize = 60;
static mut TERM_BUF: [[u8; TERM_COLS]; TERM_LINES] = [[0; TERM_COLS]; TERM_LINES];
static mut TERM_LEN: [usize; TERM_LINES] = [0; TERM_LINES];
static mut TERM_LINE_COUNT: usize = 0;
static mut TERM_INPUT: [u8; TERM_COLS] = [0; TERM_COLS];
static mut TERM_INPUT_LEN: usize = 0;

// Files app state
static mut FILES_INPUT: [u8; 16] = [0; 16];
static mut FILES_INPUT_LEN: usize = 0;
static mut FILES_STATUS: [u8; 32] = [0; 32];
static mut FILES_STATUS_LEN: usize = 0;

pub fn run() -> ! {
    unsafe {
        DIRTY = true;
        PREV_LEFT = false;
        OPEN_APP = App::None;
        LOGGED_IN = false;
        LOGIN_USER_LEN = 0;
        LOGIN_PASS_LEN = 0;
        LOGIN_FOCUS_PASS = false;
        LOGIN_ERROR = false;
    }
    term_reset();
    term_print_line("MicroDOSL Terminal");
    term_print_line("Type 'help' for commands.");
    term_print_line("");

    let mut last_mx = -1i32;
    let mut last_my = -1i32;
    let mut last_sec: u8 = 255;

    loop {
        mouse::poll();
        let (mx, my, buttons) = mouse::state();
        let left = buttons & 0x01 != 0;
        let clicked = left && !unsafe { PREV_LEFT };
        unsafe { PREV_LEFT = left; }

        let mut changed = false;
        let sec_now = bcd_to_bin(read_rtc(0x00));
        if sec_now != last_sec { last_sec = sec_now; changed = true; }
        while let Some(ch) = keyboard::read_char() {
            handle_key(ch);
            changed = true;
        }
        if clicked {
            handle_click(mx, my);
            changed = true;
        }
        if mx != last_mx || my != last_my {
            last_mx = mx;
            last_my = my;
            // mouse move: only redraw cursor if scene not dirty
            if !changed && !unsafe { DIRTY } {
                graphics::draw_cursor(mx, my);
                continue;
            }
        }

        if changed || unsafe { DIRTY } {
            draw_scene();
            graphics::present();
            graphics::draw_cursor(mx, my);
            unsafe { DIRTY = false; }
        }

        // small pause (keep mouse responsive)
        for _ in 0..500 {
            core::hint::spin_loop();
        }
    }
}

fn mark_dirty() { unsafe { DIRTY = true; } }

fn handle_key(ch: char) {
    unsafe {
        if !LOGGED_IN {
            handle_login_key(ch);
            return;
        }
        if OPEN_APP == App::Terminal {
            handle_terminal_key(ch);
        } else if OPEN_APP == App::Files {
            handle_files_key(ch);
        } else {
            if ch == '\n' { OPEN_APP = App::Terminal; }
        }
    }
}

fn handle_files_key(ch: char) {
    unsafe {
        match ch {
            '\n' => {
                if FILES_INPUT_LEN == 0 { return; }
                let mut name = [0u8; 16];
                let mut i=0usize; while i<FILES_INPUT_LEN { name[i]=FILES_INPUT[i]; i+=1; }
                let name_str = core::str::from_utf8(&name[..FILES_INPUT_LEN]).unwrap_or("");
                let ok = crate::api::fs_create_file(name_str, b"New file created in MicroDOSL Files app.\n");
                FILES_STATUS_LEN = 0;
                let msg: &[u8] = if ok { b"Created" } else { b"Error" };
                let mut j=0usize; while j<msg.len() && j<FILES_STATUS.len(){ FILES_STATUS[j]=msg[j]; j+=1; }
                FILES_STATUS_LEN = j;
                FILES_INPUT_LEN = 0;
                for k in 0..FILES_INPUT.len(){ FILES_INPUT[k]=0; }
            }
            '\x08' => {
                if FILES_INPUT_LEN > 0 { FILES_INPUT_LEN -= 1; FILES_INPUT[FILES_INPUT_LEN]=0; }
            }
            _ => {
                let b = ch as u8;
                if b >= 0x20 && b <= 0x7E && FILES_INPUT_LEN + 1 < FILES_INPUT.len() {
                    FILES_INPUT[FILES_INPUT_LEN]=b;
                    FILES_INPUT_LEN += 1;
                }
            }
        }
    }
}

fn handle_login_key(ch: char) {
    unsafe {
        match ch {
            '\t' => { LOGIN_FOCUS_PASS = !LOGIN_FOCUS_PASS; }
            '\x08' => {
                if LOGIN_FOCUS_PASS {
                    if LOGIN_PASS_LEN > 0 { LOGIN_PASS_LEN -= 1; LOGIN_PASS[LOGIN_PASS_LEN]=0; }
                } else {
                    if LOGIN_USER_LEN > 0 { LOGIN_USER_LEN -= 1; LOGIN_USER[LOGIN_USER_LEN]=0; }
                }
            }
            '\n' => {
                let user = core::str::from_utf8(&LOGIN_USER[..LOGIN_USER_LEN]).unwrap_or("");
                let pass = core::str::from_utf8(&LOGIN_PASS[..LOGIN_PASS_LEN]).unwrap_or("");
                if user == "root" && pass == "root" {
                    LOGGED_IN = true;
                    LOGIN_ERROR = false;
                    OPEN_APP = App::None;
                } else {
                    LOGIN_ERROR = true;
                    LOGIN_PASS_LEN = 0;
                    for i in 0..LOGIN_PASS.len() { LOGIN_PASS[i]=0; }
                }
            }
            _ => {
                let b = ch as u8;
                if b >= 0x20 && b <= 0x7E {
                    if LOGIN_FOCUS_PASS {
                        if LOGIN_PASS_LEN < LOGIN_PASS.len() { LOGIN_PASS[LOGIN_PASS_LEN]=b; LOGIN_PASS_LEN+=1; }
                    } else {
                        if LOGIN_USER_LEN < LOGIN_USER.len() { LOGIN_USER[LOGIN_USER_LEN]=b; LOGIN_USER_LEN+=1; }
                    }
                }
            }
        }
    }
}

fn handle_click(mx: i32, my: i32) {
    unsafe {
        if !LOGGED_IN {
            // focus fields
            if mx >= 300 && mx < 560 && my >= 300 && my < 330 { LOGIN_FOCUS_PASS = false; }
            if mx >= 300 && mx < 560 && my >= 350 && my < 380 { LOGIN_FOCUS_PASS = true; }
            // login button
            if mx >= 360 && mx < 500 && my >= 400 && my < 435 {
                let user = core::str::from_utf8(&LOGIN_USER[..LOGIN_USER_LEN]).unwrap_or("");
                let pass = core::str::from_utf8(&LOGIN_PASS[..LOGIN_PASS_LEN]).unwrap_or("");
                if user == "root" && pass == "root" {
                    LOGGED_IN = true;
                    LOGIN_ERROR = false;
                } else {
                    LOGIN_ERROR = true;
                    LOGIN_PASS_LEN = 0;
                    for i in 0..LOGIN_PASS.len() { LOGIN_PASS[i]=0; }
                }
            }
            return;
        }
    }

    // Taskbar start button
    if my >= 560 && my < 600 && mx >= 8 && mx < 120 {
        unsafe { OPEN_APP = App::Terminal; }
        return;
    }

    // window close
    unsafe {
        if OPEN_APP != App::None {
            let (wx, wy, ww, _wh) = window_rect(OPEN_APP);
            let close_x = wx + ww - 36;
            let close_y = wy + 6;
            if mx >= close_x && mx < close_x + 28 && my >= close_y && my < close_y + 22 {
                OPEN_APP = App::None;
                return;
            }
            let (_, _, ww2, wh2) = window_rect(OPEN_APP);
            if mx >= wx && mx < wx + ww2 && my >= wy && my < wy + wh2 {
                return;
            }
        }
    }

    // icons
    let icons = icons();
    for icon in icons.iter() {
        if mx >= icon.x && mx < icon.x + 56 && my >= icon.y && my < icon.y + 76 {
            if icon.label == "Shutdown" {
                shutdown();
            } else {
                unsafe { OPEN_APP = icon.app; }
            }
            return;
        }
    }
}

struct Icon {
    x: i32,
    y: i32,
    label: &'static str,
    app: App,
    color: u32,
}

fn icons() -> [Icon; 6] {
    [
        Icon { x: 24, y: 24,  label: "Terminal", app: App::Terminal, color: 0x222831 },
        Icon { x: 24, y: 112, label: "Files",    app: App::Files,    color: 0xE6B34A },
        Icon { x: 24, y: 200, label: "About",    app: App::About,    color: 0x3B82F6 },
        Icon { x: 24, y: 288, label: "Hardware", app: App::Hardware, color: 0x0F766E },
        Icon { x: 24, y: 376, label: "Clock",    app: App::ClockApp, color: 0x7C3AED },
        Icon { x: 24, y: 464, label: "Shutdown", app: App::None,     color: 0xD9534F },
    ]
}

fn draw_scene() {
    unsafe {
        if !LOGGED_IN {
            draw_login();
            return;
        }
    }
    draw_desktop();
    draw_icons();
    unsafe {
        match OPEN_APP {
            App::About => draw_about_window(),
            App::Terminal => draw_terminal_window(),
            App::Files => draw_files_window(),
            App::Hardware => draw_hardware_window(),
            App::ClockApp => draw_clock_window(),
            App::None => {}
        }
    }
    draw_taskbar();
}

fn draw_login() {
    graphics::clear(0x111827);
    graphics::draw_text_scaled(210, 90, "MicroDOSL", 0xF3F4F6, 4);
    graphics::draw_text(250, 160, "Sign in to continue", 0x9CA3AF, None);

    // login box
    graphics::fill_rect(260, 220, 340, 250, 0x1F2937);
    graphics::draw_rect(260, 220, 340, 250, 0x4B5563);
    graphics::draw_text(290, 245, "MicroDOSL Login", 0xE5E7EB, None);

    graphics::draw_text(290, 285, "Username:", 0xD1D5DB, None);
    let user_active = unsafe { !LOGIN_FOCUS_PASS };
    graphics::fill_rect(300, 300, 260, 28, if user_active { 0x111827 } else { 0x0B1220 });
    graphics::draw_rect(300, 300, 260, 28, if user_active { 0x60A5FA } else { 0x6B7280 });
    unsafe {
        let mut buf = [0u8; 16];
        let mut i=0; while i<LOGIN_USER_LEN { buf[i]=LOGIN_USER[i]; i+=1; }
        if let Ok(s)=core::str::from_utf8(&buf[..i]) { graphics::draw_text(308, 306, s, 0xF9FAFB, None); }
    }

    graphics::draw_text(290, 335, "Password:", 0xD1D5DB, None);
    let pass_active = unsafe { LOGIN_FOCUS_PASS };
    graphics::fill_rect(300, 350, 260, 28, if pass_active { 0x111827 } else { 0x0B1220 });
    graphics::draw_rect(300, 350, 260, 28, if pass_active { 0x60A5FA } else { 0x6B7280 });
    unsafe {
        let mut stars = [b'*'; 16];
        let n = LOGIN_PASS_LEN;
        if let Ok(s)=core::str::from_utf8(&stars[..n]) { graphics::draw_text(308, 356, s, 0xF9FAFB, None); }
    }

    // button
    graphics::fill_rect(360, 400, 140, 34, 0x2563EB);
    graphics::draw_rect(360, 400, 140, 34, 0x93C5FD);
    graphics::draw_text(405, 409, "Login", 0xFFFFFF, None);

    unsafe {
        if LOGIN_ERROR {
            graphics::draw_text(300, 445, "Wrong username or password.", 0xF87171, None);
        } else {
            graphics::draw_text(300, 445, "Default: root / root", 0x9CA3AF, None);
        }
    }

    graphics::draw_text(220, 520, "Tip: press Tab to switch field, Enter to login", 0x6B7280, None);
}

fn draw_desktop() {
    let mut y = 0i32;
    while y < HEIGHT as i32 {
        let t = y as u32;
        let r = 28 + (t * 10 / 600);
        let g = 78 + (t * 30 / 600);
        let b = 130 + (t * 40 / 600);
        let color = (r << 16) | (g << 8) | b;
        graphics::fill_rect(0, y, WIDTH as i32, 1, color);
        y += 1;
    }
    graphics::draw_text_scaled(260, 90, "MicroDOSL", 0xFFFFFF, 4);
    graphics::draw_text(290, 160, "Graphical desktop environment", 0xD7E8FF, None);
    graphics::draw_text(290, 180, "FAT12 filesystem mounted | Mouse ready", 0xD7E8FF, None);
}

fn draw_icons() {
    for icon in icons().iter() {
        graphics::fill_rect(icon.x, icon.y, 56, 56, icon.color);
        graphics::draw_rect(icon.x, icon.y, 56, 56, 0xFFFFFF);
        let bmp = match icon.label {
            "Terminal" => &icons::ICON_TERMINAL,
            "Files" => &icons::ICON_FOLDER,
            "About" => &icons::ICON_ABOUT,
            "Hardware" => &icons::ICON_TERMINAL,
            "Clock" => &icons::ICON_ABOUT,
            "Shutdown" => &icons::ICON_POWER,
            _ => &icons::ICON_ABOUT,
        };
        graphics::draw_bitmap_32(icon.x + 12, icon.y + 12, bmp, WHITE);
        graphics::draw_text(icon.x - 2, icon.y + 62, icon.label, WHITE, None);
    }
}

fn window_rect(kind: App) -> (i32, i32, i32, i32) {
    match kind {
        App::Terminal => (140, 80, 560, 360),
        App::About => (200, 120, 430, 250),
        App::Files => (160, 90, 520, 360),
        App::Hardware => (170, 90, 520, 340),
        App::ClockApp => (260, 140, 320, 180),
        App::None => (0, 0, 0, 0),
    }
}

fn draw_window_frame(title: &str, x: i32, y: i32, w: i32, h: i32) {
    graphics::fill_rect(x, y, w, h, WINDOW_BG);
    graphics::draw_rect(x, y, w, h, DARK_GRAY);
    graphics::fill_rect(x, y, w, 34, TITLE_BLUE);
    graphics::draw_text(x + 10, y + 9, title, WHITE, None);
    let bx = x + w - 36;
    let by = y + 6;
    graphics::fill_rect(bx, by, 28, 22, RED);
    graphics::draw_rect(bx, by, 28, 22, WHITE);
    graphics::draw_text(bx + 10, by + 3, "X", WHITE, None);
}

fn draw_about_window() {
    let (x, y, w, h) = window_rect(App::About);
    draw_window_frame("About MicroDOSL", x, y, w, h);
    graphics::draw_text(x + 20, y + 60, "MicroDOSL v0.4.0", 0x111827, None);
    graphics::draw_text(x + 20, y + 90, "A minimal graphical OS written in Rust.", 0x111827, None);
    graphics::draw_text(x + 20, y + 115, "Architecture: i686 (protected mode)", 0x111827, None);
    graphics::draw_text(x + 20, y + 140, "Boot: Multiboot1 + QEMU -kernel", 0x111827, None);
    graphics::draw_text(x + 20, y + 165, "Features: VBE graphics, mouse, keyboard", 0x111827, None);
    graphics::draw_text(x + 20, y + 190, "Filesystem: FAT12 (in-memory RAM disk)", 0x111827, None);
    graphics::draw_text(x + 20, y + 215, "Init system + login screen", 0x111827, None);
}

fn draw_files_window() {
    let (x, y, w, h) = window_rect(App::Files);
    draw_window_frame("Files (FAT12)", x, y, w, h);
    graphics::draw_text(x + 20, y + 55, "Root directory (A:/)", 0x111827, None);
    graphics::fill_rect(x + 20, y + 80, w - 40, h - 150, 0xFFFFFF);
    graphics::draw_rect(x + 20, y + 80, w - 40, h - 150, 0xB0B0B0);

    let mut entries: [fs::DirEntry; 32] = [fs::DirEntry { name: [b' ';11], size: 0, attr: 0, first_cluster: 0 }; 32];
    let count = fs::list_root(&mut entries);
    let mut row = 0usize;
    let mut yy = y + 95;
    while row < count && yy < y + h - 90 {
        let mut name_buf = [0u8; 12];
        let n = fs::name_to_string(&entries[row].name, &mut name_buf);
        if let Ok(name) = core::str::from_utf8(&name_buf[..n]) {
            graphics::draw_text(x + 30, yy, "[FILE]", 0x2563EB, None);
            graphics::draw_text(x + 90, yy, name, 0x111827, None);
            let mut sbuf = [0u8; 16];
            let sn = fmt_u32(entries[row].size, &mut sbuf);
            if let Ok(s) = core::str::from_utf8(&sbuf[..sn]) {
                graphics::draw_text(x + 280, yy, s, 0x555555, None);
                graphics::draw_text(x + 280 + (sn as i32)*8 + 4, yy, "bytes", 0x555555, None);
            }
        }
        yy += 22;
        row += 1;
    }
    if count == 0 {
        graphics::draw_text(x + 30, y + 95, "(empty)", 0x555555, None);
    }

    // New file input
    graphics::draw_text(x + 20, y + h - 58, "New file name:", 0x111827, None);
    graphics::fill_rect(x + 140, y + h - 62, 180, 24, 0xF3F4F6);
    graphics::draw_rect(x + 140, y + h - 62, 180, 24, 0x6B7280);
    unsafe {
        let mut buf = [0u8; 16];
        let mut i=0usize; while i<FILES_INPUT_LEN { buf[i]=FILES_INPUT[i]; i+=1; }
        if let Ok(s)=core::str::from_utf8(&buf[..i]) { graphics::draw_text(x+146, y+h-58, s, 0x111827, None); }
        if FILES_STATUS_LEN > 0 {
            let mut sb=[0u8;32]; let mut j=0usize; while j<FILES_STATUS_LEN { sb[j]=FILES_STATUS[j]; j+=1; }
            if let Ok(s)=core::str::from_utf8(&sb[..j]) { graphics::draw_text(x+340, y+h-58, s, 0x065F46, None); }
        } else {
            graphics::draw_text(x+340, y+h-58, "Enter=create", 0x6B7280, None);
        }
    }
}

fn draw_hardware_window() {
    let (x, y, w, h) = window_rect(App::Hardware);
    draw_window_frame("Hardware Info", x, y, w, h);
    let info = crate::hw::cpu_info();
    let mut line = [0u8; 64];
    let p = b"CPU vendor: "; let mut n=0; while n<p.len(){line[n]=p[n]; n+=1;}
    let mut i=0; while i<info.vendor.len() && n<line.len(){ let c=info.vendor[i]; line[n]= if c>=0x20 && c<=0x7e {c} else {b' '}; n+=1; i+=1; }
    if let Ok(s)=core::str::from_utf8(&line[..n]){ graphics::draw_text(x+20,y+55,s,0x111827,None); }

    let mut line2 = [0u8; 64];
    let p = b"CPU brand:  "; let mut n=0; while n<p.len(){line2[n]=p[n]; n+=1;}
    let mut i=0; while i<info.brand.len() && n<line2.len(){ let c=info.brand[i]; if c==0 { break; } line2[n]= if c>=0x20 && c<=0x7e {c} else {b' '}; n+=1; i+=1; }
    if let Ok(s)=core::str::from_utf8(&line2[..n]){ graphics::draw_text(x+20,y+75,s,0x111827,None); }

    graphics::draw_text(x+20,y+100, if info.has_sse {"SSE:  yes"} else {"SSE:  no"}, 0x111827,None);
    graphics::draw_text(x+20,y+120, if info.has_sse2 {"SSE2: yes"} else {"SSE2: no"}, 0x111827,None);
    graphics::draw_text(x+20,y+140, if info.has_apic {"APIC: yes"} else {"APIC: no"}, 0x111827,None);
    graphics::draw_text(x+20,y+165,"GPU: Bochs/QEMU VGA (PCI scan)  |  VBE 800x600x32 LFB",0x111827,None);
    graphics::draw_text(x+20,y+190,"Mode: protected, ring 0 kernel (ring 3 segments ready)",0x111827,None);
    graphics::draw_text(x+20,y+215,"Storage: in-memory FAT12 ramdisk",0x111827,None);
    graphics::draw_text(x+20,y+240,"Boot: Multiboot1 / GRUB disk image",0x111827,None);
}

fn draw_clock_window() {
    let (x, y, w, h) = window_rect(App::ClockApp);
    draw_window_frame("Clock", x, y, w, h);
    let sec = bcd_to_bin(read_rtc(0x00));
    let min = bcd_to_bin(read_rtc(0x02));
    let hour = bcd_to_bin(read_rtc(0x04));
    let day = bcd_to_bin(read_rtc(0x07));
    let month = bcd_to_bin(read_rtc(0x08));
    let year = bcd_to_bin(read_rtc(0x09)) as u16 + 2000;
    let mut t = [0u8; 8];
    t[0]=(hour/10)+b'0'; t[1]=(hour%10)+b'0'; t[2]=b':';
    t[3]=(min/10)+b'0'; t[4]=(min%10)+b'0'; t[5]=b':';
    t[6]=(sec/10)+b'0'; t[7]=(sec%10)+b'0';
    if let Ok(s)=core::str::from_utf8(&t) { graphics::draw_text_scaled(x+70,y+60,s,0x111827,3); }
    let mut d = [0u8; 10];
    d[0]=((year/1000)%10) as u8 + b'0'; d[1]=((year/100)%10) as u8 + b'0'; d[2]=((year/10)%10) as u8 + b'0'; d[3]=(year%10) as u8 + b'0';
    d[4]=b'-'; d[5]=(month/10)+b'0'; d[6]=(month%10)+b'0'; d[7]=b'-'; d[8]=(day/10)+b'0'; d[9]=(day%10)+b'0';
    if let Ok(s)=core::str::from_utf8(&d) { graphics::draw_text(x+110,y+120,s,0x374151,None); }
}

fn draw_terminal_window() {
    let (x, y, w, h) = window_rect(App::Terminal);
    draw_window_frame("Terminal", x, y, w, h);
    graphics::fill_rect(x + 10, y + 44, w - 20, h - 54, 0x111111);
    graphics::draw_rect(x + 10, y + 44, w - 20, h - 54, 0x555555);

    let mut line_y = y + 54;
    unsafe {
        let mut i = 0usize;
        while i < TERM_LINE_COUNT && i < TERM_LINES {
            let len = TERM_LEN[i];
            if len > 0 {
                if let Ok(s) = core::str::from_utf8(&TERM_BUF[i][..len]) {
                    graphics::draw_text(x + 18, line_y, s, 0xD1FAE5, None);
                }
            }
            line_y += 18;
            i += 1;
        }
        let mut prompt = [0u8; 80];
        let prefix = b"microdosl> ";
        let mut n = 0usize;
        for &b in prefix.iter() { prompt[n] = b; n += 1; }
        let mut j = 0usize;
        while j < TERM_INPUT_LEN && n < prompt.len() { prompt[n] = TERM_INPUT[j]; n += 1; j += 1; }
        if n < prompt.len() { prompt[n] = b'_'; n += 1; }
        if let Ok(s) = core::str::from_utf8(&prompt[..n]) {
            graphics::draw_text(x + 18, line_y, s, 0xA7F3D0, None);
        }
    }
}

fn draw_taskbar() {
    graphics::fill_rect(0, 560, WIDTH as i32, 40, TASKBAR);
    graphics::fill_rect(0, 560, WIDTH as i32, 1, 0x4B5563);
    graphics::fill_rect(8, 566, 112, 28, 0x2563EB);
    graphics::draw_rect(8, 566, 112, 28, 0x93C5FD);
    graphics::draw_text(18, 572, "MicroDOSL", WHITE, None);
    graphics::draw_text(150, 572, "Desktop ready | FAT12 | Mouse | Keyboard", 0xD1D5DB, None);

    let sec = bcd_to_bin(read_rtc(0x00));
    let min = bcd_to_bin(read_rtc(0x02));
    let hour = bcd_to_bin(read_rtc(0x04));
    let mut buf = [0u8; 8];
    buf[0] = (hour/10)+b'0'; buf[1]=(hour%10)+b'0'; buf[2]=b':';
    buf[3] = (min/10)+b'0'; buf[4]=(min%10)+b'0'; buf[5]=b':';
    buf[6] = (sec/10)+b'0'; buf[7]=(sec%10)+b'0';
    if let Ok(s)=core::str::from_utf8(&buf[..8]) {
        graphics::fill_rect(700, 566, 90, 28, 0x111827);
        graphics::draw_rect(700, 566, 90, 28, 0x4B5563);
        graphics::draw_text(712, 572, s, 0xF9FAFB, None);
    }
}

// Terminal logic
fn term_reset() {
    unsafe {
        TERM_LINE_COUNT = 0;
        TERM_INPUT_LEN = 0;
        for i in 0..TERM_LINES { TERM_LEN[i]=0; let mut j=0; while j<TERM_COLS { TERM_BUF[i][j]=0; j+=1; } }
        for j in 0..TERM_COLS { TERM_INPUT[j]=0; }
    }
}
fn term_push_line(bytes: &[u8]) {
    unsafe {
        if TERM_LINE_COUNT >= TERM_LINES {
            let mut i = 1usize;
            while i < TERM_LINES { TERM_BUF[i-1]=TERM_BUF[i]; TERM_LEN[i-1]=TERM_LEN[i]; i+=1; }
            TERM_LINE_COUNT = TERM_LINES - 1;
        }
        let idx = TERM_LINE_COUNT;
        let mut n = 0usize;
        while n < bytes.len() && n < TERM_COLS { TERM_BUF[idx][n]=bytes[n]; n+=1; }
        TERM_LEN[idx]=n;
        TERM_LINE_COUNT += 1;
    }
}
fn term_print_line(s: &str) { term_push_line(s.as_bytes()); }

fn handle_terminal_key(ch: char) {
    unsafe {
        match ch {
            '\n' => {
                let mut line = [0u8; 80];
                let prefix = b"microdosl> ";
                let mut n = 0usize;
                for &b in prefix.iter() { line[n]=b; n+=1; }
                let mut i=0usize;
                while i < TERM_INPUT_LEN && n < line.len() { line[n]=TERM_INPUT[i]; n+=1; i+=1; }
                term_push_line(&line[..n]);

                let mut cmd_buf = [0u8; TERM_COLS];
                let mut k = 0usize;
                while k < TERM_INPUT_LEN && k < TERM_COLS { cmd_buf[k]=TERM_INPUT[k]; k+=1; }
                let cmd = core::str::from_utf8(&cmd_buf[..k]).unwrap_or("");
                execute_command(cmd);

                TERM_INPUT_LEN = 0;
                for j in 0..TERM_COLS { TERM_INPUT[j]=0; }
            }
            '\x08' => {
                if TERM_INPUT_LEN > 0 { TERM_INPUT_LEN -= 1; TERM_INPUT[TERM_INPUT_LEN] = 0; }
            }
            _ => {
                let b = ch as u8;
                if b >= 0x20 && b <= 0x7E && TERM_INPUT_LEN + 1 < TERM_COLS {
                    TERM_INPUT[TERM_INPUT_LEN] = b;
                    TERM_INPUT_LEN += 1;
                }
            }
        }
    }
}

fn execute_command(line: &str) {
    let line = trim(line);
    if line.is_empty() { return; }
    let (cmd, args) = split_first(line);
    match cmd {
        "help" => {
            term_print_line("Commands: help, clear, about, uname, ls, dir,");
            term_print_line("  cat <file>, echo <text>, calc <a op b>,");
            term_print_line("  time, whoami, pwd, api, cpuinfo, lspci,");
            term_print_line("  hwinfo, gpuinfo, rings, initctl, tar,");
            term_print_line("  uname, reboot, shutdown");
        }
        "clear" => term_reset(),
        "about" => {
            term_print_line("MicroDOSL v0.4.0");
            term_print_line("Graphical Rust OS with FAT12 and init system.");
        }
        "uname" => term_print_line("MicroDOSL 0.4.0 i686 bare-metal"),
        "whoami" => term_print_line("root"),
        "pwd" => term_print_line("A:/"),
        "ls" | "dir" => cmd_ls(),
        "cat" | "type" => cmd_cat(trim(args)),
        "echo" => term_print_line(args),
        "calc" => cmd_calc(args),
        "time" => cmd_time(),
        "api" => {
            term_print_line("MicroDOSL Kernel API v1");
            term_print_line("  SYS_GET_TIME  (1)");
            term_print_line("  SYS_LIST_FILES(2)");
            term_print_line("  SYS_READ_FILE (3)");
            term_print_line("  SYS_SYSINFO   (4)");
            term_print_line("Call via kernel API module (int 0x80 planned).");
        }
        "cpuinfo" => cmd_cpuinfo(),
        "lspci" => cmd_lspci(),
        "hwinfo" => { cmd_cpuinfo(); cmd_lspci(); cmd_gpuinfo(); }
        "gpuinfo" => cmd_gpuinfo(),
        "rings" => {
            let r = crate::gdt::current_ring();
            if r == 0 { term_print_line("Current privilege: ring 0 (kernel mode)"); }
            else { term_print_line("Current privilege: ring 3 (user mode)"); }
            term_print_line("GDT: kernel/user code+data segments loaded.");
        }
        "initctl" => {
            term_print_line("microdosl-init.target (systemd-like)");
            term_print_line("  [OK] serial.service");
            term_print_line("  [OK] graphics.service");
            term_print_line("  [OK] gdt.service");
            term_print_line("  [OK] input.service");
            term_print_line("  [OK] fat12.service");
            term_print_line("  [OK] login.service");
        }
        "tar" => cmd_tar(trim(args)),
        "reboot" => reboot(),
        "shutdown" | "poweroff" => shutdown(),
        _ => term_print_line("Unknown command. Type 'help'."),
    }
}

fn cmd_ls() {
    let mut entries: [fs::DirEntry; 32] = [fs::DirEntry { name: [b' ';11], size: 0, attr: 0, first_cluster: 0 }; 32];
    let count = fs::list_root(&mut entries);
    if count == 0 { term_print_line("(empty)"); return; }
    let mut i=0usize;
    while i < count {
        let mut name_buf=[0u8;12];
        let n = fs::name_to_string(&entries[i].name, &mut name_buf);
        let mut line=[0u8;48];
        let mut p=0usize;
        let prefix=b"  ";
        line[p]=prefix[0]; line[p+1]=prefix[1]; p+=2;
        let mut j=0usize; while j<n && p<line.len() { line[p]=name_buf[j]; p+=1; j+=1; }
        // pad
        while p < 20 { line[p]=b' '; p+=1; }
        let mut sb=[0u8;16];
        let sn=fmt_u32(entries[i].size, &mut sb);
        j=0; while j<sn && p<line.len() { line[p]=sb[j]; p+=1; j+=1; }
        let suf=b" bytes";
        j=0; while j<suf.len() && p<line.len() { line[p]=suf[j]; p+=1; j+=1; }
        if let Ok(s)=core::str::from_utf8(&line[..p]) { term_print_line(s); }
        i+=1;
    }
}

fn cmd_cat(name: &str) {
    if name.is_empty() { term_print_line("Usage: cat <file>"); return; }
    let mut buf=[0u8;512];
    match fs::read_file(name, &mut buf) {
        Some(size) => {
            // print line by line
            let mut start=0usize;
            let mut i=0usize;
            while i <= size {
                if i==size || buf[i]==b'\n' || buf[i]==b'\r' {
                    if i>start {
                        if let Ok(s)=core::str::from_utf8(&buf[start..i]) { term_print_line(s); }
                    } else if i==start && (i==size || buf[i]==b'\n') && start < size {
                        // empty line
                        if buf[i]==b'\n' { term_print_line(""); }
                    }
                    if i<size && buf[i]==b'\r' { i+=1; if i<size && buf[i]==b'\n' { /* handled next */ } }
                    start = i+1;
                }
                i+=1;
            }
        }
        None => term_print_line("File not found."),
    }
}

fn hex_u16(v: u16, out: &mut [u8; 4]) {
    let nibbles = [((v>>12)&0xF) as u8, ((v>>8)&0xF) as u8, ((v>>4)&0xF) as u8, (v&0xF) as u8];
    let mut i=0; while i<4 { let x=nibbles[i]; out[i]= if x<10 { b'0'+x } else { b'a'+(x-10) }; i+=1; }
}

fn cmd_cpuinfo() {
    let info = hw::cpu_info();
    let mut line = [0u8; 64];
    let p = b"CPU vendor: "; let mut n=0; while n<p.len(){line[n]=p[n]; n+=1;}
    let mut i=0; while i<info.vendor.len() && n<line.len(){ let c=info.vendor[i]; line[n]= if c>=0x20 && c<=0x7e {c} else {b' '}; n+=1; i+=1; }
    if let Ok(s)=core::str::from_utf8(&line[..n]){ term_print_line(s); }

    let mut line2 = [0u8; 64];
    let p = b"CPU brand:  "; let mut n=0; while n<p.len(){line2[n]=p[n]; n+=1;}
    let mut i=0; while i<info.brand.len() && n<line2.len(){ let c=info.brand[i]; if c==0 { break; } line2[n]= if c>=0x20 && c<=0x7e {c} else {b' '}; n+=1; i+=1; }
    if let Ok(s)=core::str::from_utf8(&line2[..n]){ term_print_line(s); }

    term_print_line(if info.has_sse { "SSE:  yes" } else { "SSE:  no" });
    term_print_line(if info.has_sse2 { "SSE2: yes" } else { "SSE2: no" });
    term_print_line(if info.has_apic { "APIC: yes" } else { "APIC: no" });
    term_print_line("Mode: protected mode, ring 0 (kernel)");
}

fn cmd_lspci() {
    let mut devs: [hw::PciDevice; 32] = [hw::PciDevice{bus:0,device:0,function:0,vendor:0,device_id:0,class:0,subclass:0};32];
    let count = hw::pci_scan(&mut devs);
    term_print_line("PCI devices:");
    let mut i=0usize;
    while i<count {
        let d = &devs[i];
        let mut line=[0u8;64];
        let mut n=0usize;
        let prefix=b"  "; line[n]=prefix[0]; line[n+1]=prefix[1]; n+=2;
        // bus:dev
        line[n]=b'0'+(d.bus%10); n+=1;
        line[n]=b':'; n+=1;
        let devn = d.device; if devn>=10 { line[n]=b'1'; n+=1; line[n]=b'0'+(devn-10); n+=1; } else { line[n]=b'0'+devn; n+=1; }
        let mid=b" vendor="; let mut j=0; while j<mid.len(){ line[n]=mid[j]; n+=1; j+=1; }
        let mut v=[0u8;4]; hex_u16(d.vendor,&mut v); j=0; while j<4{line[n]=v[j]; n+=1; j+=1;}
        let mid2=b" device="; j=0; while j<mid2.len(){ line[n]=mid2[j]; n+=1; j+=1; }
        let mut dv=[0u8;4]; hex_u16(d.device_id,&mut dv); j=0; while j<4{line[n]=dv[j]; n+=1; j+=1;}
        let mid3=b" class="; j=0; while j<mid3.len(){ line[n]=mid3[j]; n+=1; j+=1; }
        let mut c=[0u8;4]; hex_u16(((d.class as u16)<<8) | d.subclass as u16, &mut c); j=0; while j<4{line[n]=c[j]; n+=1; j+=1;}
        if let Ok(s)=core::str::from_utf8(&line[..n]) { term_print_line(s); }
        i+=1;
    }
}

fn cmd_gpuinfo() {
    let mut devs: [hw::PciDevice; 32] = [hw::PciDevice{bus:0,device:0,function:0,vendor:0,device_id:0,class:0,subclass:0};32];
    let count = hw::pci_scan(&mut devs);
    let mut found=false;
    let mut i=0usize;
    while i<count {
        let d=&devs[i];
        if d.class == 0x03 { // display controller
            found=true;
            let mut line=[0u8;64]; let mut n=0usize;
            let p=b"GPU: vendor="; let mut j=0; while j<p.len(){line[n]=p[j]; n+=1; j+=1;}
            let mut v=[0u8;4]; hex_u16(d.vendor,&mut v); j=0; while j<4{line[n]=v[j]; n+=1; j+=1;}
            let p2=b" device="; j=0; while j<p2.len(){line[n]=p2[j]; n+=1; j+=1;}
            let mut dv=[0u8;4]; hex_u16(d.device_id,&mut dv); j=0; while j<4{line[n]=dv[j]; n+=1; j+=1;}
            if let Ok(s)=core::str::from_utf8(&line[..n]) { term_print_line(s); }
        }
        i+=1;
    }
    if !found { term_print_line("GPU: not found via PCI scan"); }
    term_print_line("Display: VBE LFB 800x600x32 (Bochs VGA)");
    term_print_line("Rendering: software framebuffer -> video card");
}

fn cmd_tar(args: &str) {
    let (sub, rest) = split_first(args);
    match sub {
        "ls" => {
            archive::list_tar(archive::DEMO_TAR, |name, size| {
                let mut line=[0u8;64];
                let mut n=0usize;
                let mut i=0usize; let nb=name.as_bytes();
                while i<nb.len() && n<line.len(){ line[n]=nb[i]; n+=1; i+=1; }
                while n < 32 { line[n]=b' '; n+=1; }
                let mut sb=[0u8;16]; let sn=fmt_u32(size as u32, &mut sb);
                i=0; while i<sn && n<line.len(){ line[n]=sb[i]; n+=1; i+=1; }
                let suf=b" bytes"; i=0; while i<suf.len() && n<line.len(){ line[n]=suf[i]; n+=1; i+=1; }
                if let Ok(s)=core::str::from_utf8(&line[..n]){ term_print_line(s); }
            });
        }
        "cat" => {
            let name = trim(rest);
            if name.is_empty() { term_print_line("Usage: tar cat <path>"); return; }
            match archive::read_tar_file(archive::DEMO_TAR, name) {
                Some(data) => {
                    // print as lines
                    let mut start=0usize; let mut i=0usize;
                    while i <= data.len() {
                        if i==data.len() || data[i]==b'\n' {
                            if let Ok(s)=core::str::from_utf8(&data[start..i]) { term_print_line(s); }
                            start=i+1;
                        }
                        i+=1;
                    }
                }
                None => term_print_line("File not found in archive."),
            }
        }
        _ => term_print_line("Usage: tar ls | tar cat <path>"),
    }
}

fn cmd_calc(args: &str) {
    let args = trim(args);
    let mut parts: [&str; 3] = [""; 3];
    let mut count = 0usize;
    let mut start = 0usize;
    let bytes = args.as_bytes();
    let mut i = 0usize;
    while i <= bytes.len() {
        let is_sep = i == bytes.len() || bytes[i] == b' ';
        if is_sep {
            if i > start && count < 3 { parts[count] = &args[start..i]; count += 1; }
            start = i + 1;
        }
        i += 1;
    }
    if count != 3 { term_print_line("Usage: calc <a> <+|-|*|/> <b>"); return; }
    let a = match parse_i64(parts[0]) { Some(v)=>v, None=>{ term_print_line("Invalid number"); return; } };
    let b = match parse_i64(parts[2]) { Some(v)=>v, None=>{ term_print_line("Invalid number"); return; } };
    let r = match parts[1] {
        "+" => Some(a+b),
        "-" => Some(a-b),
        "*" => Some(a*b),
        "/" => if b==0 { term_print_line("Error: division by zero"); return; } else { Some(a/b) },
        _ => None,
    };
    if let Some(v) = r {
        let mut buf=[0u8;32];
        let n=fmt_i64(v,&mut buf);
        let mut out=[0u8;40];
        out[0]=b'='; out[1]=b' ';
        let mut i=0usize; while i<n && i+2<out.len() { out[i+2]=buf[i]; i+=1; }
        if let Ok(s)=core::str::from_utf8(&out[..i+2]) { term_print_line(s); }
    } else {
        term_print_line("Unknown operator");
    }
}

fn cmd_time() {
    let sec = bcd_to_bin(read_rtc(0x00));
    let min = bcd_to_bin(read_rtc(0x02));
    let hour = bcd_to_bin(read_rtc(0x04));
    let day = bcd_to_bin(read_rtc(0x07));
    let month = bcd_to_bin(read_rtc(0x08));
    let year = bcd_to_bin(read_rtc(0x09)) as u16 + 2000;
    let mut buf=[0u8;40];
    let mut n=0usize;
    let prefix=b"RTC: ";
    for &c in prefix.iter(){ buf[n]=c; n+=1; }
    n += fmt_u16(year, &mut buf[n..]); buf[n]=b'-'; n+=1;
    n += fmt_u8_2(month, &mut buf[n..]); buf[n]=b'-'; n+=1;
    n += fmt_u8_2(day, &mut buf[n..]); buf[n]=b' '; n+=1;
    n += fmt_u8_2(hour, &mut buf[n..]); buf[n]=b':'; n+=1;
    n += fmt_u8_2(min, &mut buf[n..]); buf[n]=b':'; n+=1;
    n += fmt_u8_2(sec, &mut buf[n..]);
    if let Ok(s)=core::str::from_utf8(&buf[..n]) { term_print_line(s); }
}

fn fmt_u16(v:u16, out:&mut [u8]) -> usize {
    let mut tmp=[0u8;8]; let mut n=0usize; let mut x=v;
    if x==0 { out[0]=b'0'; return 1; }
    while x>0 { tmp[n]=(x%10) as u8 + b'0'; x/=10; n+=1; }
    let mut i=0usize; while n>0 { n-=1; out[i]=tmp[n]; i+=1; } i
}
fn fmt_u32(v:u32, out:&mut [u8]) -> usize {
    let mut tmp=[0u8;16]; let mut n=0usize; let mut x=v;
    if x==0 { out[0]=b'0'; return 1; }
    while x>0 { tmp[n]=(x%10) as u8 + b'0'; x/=10; n+=1; }
    let mut i=0usize; while n>0 { n-=1; out[i]=tmp[n]; i+=1; } i
}
fn fmt_u8_2(v:u8, out:&mut [u8]) -> usize { out[0]=(v/10)+b'0'; out[1]=(v%10)+b'0'; 2 }
fn fmt_i64(mut v:i64, out:&mut [u8]) -> usize {
    if v==0 { out[0]=b'0'; return 1; }
    let mut neg=false; if v<0 { neg=true; v=-v; }
    let mut tmp=[0u8;32]; let mut n=0usize;
    while v>0 && n<tmp.len() { tmp[n]=(v%10) as u8 + b'0'; v/=10; n+=1; }
    let mut i=0usize; if neg && i<out.len(){ out[i]=b'-'; i+=1; }
    while n>0 && i<out.len() { n-=1; out[i]=tmp[n]; i+=1; } i
}
fn parse_i64(s:&str)->Option<i64>{
    let bytes=s.as_bytes(); if bytes.is_empty(){return None;}
    let mut i=0usize; let mut sign:i64=1;
    if bytes[0]==b'-'{sign=-1;i=1;} else if bytes[0]==b'+'{i=1;}
    if i>=bytes.len(){return None;}
    let mut n:i64=0; while i<bytes.len(){ let b=bytes[i]; if b<b'0'||b>b'9'{return None;} n=n*10+(b-b'0') as i64; i+=1; }
    Some(sign*n)
}
fn read_rtc(register: u8) -> u8 { outb(0x70, register); inb(0x71) }
fn bcd_to_bin(value: u8) -> u8 { (value & 0x0F) + ((value / 16) * 10) }

fn shutdown() { outw(0x604, 0x2000); outw(0xB004, 0x2000); outw(0x4004, 0x3400); loop { unsafe { core::arch::asm!("hlt"); } } }
fn reboot() { outb(0x64, 0xFE); loop { core::hint::spin_loop(); } }

fn split_first(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    let mut i = 0usize; while i < bytes.len() && bytes[i] != b' ' { i += 1; }
    let cmd = &s[..i];
    let mut j = i; while j < bytes.len() && bytes[j] == b' ' { j += 1; }
    let args = if j < bytes.len() { &s[j..] } else { "" };
    (cmd, args)
}
fn trim(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut start = 0usize; let mut end = bytes.len();
    while start < end && (bytes[start] == b' ' || bytes[start] == b'\t') { start += 1; }
    while end > start && (bytes[end - 1] == b' ' || bytes[end - 1] == b'\t') { end -= 1; }
    &s[start..end]
}
