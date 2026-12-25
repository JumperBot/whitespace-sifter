use crate::character::get_char_metadata;
use crate::character::Character;
use crate::sift_trim_end;
use crate::sift_trim_start;
use crate::unsafe_vec::UnsafeVec;

/// A utility for `sift` and `sift_inplace`.
pub(crate) fn sift_preallocated<V: UnsafeVec>(in_ptr: *const u8, in_len: usize, out: &mut Vec<u8>) {
    let mut ind: usize = 0;
    sift_trim_start::<V>(in_ptr, in_len, &mut ind, out);
    // Actual sifting
    let mut read_ptr: *const u8 = unsafe { in_ptr.add(ind) };
    let mut copy_ptr: *const u8 = read_ptr;
    let end_ptr: *const u8 = unsafe { in_ptr.add(in_len).sub(1) };

    let mut is_last_whitespace: bool = false;
    let mut is_last_carriage_return: bool = false;
    let mut is_last_carriage_return_line_feed: bool = false;
    while read_ptr <= end_ptr {
        match get_char_metadata(unsafe { read_ptr.read() }) {
            Character::NormalWhitespace => {
                read_ptr = unsafe { read_ptr.add(1) };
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
                is_last_carriage_return = false;
                is_last_carriage_return_line_feed = false;
                continue;
            }
            Character::CarriageReturn => {
                read_ptr = unsafe { read_ptr.add(1) };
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
                is_last_carriage_return = true;
                is_last_carriage_return_line_feed = false;
                continue;
            }
            Character::LineFeed => {
                read_ptr = unsafe { read_ptr.add(1) };
                if is_last_carriage_return {
                    is_last_carriage_return = false;
                    is_last_carriage_return_line_feed = true;
                    continue;
                }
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
                is_last_carriage_return = false;
                is_last_carriage_return_line_feed = false;
                continue;
            }
            Character::SingleByte => {
                read_ptr = unsafe { read_ptr.add(1) };
                is_last_whitespace = false;
                is_last_carriage_return = false;
                is_last_carriage_return_line_feed = false;
                continue;
            }
            Character::MultiByte { len } => read_ptr = unsafe { read_ptr.add(len as usize) },
        }
        is_last_carriage_return = false;
        is_last_whitespace = false;
        is_last_carriage_return_line_feed = false;
    }
    let copy_len: usize = unsafe { (read_ptr as usize).unchecked_sub(copy_ptr as usize) };
    unsafe { V::unchecked_extend(out, read_ptr.sub(copy_len), copy_len) };
    // Implementation of str::trim_end()
    if is_last_carriage_return_line_feed {
        let new_out_len: usize = unsafe { out.len().unchecked_sub(2) };
        unsafe { out.set_len(new_out_len) };
        return;
    }
    sift_trim_end(out, is_last_whitespace);
}
