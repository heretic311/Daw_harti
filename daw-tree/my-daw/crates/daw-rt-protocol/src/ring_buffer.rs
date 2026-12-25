//! Минимальный wait-free SPSC кольцевой буфер без внешних зависимостей.
//! Для продакшена можно заменить или дополнить крейтом `rtrb`.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[repr(align(64))]
struct CachePadded(AtomicUsize);

struct RingInner<T: Copy> {
    buffer: Box<[UnsafeCell<T>]>,
    mask: usize,
    write: CachePadded,
    read: CachePadded,
}

// Безопасно: Producer и Consumer — единственные владельцы, операции требуют `&mut self`.
unsafe impl<T: Copy + Send> Send for RingInner<T> {}
unsafe impl<T: Copy + Send> Sync for RingInner<T> {}

pub struct Producer<T: Copy> {
    inner: Arc<RingInner<T>>,
}

pub struct Consumer<T: Copy> {
    inner: Arc<RingInner<T>>,
}

/// Создаёт пару (Producer, Consumer). `capacity` должна быть степенью двойки >= 2.
pub fn spsc_channel<T: Copy + Default>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    assert!(
        capacity >= 2 && capacity.is_power_of_two(),
        "SPSC capacity must be a power of two >= 2"
    );

    let mut data = Vec::with_capacity(capacity);
    for _ in 0..capacity {
        data.push(UnsafeCell::new(T::default()));
    }

    let inner = Arc::new(RingInner {
        buffer: data.into_boxed_slice(),
        mask: capacity - 1,
        write: CachePadded(AtomicUsize::new(0)),
        read: CachePadded(AtomicUsize::new(0)),
    });

    (
        Producer {
            inner: Arc::clone(&inner),
        },
        Consumer { inner },
    )
}

impl<T: Copy> Producer<T> {
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        let write = self.inner.write.0.load(Ordering::Relaxed);
        let read = self.inner.read.0.load(Ordering::Acquire);
        if write.wrapping_sub(read) == self.inner.buffer.len() {
            return Err(value);
        }
        let idx = write & self.inner.mask;
        unsafe {
            *self.inner.buffer[idx].get() = value;
        }
        self.inner
            .write
            .0
            .store(write.wrapping_add(1), Ordering::Release);
        Ok(())
    }
}

impl<T: Copy> Consumer<T> {
    pub fn try_pop(&mut self) -> Option<T> {
        let read = self.inner.read.0.load(Ordering::Relaxed);
        let write = self.inner.write.0.load(Ordering::Acquire);
        if read == write {
            return None;
        }
        let idx = read & self.inner.mask;
        let value = unsafe { *self.inner.buffer[idx].get() };
        self.inner
            .read
            .0
            .store(read.wrapping_add(1), Ordering::Release);
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_wrap_around() {
        let (mut tx, mut rx) = spsc_channel::<u32>(4);
        assert_eq!(rx.try_pop(), None);
        for i in 1..=4 {
            assert!(tx.try_push(i).is_ok());
        }
        assert_eq!(tx.try_push(5), Err(5));
        assert_eq!(rx.try_pop(), Some(1));
        assert_eq!(rx.try_pop(), Some(2));
        assert!(tx.try_push(5).is_ok());
        assert!(tx.try_push(6).is_ok());
        assert_eq!(rx.try_pop(), Some(3));
        assert_eq!(rx.try_pop(), Some(4));
        assert_eq!(rx.try_pop(), Some(5));
        assert_eq!(rx.try_pop(), Some(6));
        assert_eq!(rx.try_pop(), None);
    }
}
