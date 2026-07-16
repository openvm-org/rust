use std::hint::black_box;

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn openvm_load_i16(ptr: *const u8) -> i16 {
    unsafe { ptr.cast::<i16>().read_unaligned() }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn openvm_load_i32(ptr: *const u8) -> i32 {
    unsafe { ptr.cast::<i32>().read_unaligned() }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn openvm_load_i64(ptr: *const u8) -> i64 {
    unsafe { ptr.cast::<i64>().read_unaligned() }
}

fn main() {
    let bytes = black_box([0u8; 16]);
    let ptr = unsafe { bytes.as_ptr().add(1) };
    let values = (openvm_load_i16(ptr), openvm_load_i32(ptr), openvm_load_i64(ptr));
    println!("{:?}", black_box(values));
}
