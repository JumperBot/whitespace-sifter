use crate::character::get_char_metadata;
use crate::character::Character;
use crate::character::CARRIAGE_RETURN;
use crate::character::LINE_FEED;
use crate::sift_trim_end;
use crate::sift_trim_start;
use crate::unsafe_vec::UnsafeVec;

/// A utility for `sift_preserve_newlines` and `sift_inplace_preserve_newlines`.
pub(crate) fn sift_preallocated_until_newline<V: UnsafeVec>(
    in_ptr: *const u8,
    in_len: usize,
    ind: &mut usize,
    out: &mut Vec<u8>,
) {
    sift_trim_start::<V>(in_ptr, in_len, ind, out);
    // Actual sifting
    let mut read_ptr: *const u8 = unsafe { in_ptr.add(*ind) };
    let mut copy_ptr: *const u8 = read_ptr;
    let end_ptr: *const u8 = unsafe { in_ptr.add(in_len).sub(1) };

    let mut is_last_whitespace: bool = false;
    let mut is_last_carriage_return: bool = false;
    while read_ptr <= end_ptr {
        match get_char_metadata(unsafe { read_ptr.read() }) {
            Character::LineFeed => {
                read_ptr = unsafe { read_ptr.add(1) };
                let copy_len: usize = unsafe {
                    (read_ptr as usize)
                        .unchecked_sub(copy_ptr as usize)
                        .unchecked_sub(1)
                };
                unsafe { V::unchecked_extend(out, copy_ptr, copy_len) };
                // Implementation of str::trim_end()
                if is_last_whitespace {
                    let new_out_mut_len: usize = unsafe { out.len().unchecked_sub(1) };
                    unsafe { out.set_len(new_out_mut_len) };
                }
                // Append newline
                if is_last_carriage_return {
                    unsafe { V::unchecked_push(out, CARRIAGE_RETURN) };
                }
                unsafe { V::unchecked_push(out, LINE_FEED) };
                *ind = unsafe { (read_ptr as usize).unchecked_sub(in_ptr as usize) };
                return;
            }
            Character::CarriageReturn => {
                read_ptr = unsafe { read_ptr.add(1) };
                is_last_carriage_return = true;
                if is_last_whitespace {
                    let copy_len: usize = unsafe {
                        (read_ptr as usize)
                            .unchecked_sub(copy_ptr as usize)
                            .unchecked_sub(1)
                    };
                    unsafe { V::unchecked_extend(out, copy_ptr, copy_len) };
                    copy_ptr = read_ptr;
                    continue;
                }
                is_last_whitespace = true;
                continue;
            }
            Character::NormalWhitespace => {
                read_ptr = unsafe { read_ptr.add(1) };
                is_last_carriage_return = false;
                if is_last_whitespace {
                    let copy_len: usize = unsafe {
                        (read_ptr as usize)
                            .unchecked_sub(copy_ptr as usize)
                            .unchecked_sub(1)
                    };
                    unsafe { V::unchecked_extend(out, copy_ptr, copy_len) };
                    copy_ptr = read_ptr;
                    continue;
                }
                is_last_whitespace = true;
                continue;
            }
            Character::SingleByte => {
                read_ptr = unsafe { read_ptr.add(1) };
                is_last_whitespace = false;
                is_last_carriage_return = false;
                continue;
            }
            Character::MultiByte { len } => read_ptr = unsafe { read_ptr.add(len as usize) },
        }
        is_last_carriage_return = false;
        is_last_whitespace = false;
    }
    let copy_len: usize = unsafe { (read_ptr as usize).unchecked_sub(copy_ptr as usize) };
    unsafe { V::unchecked_extend(out, copy_ptr, copy_len) };
    sift_trim_end(out, is_last_whitespace);
    *ind = unsafe { (read_ptr as usize).unchecked_sub(in_ptr as usize) };
}
