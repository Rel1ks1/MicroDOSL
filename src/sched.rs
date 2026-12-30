use crate::sync::IrqSpinLock;

pub const MAX_TASKS: usize = 8;
pub const KERNEL_STACK_SIZE: usize = 8192;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TrapFrame {
    pub gs: u32,
    pub fs: u32,
    pub es: u32,
    pub ds: u32,
    pub edi: u32,
    pub esi: u32,
    pub ebp: u32,
    pub esp_dummy: u32,
    pub ebx: u32,
    pub edx: u32,
    pub ecx: u32,
    pub eax: u32,
    pub int_no: u32,
    pub err_code: u32,
    pub eip: u32,
    pub cs: u32,
    pub eflags: u32,
    pub user_esp: u32,
    pub user_ss: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Empty,
    Ready,
    Running,
    Blocked,
    Dead,
}

#[repr(align(16))]
#[derive(Clone, Copy)]
pub struct KernelStack(pub [u8; KERNEL_STACK_SIZE]);

pub struct Task {
    pub id: usize,
    pub state: TaskState,
    pub esp: u32,
    pub kernel_stack: KernelStack,
    pub is_user: bool,
    pub kstack_top: u32,
    pub cr3: u32,
    pub owns_address_space: bool,
}

impl Task {
    pub const fn empty() -> Self {
        Self {
            id: 0,
            state: TaskState::Empty,
            esp: 0,
            kernel_stack: KernelStack([0; KERNEL_STACK_SIZE]),
            is_user: false,
            kstack_top: 0,
            cr3: 0,
            owns_address_space: false,
        }
    }

    pub fn kernel_stack_top(&self) -> u32 {
        if self.kstack_top != 0 {
            return self.kstack_top;
        }
        let base = self.kernel_stack.0.as_ptr() as u32;
        base + KERNEL_STACK_SIZE as u32
    }
}

unsafe extern "C" {
    static stack_top: u8;
}

fn bootstrap_stack_top() -> u32 {
    core::ptr::addr_of!(stack_top) as u32
}

