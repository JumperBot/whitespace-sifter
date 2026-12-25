pub(crate) trait UnsafeVec {
    /// Push to a `Vec` without checking the capacity.
    #[allow(clippy::inline_always)]
    #[inline(always)]
    unsafe fn unchecked_push(vec: &mut Vec<u8>, item: u8) {
        unsafe {
            std::ptr::write(vec.as_mut_ptr().add(vec.len()), item);
            vec.set_len(vec.len().unchecked_add(1));
        }
    }

    /// Extend a `Vec` without checking the capacity.
    unsafe fn unchecked_extend(vec: &mut Vec<u8>, ptr: *const u8, len: usize);
}

/// `UnsafeVec` using `std::ptr::copy_nonoverlapping`
pub(crate) struct MemcpyUnsafeVec {}

/// `UnsafeVec` using `std::ptr::copy`
pub(crate) struct MemmoveUnsafeVec {}

impl UnsafeVec for MemcpyUnsafeVec {
    #[allow(clippy::inline_always)]
    #[inline(always)]
    unsafe fn unchecked_extend(vec: &mut Vec<u8>, ptr: *const u8, len: usize) {
        std::ptr::copy_nonoverlapping(ptr, vec.as_mut_ptr().add(vec.len()), len);
        vec.set_len(vec.len().unchecked_add(len));
    }
}

impl UnsafeVec for MemmoveUnsafeVec {
    #[allow(clippy::inline_always)]
    #[inline(always)]
    unsafe fn unchecked_extend(vec: &mut Vec<u8>, ptr: *const u8, len: usize) {
        std::ptr::copy(ptr, vec.as_mut_ptr().add(vec.len()), len);
        vec.set_len(vec.len().unchecked_add(len));
    }
}
