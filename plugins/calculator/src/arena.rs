//! Fixed-slot zero-leak static arena backing `singularity_alloc` / `singularity_dealloc`.
//! Keeps WASM linear memory strictly constant across millions of calls with zero heap fragmentation.

#[cfg(target_arch = "wasm32")]
pub(crate) const SLOT_COUNT: usize = 4;
#[cfg(target_arch = "wasm32")]
pub(crate) const SLOT_SIZE: usize = 128 * 1024;
#[cfg(target_arch = "wasm32")]
const SCRATCH_SIZE: usize = 16 * 1024;

#[cfg(target_arch = "wasm32")]
#[repr(C, align(8))]
struct AlignedBuf<const N: usize>([u8; N]);

#[cfg(target_arch = "wasm32")]
mod wasm_mem {
    use core::cell::UnsafeCell;

    use super::{AlignedBuf, SCRATCH_SIZE, SLOT_COUNT, SLOT_SIZE};

    struct ArenaCell {
        slots: UnsafeCell<[AlignedBuf<SLOT_SIZE>; SLOT_COUNT]>,
        in_use: UnsafeCell<[bool; SLOT_COUNT]>,
        output: UnsafeCell<AlignedBuf<SCRATCH_SIZE>>,
    }

    // SAFETY: WASM linear memory in Singularity's single-instance guest model is strictly
    // single-threaded (no threads/atomics proposal enabled).
    unsafe impl Sync for ArenaCell {}

    static ARENA: ArenaCell = ArenaCell {
        slots: UnsafeCell::new([const { AlignedBuf([0u8; SLOT_SIZE]) }; SLOT_COUNT]),
        in_use: UnsafeCell::new([false; SLOT_COUNT]),
        output: UnsafeCell::new(AlignedBuf([0u8; SCRATCH_SIZE])),
    };

    pub(crate) fn alloc(len: usize) -> *mut u8 {
        if len == 0 || len > SLOT_SIZE {
            return core::ptr::null_mut();
        }
        // SAFETY: Single-threaded WASM guest execution; no concurrent access to `ARENA.in_use`.
        let used = unsafe { &mut *ARENA.in_use.get() };
        // SAFETY: Single-threaded WASM guest execution; no concurrent access to `ARENA.slots`.
        let slots = unsafe { &mut *ARENA.slots.get() };
        let mut i = 0;
        // BOUNDED: i increments strictly to SLOT_COUNT (4).
        while i < SLOT_COUNT {
            if !used[i] {
                used[i] = true;
                return slots[i].0.as_mut_ptr();
            }
            i += 1;
        }
        core::ptr::null_mut()
    }

    pub(crate) fn dealloc(ptr: *mut u8, _len: usize) {
        if ptr.is_null() {
            return;
        }
        let target = ptr as usize;
        // SAFETY: Single-threaded WASM guest execution; compares raw addresses without aliasing.
        let slots = unsafe { &*ARENA.slots.get() };
        // SAFETY: Single-threaded WASM guest execution; no concurrent access to `ARENA.in_use`.
        let used = unsafe { &mut *ARENA.in_use.get() };
        let mut i = 0;
        // BOUNDED: i increments strictly to SLOT_COUNT (4).
        while i < SLOT_COUNT {
            let start = slots[i].0.as_ptr() as usize;
            if target == start {
                used[i] = false;
                return;
            }
            i += 1;
        }
    }

    /// Writes `bytes` into the dedicated output scratch buffer and returns packed `(ptr | len << 32)`.
    pub(crate) fn publish_output(bytes: &[u8]) -> i64 {
        if bytes.len() > SCRATCH_SIZE {
            return 0;
        }
        // SAFETY: Single-threaded WASM guest; host reads returned slice synchronously before next call.
        unsafe {
            let dst = &mut (*ARENA.output.get()).0;
            let mut i = 0;
            // BOUNDED: i increments strictly to bytes.len() <= SCRATCH_SIZE.
            while i < bytes.len() {
                dst[i] = bytes[i];
                i += 1;
            }
            let ptr = dst.as_ptr() as u32 as u64;
            let len = bytes.len() as u32 as u64;
            (ptr | (len << 32)) as i64
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use wasm_mem::{alloc, dealloc, publish_output};

/// Fixed-capacity byte writer (zero heap allocation, works in `no_std`).
pub(crate) struct BufWriter<const N: usize> {
    buf: [u8; N],
    len: usize,
    overflow: bool,
}

impl<const N: usize> BufWriter<N> {
    pub(crate) const fn new() -> Self {
        Self {
            buf: [0u8; N],
            len: 0,
            overflow: false,
        }
    }

    pub(crate) fn as_slice(&self) -> &[u8] {
        &self.buf[..self.len]
    }

    pub(crate) fn is_overflow(&self) -> bool {
        self.overflow
    }

    pub(crate) fn push_u8(&mut self, v: u8) {
        if self.len < N {
            self.buf[self.len] = v;
            self.len += 1;
        } else {
            self.overflow = true;
        }
    }

    pub(crate) fn push_bytes(&mut self, bytes: &[u8]) {
        if let Some(end) = self.len.checked_add(bytes.len())
            && end <= N
        {
            self.buf[self.len..end].copy_from_slice(bytes);
            self.len = end;
        } else {
            self.overflow = true;
        }
    }

    pub(crate) fn push_str(&mut self, s: &str) {
        self.push_bytes(s.as_bytes());
    }

    pub(crate) fn push_u16_le(&mut self, v: u16) {
        self.push_bytes(&v.to_le_bytes());
    }

    pub(crate) fn push_u32_le(&mut self, v: u32) {
        self.push_bytes(&v.to_le_bytes());
    }

    pub(crate) fn push_f32_le(&mut self, v: f32) {
        self.push_bytes(&v.to_le_bytes());
    }

    pub(crate) fn push_json_escaped(&mut self, bytes: &[u8]) {
        self.push_u8(b'"');
        let mut i = 0;
        // BOUNDED: i increments strictly to bytes.len().
        while i < bytes.len() {
            match bytes[i] {
                b'"' => self.push_bytes(b"\\\""),
                b'\\' => self.push_bytes(b"\\\\"),
                b'\n' => self.push_bytes(b"\\n"),
                b'\r' => self.push_bytes(b"\\r"),
                b'\t' => self.push_bytes(b"\\t"),
                c if c < 0x20 => {}
                c => self.push_u8(c),
            }
            i += 1;
        }
        self.push_u8(b'"');
    }
}