pub struct Scheduler {
    pub tasks: [Task; MAX_TASKS],
    pub current: usize,
    pub initialized: bool,
    pub waiting_input_task: Option<usize>,
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            tasks: [const { Task::empty() }; MAX_TASKS],
            current: 0,
            initialized: false,
            waiting_input_task: None,
        }
    }

    pub fn init(&mut self) {
        // slot 0 = current kernel bootstrap task (desktop/kernel main)
        self.tasks[0] = Task::empty();
        self.tasks[0].id = 0;
        self.tasks[0].state = TaskState::Running;
        self.tasks[0].esp = 0; // saved on first timer/context switch
        self.tasks[0].is_user = false;
        self.tasks[0].kstack_top = bootstrap_stack_top();
        self.tasks[0].cr3 = crate::paging::kernel_pd_phys();
        self.current = 0;
        self.initialized = true;
        crate::gdt::set_kernel_stack(self.tasks[0].kstack_top);
    }

    fn alloc_slot(&mut self) -> Option<usize> {
        let mut i = 0usize;
        while i < MAX_TASKS {
            if self.tasks[i].state == TaskState::Empty || self.tasks[i].state == TaskState::Dead {
                if self.tasks[i].owns_address_space && self.tasks[i].cr3 != 0 {
                    crate::paging::free_user_address_space(self.tasks[i].cr3);
                }
                self.tasks[i].id = i;
                self.tasks[i].state = TaskState::Empty;
                self.tasks[i].esp = 0;
                self.tasks[i].is_user = false;
                self.tasks[i].kstack_top = 0;
                self.tasks[i].cr3 = 0;
                self.tasks[i].owns_address_space = false;
                // don't zero kernel_stack (big copy); it will be overwritten on setup
                return Some(i);
            }
            i += 1;
        }
        None
    }

    pub fn add_kernel_task(&mut self, entry: extern "C" fn() -> !) -> Option<usize> {
        let idx = self.alloc_slot()?;
        let top = self.tasks[idx].kernel_stack_top() & !0xF;
        unsafe {
            let mut sp = top as *mut u32;
            // ring0 iret frame (no user_ss/user_esp popped by CPU)
            sp = sp.sub(1); *sp = 0x202; // eflags
            sp = sp.sub(1); *sp = 0x08;  // cs
            sp = sp.sub(1); *sp = entry as usize as u32; // eip
            sp = sp.sub(1); *sp = 0; // err
            sp = sp.sub(1); *sp = 0; // int_no
            sp = sp.sub(1); *sp = 0; // eax
            sp = sp.sub(1); *sp = 0; // ecx
            sp = sp.sub(1); *sp = 0; // edx
            sp = sp.sub(1); *sp = 0; // ebx
            sp = sp.sub(1); *sp = 0; // esp_dummy
            sp = sp.sub(1); *sp = 0; // ebp
            sp = sp.sub(1); *sp = 0; // esi
            sp = sp.sub(1); *sp = 0; // edi
            sp = sp.sub(1); *sp = 0x10; // ds
            sp = sp.sub(1); *sp = 0x10; // es
            sp = sp.sub(1); *sp = 0x10; // fs
            sp = sp.sub(1); *sp = 0x10; // gs
            self.tasks[idx].esp = sp as u32;
        }
        self.tasks[idx].state = TaskState::Ready;
        self.tasks[idx].is_user = false;
        self.tasks[idx].cr3 = crate::paging::kernel_pd_phys();
        self.tasks[idx].owns_address_space = false;
        Some(idx)
    }

    pub fn add_user_task(&mut self, entry_eip: u32, user_stack_top: u32) -> Option<usize> {
        let pd = crate::paging::create_user_address_space().unwrap_or(crate::paging::kernel_pd_phys());
        let owns = pd != crate::paging::kernel_pd_phys();
        self.add_user_task_with_pd(entry_eip, user_stack_top, pd, owns)
    }

    pub fn add_user_task_with_pd(&mut self, entry_eip: u32, user_stack_top: u32, pd_phys: u32, owns_pd: bool) -> Option<usize> {
        let idx = self.alloc_slot()?;
        let top = self.tasks[idx].kernel_stack_top() & !0xF;
        unsafe {
            let mut sp = top as *mut u32;
            // ring3 iret frame (CPU will pop user_esp/user_ss)
            sp = sp.sub(1); *sp = 0x23; // user_ss
            sp = sp.sub(1); *sp = user_stack_top & !0xF; // user_esp
            sp = sp.sub(1); *sp = 0x202; // eflags IF=1
            sp = sp.sub(1); *sp = 0x1B; // user cs
            sp = sp.sub(1); *sp = entry_eip; // eip
            sp = sp.sub(1); *sp = 0; // err
            sp = sp.sub(1); *sp = 0; // int_no
            sp = sp.sub(1); *sp = 0; // eax
            sp = sp.sub(1); *sp = 0; // ecx
            sp = sp.sub(1); *sp = 0; // edx
            sp = sp.sub(1); *sp = 0; // ebx
            sp = sp.sub(1); *sp = 0; // esp_dummy
            sp = sp.sub(1); *sp = 0; // ebp
            sp = sp.sub(1); *sp = 0; // esi
            sp = sp.sub(1); *sp = 0; // edi
            sp = sp.sub(1); *sp = 0x23; // ds
            sp = sp.sub(1); *sp = 0x23; // es
            sp = sp.sub(1); *sp = 0x23; // fs
            sp = sp.sub(1); *sp = 0x23; // gs
            self.tasks[idx].esp = sp as u32;
        }
        self.tasks[idx].state = TaskState::Ready;
        self.tasks[idx].is_user = true;
        self.tasks[idx].cr3 = pd_phys;
        self.tasks[idx].owns_address_space = owns_pd;
        Some(idx)
    }

    pub fn current_index(&self) -> usize { self.current }
    pub fn current_is_user(&self) -> bool { self.tasks[self.current].is_user }

    pub fn mark_current_dead(&mut self) {
        let cur = self.current;
        self.tasks[cur].state = TaskState::Dead;
        self.tasks[cur].esp = 0;
    }

    pub fn block_current_for_input(&mut self) {
        let cur = self.current;
        self.tasks[cur].state = TaskState::Blocked;
        self.waiting_input_task = Some(cur);
    }

    pub fn wake_input_task(&mut self) -> bool {
        if let Some(idx) = self.waiting_input_task {
            if idx < MAX_TASKS && self.tasks[idx].state == TaskState::Blocked {
                self.tasks[idx].state = TaskState::Ready;
                self.waiting_input_task = None;
                return true;
            }
            self.waiting_input_task = None;
        }
        false
    }

    pub fn schedule(&mut self, current_esp: u32, can_block_current: bool) -> u32 {
        if !self.initialized { return current_esp; }
        let cur = self.current;
        match self.tasks[cur].state {
            TaskState::Running => { self.tasks[cur].esp = current_esp; self.tasks[cur].state = TaskState::Ready; }
            TaskState::Blocked => {
                self.tasks[cur].esp = current_esp;
                if !can_block_current { self.tasks[cur].state = TaskState::Ready; }
            }
            TaskState::Dead => {}
            TaskState::Ready | TaskState::Empty => { self.tasks[cur].esp = current_esp; }
        }

        let mut next = (cur + 1) % MAX_TASKS;
        let mut tries = 0usize;
        while tries < MAX_TASKS {
            if self.tasks[next].state == TaskState::Ready {
                self.current = next;
                self.tasks[next].state = TaskState::Running;
                let top = self.tasks[next].kernel_stack_top();
                crate::gdt::set_kernel_stack(top);
                let next_cr3 = self.tasks[next].cr3;
                let cur_cr3 = self.tasks[cur].cr3;
                if next_cr3 != 0 && next_cr3 != cur_cr3 {
                    crate::paging::switch_address_space(next_cr3);
                }
                return self.tasks[next].esp;
            }
            next = (next + 1) % MAX_TASKS;
            tries += 1;
        }

        // fallback: keep current if runnable
        if self.tasks[cur].state == TaskState::Ready || self.tasks[cur].state == TaskState::Running {
            self.tasks[cur].state = TaskState::Running;
            self.current = cur;
            return if self.tasks[cur].esp != 0 { self.tasks[cur].esp } else { current_esp };
        }

        current_esp
    }
}

