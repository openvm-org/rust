mod runtime;

use std::hint::black_box;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

static BYTE: AtomicU8 = AtomicU8::new(1);
static WORD: AtomicU64 = AtomicU64::new(2);

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    main();
    loop {
        std::hint::spin_loop();
    }
}

fn main() {
    let byte = BYTE.load(Ordering::SeqCst);
    BYTE.store(byte.wrapping_add(1), Ordering::SeqCst);
    let byte_add = BYTE.fetch_add(2, Ordering::SeqCst);
    let byte_or = BYTE.fetch_or(4, Ordering::SeqCst);
    let byte_swap = BYTE.swap(8, Ordering::SeqCst);
    let byte_cas = BYTE
        .compare_exchange(8, 16, Ordering::SeqCst, Ordering::SeqCst)
        .unwrap_or_else(|value| value);

    let word = WORD.load(Ordering::SeqCst);
    WORD.store(word.wrapping_add(1), Ordering::SeqCst);
    let word_add = WORD.fetch_add(2, Ordering::SeqCst);
    let word_or = WORD.fetch_or(4, Ordering::SeqCst);
    let word_swap = WORD.swap(8, Ordering::SeqCst);
    let word_cas = WORD
        .compare_exchange(8, 16, Ordering::SeqCst, Ordering::SeqCst)
        .unwrap_or_else(|value| value);

    println!(
        "{}",
        black_box(
            u64::from(byte)
                + u64::from(byte_add)
                + u64::from(byte_or)
                + u64::from(byte_swap)
                + u64::from(byte_cas)
                + word
                + word_add
                + word_or
                + word_swap
                + word_cas
        )
    );
}
