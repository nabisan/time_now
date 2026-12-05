use std::hint::black_box;
use std::time::{Instant, SystemTime};

const CALLS: u32 = 10_000_000;

fn bench<T>(name: &str, f: impl Fn() -> T) {
    for _ in 0..CALLS / 10 {
        black_box(f());
    }
    let start = Instant::now();
    for _ in 0..CALLS {
        black_box(f());
    }
    let ns = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    println!("{name:<32} {ns:>7.2} ns/call");
}

fn main() {
    bench("std SystemTime::now", SystemTime::now);
    bench("std Instant::now", Instant::now);
    bench(
        "nanoseconds_since_unix_epoch",
        time_now::nanoseconds_since_unix_epoch,
    );
    bench(
        "nanosecond_counter_for_timing",
        time_now::nanosecond_counter_for_timing,
    );
}
