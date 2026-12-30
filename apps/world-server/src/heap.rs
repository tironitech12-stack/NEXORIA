//! Só nos testes: conta a memória que a thread atual segura.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

struct Counting;
thread_local!(static LIVE: Cell<isize> = const { Cell::new(0) });
thread_local!(static ASKED: Cell<usize> = const { Cell::new(0) });
fn add(n: isize) {
    let _ = LIVE.try_with(|v| v.set(v.get() + n));
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        add(l.size() as isize);
        let _ = ASKED.try_with(|v| v.set(v.get() + l.size()));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        add(-(l.size() as isize));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Counting = Counting;

/// Bytes que continuam ocupados depois de `run`, contando o que ele devolve.
pub fn retained<T>(run: impl FnOnce() -> T) -> usize {
    let before = LIVE.with(Cell::get);
    let kept = run();
    let after = LIVE.with(Cell::get);
    drop(kept);
    (after - before).max(0) as usize
}

/// Bytes pedidos enquanto `run` roda, mesmo os já devolvidos.
pub fn allocated(run: impl FnOnce()) -> usize {
    let before = ASKED.with(Cell::get);
    run();
    ASKED.with(Cell::get) - before
}
