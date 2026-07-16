use core::ptr::addr_of_mut;

const HEAP_SIZE: usize = 1024 * 1024;

#[repr(align(16))]
struct Heap([u8; HEAP_SIZE]);

static mut HEAP: Heap = Heap([0; HEAP_SIZE]);
static mut NEXT: usize = 0;

#[unsafe(no_mangle)]
pub extern "C" fn sys_halt() {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_rand(_recv_buf: *mut u8, _nbytes: usize) {}

#[unsafe(no_mangle)]
pub extern "C" fn sys_panic(_msg_ptr: *const u8, _len: usize) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sys_log(_msg_ptr: *const u8, _len: usize) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_read(_fd: i32, _recv_buf: *mut u8, _nbytes: usize) -> usize {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_write(_fd: i32, _write_buf: *const u8, _nbytes: usize) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_getenv(
    _recv_buf: *mut u8,
    _recv_nbytes: usize,
    _varname: *const u8,
    _varname_len: usize,
) -> usize {
    usize::MAX
}

#[unsafe(no_mangle)]
pub extern "C" fn sys_argc() -> usize {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_argv(
    _out_buf: *mut u8,
    _out_nbytes: usize,
    _arg_index: usize,
) -> usize {
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_alloc_aligned(nbytes: usize, align: usize) -> *mut u8 {
    let align = align.max(1);
    let next = unsafe { NEXT };
    let Some(aligned) = next.checked_add(align - 1).map(|value| value & !(align - 1)) else {
        sys_panic(core::ptr::null(), 0);
    };
    let Some(end) = aligned.checked_add(nbytes) else {
        sys_panic(core::ptr::null(), 0);
    };
    if end > HEAP_SIZE {
        sys_panic(core::ptr::null(), 0);
    }

    unsafe {
        NEXT = end;
        addr_of_mut!(HEAP.0).cast::<u8>().add(aligned)
    }
}
