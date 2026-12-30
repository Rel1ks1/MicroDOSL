use crate::ports::{inb, outb};
use crate::sched::{self, TrapFrame};
use crate::serial;
use core::arch::global_asm;

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    zero: u8,
    type_attr: u8,
    offset_high: u16,
}

impl IdtEntry {
    const fn missing() -> Self {
        Self { offset_low: 0, selector: 0, zero: 0, type_attr: 0, offset_high: 0 }
    }
    fn set_handler(&mut self, handler: u32, selector: u16, type_attr: u8) {
        self.offset_low = (handler & 0xFFFF) as u16;
        self.selector = selector;
        self.zero = 0;
        self.type_attr = type_attr;
        self.offset_high = ((handler >> 16) & 0xFFFF) as u16;
    }
}

#[repr(C, packed)]
struct IdtPtr {
    limit: u16,
    base: u32,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];
static mut TICKS: u64 = 0;

unsafe extern "C" {
    fn isr_stub_0();
    fn isr_stub_1();
    fn isr_stub_2();
    fn isr_stub_3();
    fn isr_stub_4();
    fn isr_stub_5();
    fn isr_stub_6();
    fn isr_stub_7();
    fn isr_stub_8();
    fn isr_stub_9();
    fn isr_stub_10();
    fn isr_stub_11();
    fn isr_stub_12();
    fn isr_stub_13();
    fn isr_stub_14();
    fn isr_stub_15();
    fn isr_stub_16();
    fn isr_stub_17();
    fn isr_stub_18();
    fn isr_stub_19();
    fn isr_stub_32();
    fn isr_stub_33();
    fn isr_stub_44();
    fn isr_stub_128();
    fn isr_stub_default();
}

