use core::arch::global_asm;
use crate::serial;

static mut KERNEL_ESP_SAVE: u32 = 0;

#[repr(align(16))]
pub struct AlignedStack(pub [u8; 4096]);

static mut DEMO_USER_STACK: AlignedStack = AlignedStack([0; 4096]);
static mut DEMO_KERNEL_IRQ_STACK: AlignedStack = AlignedStack([0; 4096]);
static mut APP_USER_STACK: AlignedStack = AlignedStack([0; 4096]);
static mut APP_KERNEL_IRQ_STACK: AlignedStack = AlignedStack([0; 4096]);

static mut USER_RESULT_TICKS: u32 = 0;
static mut USER_RESULT_API: u32 = 0;

unsafe extern "C" {
    fn usermode_enter(user_eip: u32, user_esp: u32, kernel_esp_save: u32);
    fn usermode_resume_point();
}

global_asm!(r#"
.code32
.global usermode_enter
# void usermode_enter(u32 user_eip, u32 user_esp, u32 kernel_resume_esp_ptr)
usermode_enter:
    push %ebp
    mov %esp, %ebp
    push %ebx
    push %esi
    push %edi

    mov 8(%ebp), %edx    # user_eip
    mov 12(%ebp), %ecx   # user_esp

    # save kernel esp for SYS_EXIT restore
    mov 16(%ebp), %eax   # &KERNEL_ESP_SAVE
    mov %esp, (%eax)

    # set user data segments before dropping to ring3
    mov $0x23, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %fs
    mov %ax, %gs

    # build iret frame for ring3: SS, ESP, EFLAGS, CS, EIP
    pushl $0x23          # user data selector (0x20 | 3)
    pushl %ecx           # user esp
    pushf
    pop %eax
    or $0x200, %eax      # IF=1
    push %eax
    pushl $0x1B          # user code selector (0x18 | 3)
    pushl %edx           # user eip
    iret

.global usermode_resume_point
usermode_resume_point:
    mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %fs
    mov %ax, %gs
    pop %edi
    pop %esi
    pop %ebx
    pop %ebp
    sti
    ret
"#, options(att_syntax));

pub fn kernel_resume_esp() -> u32 {
    unsafe { core::ptr::read_volatile(&KERNEL_ESP_SAVE) }
}

pub fn kernel_resume_eip() -> u32 {
    usermode_resume_point as *const () as usize as u32
}

pub fn enter_user_mode(entry: u32, user_stack_top: u32, kernel_irq_stack_top: u32) {
    unsafe {
        crate::gdt::set_kernel_stack(kernel_irq_stack_top);
        let save_ptr = core::ptr::addr_of!(KERNEL_ESP_SAVE) as u32;
        usermode_enter(entry, user_stack_top, save_ptr);
    }
}

extern "C" fn user_entry_demo() -> ! {
    let ticks: u32;
    let api_ver: u32;
    unsafe {
        core::arch::asm!(
            "int 0x80",
            inout("eax") crate::api::SYS_GET_TICKS => ticks,
            in("ebx") 0u32,
            in("ecx") 0u32,
            in("edx") 0u32,
            options(nostack)
        );
        core::arch::asm!(
            "int 0x80",
            inout("eax") crate::api::SYS_SYSINFO => api_ver,
            in("ebx") 0u32,
            in("ecx") 0u32,
            in("edx") 0u32,
            options(nostack)
        );
        USER_RESULT_TICKS = ticks;
        USER_RESULT_API = api_ver;
        core::arch::asm!(
            "int 0x80",
            in("eax") crate::api::SYS_EXIT,
            in("ebx") 0u32,
            options(nostack, noreturn)
        );
    }
}

pub fn run_demo() -> (u32, u32) {
    unsafe {
        USER_RESULT_TICKS = 0;
        USER_RESULT_API = 0;
        let user_stack_top = core::ptr::addr_of!(DEMO_USER_STACK.0) as u32 + 4096 - 16;
        let kernel_irq_stack_top = core::ptr::addr_of!(DEMO_KERNEL_IRQ_STACK.0) as u32 + 4096 - 16;
        serial::_print(format_args!("Entering ring3 demo...\n"));
        let entry = user_entry_demo as *const () as usize as u32;
        enter_user_mode(entry, user_stack_top, kernel_irq_stack_top);
        (USER_RESULT_TICKS, USER_RESULT_API)
    }
}

pub fn run_app(entry: extern "C" fn() -> !) {
    unsafe {
        let user_stack_top = core::ptr::addr_of!(APP_USER_STACK.0) as u32 + 4096 - 16;
        let kernel_irq_stack_top = core::ptr::addr_of!(APP_KERNEL_IRQ_STACK.0) as u32 + 4096 - 16;
        let entry_addr = entry as *const () as usize as u32;
        enter_user_mode(entry_addr, user_stack_top, kernel_irq_stack_top);
    }
}
