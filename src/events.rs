use crate::sync::IrqSpinLock;

pub const EVENT_BUF_SIZE: usize = 128;

#[derive(Clone, Copy)]
pub enum InputEvent {
    None,
    Key(u8),
    Mouse { x: i32, y: i32, buttons: u8 },
}

pub struct EventQueue {
    buf: [InputEvent; EVENT_BUF_SIZE],
    head: usize,
    tail: usize,
}

impl EventQueue {
    pub const fn new() -> Self {
        Self {
            buf: [InputEvent::None; EVENT_BUF_SIZE],
            head: 0,
            tail: 0,
        }
    }

    pub fn push(&mut self, ev: InputEvent) {
        let next = (self.head + 1) % EVENT_BUF_SIZE;
        if next == self.tail {
            return; // drop if full
        }
        self.buf[self.head] = ev;
        self.head = next;
    }

    pub fn pop(&mut self) -> Option<InputEvent> {
        if self.head == self.tail {
            return None;
        }
        let ev = self.buf[self.tail];
        self.tail = (self.tail + 1) % EVENT_BUF_SIZE;
        Some(ev)
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub fn peek(&self) -> Option<InputEvent> {
        if self.head == self.tail { return None; }
        Some(self.buf[self.tail])
    }
}

pub static EVENTS: IrqSpinLock<EventQueue> = IrqSpinLock::new(EventQueue::new());

pub fn push_event(ev: InputEvent) {
    let mut q = EVENTS.lock();
    q.push(ev);
}

pub fn pop_event() -> Option<InputEvent> {
    let mut q = EVENTS.lock();
    q.pop()
}

pub fn peek_event() -> Option<InputEvent> {
    let q = EVENTS.lock();
    q.peek()
}

pub fn has_event() -> bool {
    let q = EVENTS.lock();
    !q.is_empty()
}