pub static SCHEDULER: IrqSpinLock<Scheduler> = IrqSpinLock::new(Scheduler::new());

pub fn init() {
    let mut s = SCHEDULER.lock();
    s.init();
}

pub fn add_kernel_task(entry: extern "C" fn() -> !) -> Option<usize> {
    let mut s = SCHEDULER.lock();
    s.add_kernel_task(entry)
}

pub fn add_user_task(entry_eip: u32, user_stack_top: u32) -> Option<usize> {
    let mut s = SCHEDULER.lock();
    s.add_user_task(entry_eip, user_stack_top)
}

pub fn add_user_task_with_pd(entry_eip: u32, user_stack_top: u32, pd_phys: u32, owns_pd: bool) -> Option<usize> {
    let mut s = SCHEDULER.lock();
    s.add_user_task_with_pd(entry_eip, user_stack_top, pd_phys, owns_pd)
}

pub fn schedule(current_esp: u32) -> u32 {
    let mut s = SCHEDULER.lock();
    s.schedule(current_esp, false)
}

pub fn schedule_blocking(current_esp: u32) -> u32 {
    let mut s = SCHEDULER.lock();
    s.schedule(current_esp, true)
}

pub fn mark_current_dead() {
    let mut s = SCHEDULER.lock();
    s.mark_current_dead();
}

pub fn block_current_for_input() {
    let mut s = SCHEDULER.lock();
    s.block_current_for_input();
}

pub fn wake_input_task() -> bool {
    let mut s = SCHEDULER.lock();
    s.wake_input_task()
}

pub fn is_initialized() -> bool {
    let s = SCHEDULER.lock();
    s.initialized
}

pub fn current_is_user() -> bool {
    let s = SCHEDULER.lock();
    s.current_is_user()
}

pub fn current_has_isolated_address_space() -> bool {
    let s = SCHEDULER.lock();
    let cur = s.current;
    s.tasks[cur].is_user && s.tasks[cur].owns_address_space && s.tasks[cur].cr3 != 0
}

pub fn task_is_done(id: usize) -> bool {
    let s = SCHEDULER.lock();
    if id >= MAX_TASKS { return true; }
    matches!(s.tasks[id].state, TaskState::Dead | TaskState::Empty)
}

extern "C" fn idle_task() -> ! {
    loop {
        unsafe {
            core::arch::asm!("sti", "hlt", options(nomem, nostack));
        }
    }
}

pub fn spawn_idle_task() {
    let _ = add_kernel_task(idle_task);
}
