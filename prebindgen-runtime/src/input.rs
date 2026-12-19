//! Temporary storage for a reconstructed shared slice.
use core::mem::MaybeUninit;

/// Fixed stack budget per temporary, independent of the source type and input length.
pub struct InputBuffer([MaybeUninit<u128>; 64]);

impl Default for InputBuffer {
    #[inline]
    fn default() -> Self {
        Self([MaybeUninit::uninit(); 64])
    }
}

/// Owns the initialized elements until the source call finishes.
pub struct InputRows<'a, T> {
    slots: &'a mut [MaybeUninit<T>],
    initialized: usize,
}

impl InputBuffer {
    /// Reserve exactly one temporary slice, borrowing the vector's spare
    /// capacity if the local buffer is too small. Its length stays unchanged.
    #[inline]
    pub fn rows<'a, T>(&'a mut self, spill: &'a mut Vec<T>, len: usize) -> InputRows<'a, T> {
        // Both types are uninitialized storage. align_to_mut gives us an
        // aligned region in this buffer, never a view of caller memory.
        // For zero-sized T the middle slice is empty and Vec needs no allocation.
        let (_, local, _) = unsafe { self.0.align_to_mut::<MaybeUninit<T>>() };
        let slots = if len <= local.len() {
            local
        } else {
            spill.reserve_exact(len);
            spill.spare_capacity_mut()
        };
        InputRows {
            slots: &mut slots[..len],
            initialized: 0,
        }
    }
}

impl<T> InputRows<'_, T> {
    /// Append one converted row. Panics if all requested rows were written.
    #[inline]
    pub fn push(&mut self, value: T) {
        self.slots[self.initialized].write(value);
        self.initialized += 1;
    }

    /// Borrow the completed values for the lifetime of this guard.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        // Only completed writes advance the initialized count.
        unsafe { core::slice::from_raw_parts(self.slots.as_ptr().cast(), self.initialized) }
    }
}

impl<T> Drop for InputRows<'_, T> {
    #[inline]
    fn drop(&mut self) {
        // We exclusively own precisely this prefix. Slice drop also handles
        // unwinding from a destructor. The spill vector never owns these elements.
        unsafe {
            core::ptr::drop_in_place(core::ptr::slice_from_raw_parts_mut(
                self.slots.as_mut_ptr().cast::<T>(),
                self.initialized,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn exact_fit_spill_empty_and_zero_sized_rows() {
        let mut buffer = InputBuffer::default();
        for len in [0, 128, 129] {
            let mut spill = Vec::new();
            let mut rows = buffer.rows(&mut spill, len);
            for i in 0..len {
                rows.push(i as u64);
            }
            assert!(rows.as_slice().iter().copied().eq(0..len as u64));
        }
        let mut spill = Vec::new();
        let mut rows = buffer.rows(&mut spill, 9);
        for _ in 0..9 {
            rows.push(());
        }
        assert_eq!(rows.as_slice(), &[(); 9]);
    }

    #[test]
    fn over_aligned_rows() {
        #[repr(align(2048))]
        struct Wide(u8);
        let mut buffer = InputBuffer::default();
        let mut spill = Vec::new();
        let mut rows = buffer.rows(&mut spill, 1);
        rows.push(Wide(7));
        assert!(rows.as_slice().as_ptr().is_aligned());
        assert_eq!(rows.as_slice()[0].0, 7);
    }

    #[test]
    fn drops_initialized_prefix_on_error_and_unwind() {
        struct Item<'a>(&'a Cell<usize>);
        impl Drop for Item<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        for len in [8, 1025] {
            let drops = Cell::new(0);
            let mut buffer = InputBuffer::default();
            let mut spill = Vec::new();
            let mut fill = |panic: bool| {
                let mut rows = buffer.rows(&mut spill, len);
                for i in 0..len {
                    if i == 3 {
                        assert!(!panic);
                        return Err(());
                    }
                    rows.push(Item(&drops));
                }
                Ok(())
            };
            assert!(fill(false).is_err());
            assert_eq!(drops.get(), 3);
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fill(true))).is_err());
            assert_eq!(drops.get(), 6);
            let mut rows = buffer.rows(&mut spill, len);
            for _ in 0..len {
                rows.push(Item(&drops));
            }
            assert_eq!(drops.get(), 6);
            drop(rows);
            assert!(spill.is_empty());
            assert_eq!(drops.get(), 6 + len);
        }
    }
}