global_asm!(r#"
.code32

.macro ISR_NOERR num
.global isr_stub_\num
isr_stub_\num:
    pushl $0
    pushl $\num
    jmp isr_common_stub
.endm

.macro ISR_ERR num
.global isr_stub_\num
isr_stub_\num:
    pushl $\num
    jmp isr_common_stub
.endm

ISR_NOERR 0
ISR_NOERR 1
ISR_NOERR 2
ISR_NOERR 3
ISR_NOERR 4
ISR_NOERR 5
ISR_NOERR 6
ISR_NOERR 7
ISR_ERR   8
ISR_NOERR 9
ISR_ERR   10
ISR_ERR   11
ISR_ERR   12
ISR_ERR   13
ISR_ERR   14
ISR_NOERR 15
ISR_NOERR 16
ISR_ERR   17
ISR_NOERR 18
ISR_NOERR 19
ISR_NOERR 32
ISR_NOERR 33
ISR_NOERR 44
ISR_NOERR 128

.global isr_stub_default
isr_stub_default:
    pushl $0
    pushl $255
    jmp isr_common_stub

.global isr_common_stub
isr_common_stub:
    pusha
    push %ds
    push %es
    push %fs
    push %gs

    mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %fs
    mov %ax, %gs

    push %esp
    call rust_trap_handler
    mov %eax, %esp

    pop %gs
    pop %fs
    pop %es
    pop %ds
    popa
    add $8, %esp
    iret
"#, options(att_syntax));

#[unsafe(no_mangle)]
pub extern "C" fn rust_trap_handler(frame: *mut TrapFrame) -> u32 {
    let f = unsafe { &mut *frame };
    match f.int_no {
        32 => {
            unsafe { TICKS += 1; }
            pic_eoi(0);
            // Preemptive scheduling hook (EOI before schedule)
            return sched::schedule(frame as u32);
        }
        33 | 44 => {
            // PS/2 controller: drain all pending bytes and route by status bit 5.
            let mut woke = false;
            for _ in 0..32 {
                let status = inb(0x64);
                if status & 0x01 == 0 {
                    break;
                }
                let data = inb(0x60);
                if status & 0x20 == 0 {
                    crate::mouse::push_key(data);
                    crate::events::push_event(crate::events::InputEvent::Key(data));
                    woke = true;
                } else {
                    unsafe {
                        crate::mouse::handle_mouse_byte(data);
                    }
                }
            }
            if woke {
                crate::sched::wake_input_task();
            }
            let irq = (f.int_no - 32) as u8;
            pic_eoi(irq);
        }
        0x80 => {
            // Syscall: eax = id, ebx/ecx/edx = args
            if f.eax == crate::api::SYS_EXIT {
                if crate::sched::is_initialized() && crate::sched::current_is_user() {
                    crate::sched::mark_current_dead();
                    return crate::sched::schedule_blocking(frame as u32);
                }
                // legacy synchronous ring3 path
                let resume_esp = crate::usermode::kernel_resume_esp();
                let resume_eip = crate::usermode::kernel_resume_eip();
                unsafe {
                    core::arch::asm!(
                        "mov esp, {esp}",
                        "jmp {eip}",
                        esp = in(reg) resume_esp,
                        eip = in(reg) resume_eip,
                        options(noreturn)
                    );
                }
            }
            if f.eax == crate::api::SYS_YIELD {
                f.eax = 0;
                return crate::sched::schedule(frame as u32);
            }
            if f.eax == crate::api::SYS_WAIT_EVENT {
                // arg1=ptr to 16-byte event (optional), arg2=len
                // Atomic-ish check+block: hold EVENTS lock while deciding to block.
                if f.ebx != 0 && f.ecx > 0 && crate::api::validate_user_buffer_mut(f.ebx, 16).is_err() {
                    f.eax = crate::api::EFAULT;
                } else {
                    let mut q = crate::events::EVENTS.lock();
                    if let Some(ev) = q.pop() {
                        drop(q);
                        if f.ebx != 0 && f.ecx >= 16 {
                            unsafe {
                                let out = core::slice::from_raw_parts_mut(f.ebx as *mut u8, 16);
                                for b in out.iter_mut() { *b = 0; }
                                match ev {
                                    crate::events::InputEvent::Key(sc) => { out[0]=1; out[1]=sc; }
                                    crate::events::InputEvent::Mouse { x, y, buttons } => {
                                        out[0]=2; out[1]=buttons;
                                        let xb = x.to_le_bytes();
                                        let yb = y.to_le_bytes();
                                        out[4]=xb[0]; out[5]=xb[1]; out[6]=xb[2]; out[7]=xb[3];
                                        out[8]=yb[0]; out[9]=yb[1]; out[10]=yb[2]; out[11]=yb[3];
                                    }
                                    crate::events::InputEvent::None => {}
                                }
                            }
                        }
                        f.eax = 1;
                    } else {
                        // No event: block current task while holding EVENTS lock (prevents lost wakeup).
                        {
                            let mut s = crate::sched::SCHEDULER.lock();
                            s.block_current_for_input();
                        }
                        drop(q);
                        f.eax = 0;
                        return crate::sched::schedule_blocking(frame as u32);
                    }
                }
            } else {
                let ret = crate::api::dispatch_syscall(f.eax, f.ebx, f.ecx, f.edx);
                f.eax = ret;
            }
        }
        14 => {
            let user_fault = crate::paging::page_fault_handler(f.err_code, f.eip);
            if user_fault {
                crate::sched::mark_current_dead();
                return crate::sched::schedule_blocking(frame as u32);
            }
        }
        8 | 10..=13 | 17 => {
            serial::_print(format_args!(
                "\nEXCEPTION {} err={:#x} eip={:#x} cs={:#x} eflags={:#x}\n",
                f.int_no, f.err_code, f.eip, f.cs, f.eflags
            ));
            panic!("CPU exception");
        }
        _ => {
            if f.int_no >= 32 && f.int_no < 48 {
                let irq = (f.int_no - 32) as u8;
                pic_eoi(irq);
            }
        }
    }
    frame as u32
}

fn pic_eoi(irq: u8) {
    if irq >= 8 {
        outb(0xA0, 0x20);
    }
    outb(0x20, 0x20);
}

fn pic_remap(offset1: u8, offset2: u8) {
    let a1 = inb(0x21);
    let a2 = inb(0xA1);

    outb(0x20, 0x11);
    outb(0xA0, 0x11);
    outb(0x21, offset1);
    outb(0xA1, offset2);
    outb(0x21, 0x04);
    outb(0xA1, 0x02);
    outb(0x21, 0x01);
    outb(0xA1, 0x01);

    outb(0x21, a1);
    outb(0xA1, a2);
}

fn pic_set_masks(master: u8, slave: u8) {
    outb(0x21, master);
    outb(0xA1, slave);
}

fn pit_init(hz: u32) {
    let divisor = if hz == 0 { 65535u16 } else { (1193182u32 / hz).clamp(1, 65535) as u16 };
    outb(0x43, 0x36);
    outb(0x40, (divisor & 0xFF) as u8);
    outb(0x40, ((divisor >> 8) & 0xFF) as u8);
}

pub fn ticks() -> u64 {
    unsafe { core::ptr::read_volatile(&TICKS) }
}

pub fn enable_input_irqs() {
    // Enable IRQ0 (timer), IRQ1 (keyboard), IRQ2 (cascade), IRQ12 (mouse).
    pic_set_masks(0xF8, 0xEF);
    serial::_print(format_args!("PS/2 IRQs enabled (IRQ1/IRQ12)\n"));
}

pub fn init() {
    unsafe {
        let mut i = 0usize;
        while i < 256 {
            IDT[i] = IdtEntry::missing();
            i += 1;
        }

        let code_sel: u16 = 0x08;
        IDT[0].set_handler(isr_stub_0 as *const () as usize as u32, code_sel, 0x8E);
        IDT[1].set_handler(isr_stub_1 as *const () as usize as u32, code_sel, 0x8E);
        IDT[2].set_handler(isr_stub_2 as *const () as usize as u32, code_sel, 0x8E);
        IDT[3].set_handler(isr_stub_3 as *const () as usize as u32, code_sel, 0x8E);
        IDT[4].set_handler(isr_stub_4 as *const () as usize as u32, code_sel, 0x8E);
        IDT[5].set_handler(isr_stub_5 as *const () as usize as u32, code_sel, 0x8E);
        IDT[6].set_handler(isr_stub_6 as *const () as usize as u32, code_sel, 0x8E);
        IDT[7].set_handler(isr_stub_7 as *const () as usize as u32, code_sel, 0x8E);
        IDT[8].set_handler(isr_stub_8 as *const () as usize as u32, code_sel, 0x8E);
        IDT[9].set_handler(isr_stub_9 as *const () as usize as u32, code_sel, 0x8E);
        IDT[10].set_handler(isr_stub_10 as *const () as usize as u32, code_sel, 0x8E);
        IDT[11].set_handler(isr_stub_11 as *const () as usize as u32, code_sel, 0x8E);
        IDT[12].set_handler(isr_stub_12 as *const () as usize as u32, code_sel, 0x8E);
        IDT[13].set_handler(isr_stub_13 as *const () as usize as u32, code_sel, 0x8E);
        IDT[14].set_handler(isr_stub_14 as *const () as usize as u32, code_sel, 0x8E);
        IDT[15].set_handler(isr_stub_15 as *const () as usize as u32, code_sel, 0x8E);
        IDT[16].set_handler(isr_stub_16 as *const () as usize as u32, code_sel, 0x8E);
        IDT[17].set_handler(isr_stub_17 as *const () as usize as u32, code_sel, 0x8E);
        IDT[18].set_handler(isr_stub_18 as *const () as usize as u32, code_sel, 0x8E);
        IDT[19].set_handler(isr_stub_19 as *const () as usize as u32, code_sel, 0x8E);

        IDT[32].set_handler(isr_stub_32 as *const () as usize as u32, code_sel, 0x8E); // timer
        IDT[33].set_handler(isr_stub_33 as *const () as usize as u32, code_sel, 0x8E); // keyboard
        IDT[44].set_handler(isr_stub_44 as *const () as usize as u32, code_sel, 0x8E); // mouse

        // Syscall (ring3 callable)
        IDT[0x80].set_handler(isr_stub_128 as *const () as usize as u32, code_sel, 0xEE);

        let idt_ptr = IdtPtr {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: core::ptr::addr_of!(IDT) as u32,
        };

        core::arch::asm!("lidt [{}]", in(reg) &idt_ptr, options(readonly, nostack, preserves_flags));

        pic_remap(0x20, 0x28);
        // Start with timer only; keyboard/mouse IRQs enabled after PS/2 init.
        pic_set_masks(0xFE, 0xFF);
        pit_init(100);

        core::arch::asm!("sti", options(nomem, nostack, preserves_flags));
    }
    serial::_print(format_args!("IDT initialized (exceptions + PIT + int 0x80)\n"));
}
