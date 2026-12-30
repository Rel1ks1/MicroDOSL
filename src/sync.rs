use core::arch::asm;
use core::cell::UnsafeCell;
use core::sync::atomic::{compiler_fence, AtomicBool, Ordering};

pub struct IrqSpinLock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for IrqSpinLock<T> {}
unsafe impl<T: Send> Send for IrqSpinLock<T> {}

pub struct IrqGuard<'a, T> {
    lock: &'a IrqSpinLock<T>,
    if_was_enabled: bool,
}

impl<T> IrqSpinLock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    pub fn lock(&self) -> IrqGuard<'_, T> {
        let if_was_enabled = interrupts_enabled();
        unsafe {
            asm!("cli", options(nomem, nostack));
        }
        compiler_fence(Ordering::SeqCst);
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            while self.locked.load(Ordering::Relaxed) {
                core::hint::spin_loop();
            }
        }
        IrqGuard {
            lock: self,
            if_was_enabled,
        }
    }
}

impl<T> Drop for IrqGuard<'_, T> {
    fn drop(&mut self) {
        compiler_fence(Ordering::SeqCst);
        self.lock.locked.store(false, Ordering::Release);
        if self.if_was_enabled {
            unsafe {
                asm!("sti", options(nomem, nostack));
            }
        }
    }
}

impl<T> core::ops::Deref for IrqGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> core::ops::DerefMut for IrqGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.lock.value.get() }
    }
}

pub fn interrupts_enabled() -> bool {
    let eflags: u32;
    unsafe {
        asm!(
            "pushfd",
            "pop {eflags}",
            eflags = out(reg) eflags,
            options(nomem, preserves_flags)
        );
    }
    (eflags & (1 << 9)) != 0
}

pub fn without_interrupts<R>(f: impl FnOnce() -> R) -> R {
    let enabled = interrupts_enabled();
    if enabled {
        unsafe { asm!("cli", options(nomem, nostack)); }
    }
    compiler_fence(Ordering::SeqCst);
    let r = f();
    compiler_fence(Ordering::SeqCst);
    if enabled {
        unsafe { asm!("sti", options(nomem, nostack)); }
    }
    r
}
