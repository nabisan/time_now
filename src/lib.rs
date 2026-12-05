#[cfg(not(all(unix, target_pointer_width = "64")))]
compile_error!("time_now supports 64-bit unix targets only");

#[cfg(target_os = "macos")]
const COUNTER: libc::clockid_t = libc::CLOCK_UPTIME_RAW;
#[cfg(not(target_os = "macos"))]
const COUNTER: libc::clockid_t = libc::CLOCK_MONOTONIC;

pub fn nanoseconds_since_unix_epoch() -> i64 {
    read(libc::CLOCK_REALTIME, "CLOCK_REALTIME")
}

pub fn nanosecond_counter_for_timing() -> i64 {
    read(COUNTER, "the counter clock")
}

fn read(clock: libc::clockid_t, name: &str) -> i64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `ts` is a valid, writable timespec for the duration of the call.
    #[allow(unsafe_code)]
    let rc = unsafe { libc::clock_gettime(clock, &raw mut ts) };
    if rc != 0 {
        failed(name);
    }
    match of_timespec(ts.tv_sec, ts.tv_nsec) {
        Some(ns) => ns,
        None => out_of_range(name),
    }
}

fn of_timespec(sec: i64, nsec: i64) -> Option<i64> {
    i64::try_from(i128::from(sec) * 1_000_000_000 + i128::from(nsec)).ok()
}

#[cold]
#[inline(never)]
fn failed(name: &str) -> ! {
    panic!(
        "clock_gettime({name}) failed: {}",
        std::io::Error::last_os_error()
    )
}

#[cold]
#[inline(never)]
fn out_of_range(name: &str) -> ! {
    panic!("{name} is outside the i64 nanosecond range (1677-09-21 to 2262-04-11 UTC)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[test]
    fn epoch_and_its_neighbours() {
        assert_eq!(of_timespec(0, 0), Some(0));
        assert_eq!(of_timespec(0, 1), Some(1));
        assert_eq!(of_timespec(-1, 999_999_999), Some(-1));
    }

    #[test]
    fn both_ends_of_the_range_are_representable() {
        assert_eq!(of_timespec(9_223_372_036, 854_775_807), Some(i64::MAX));
        assert_eq!(of_timespec(-9_223_372_037, 145_224_192), Some(i64::MIN));
    }

    #[test]
    fn one_past_either_end_is_rejected() {
        assert_eq!(of_timespec(9_223_372_036, 854_775_808), None);
        assert_eq!(of_timespec(-9_223_372_037, 145_224_191), None);
        assert_eq!(of_timespec(i64::MAX, 999_999_999), None);
        assert_eq!(of_timespec(i64::MIN, 0), None);
    }

    #[test]
    fn now_lies_between_two_system_reads() {
        let system = || {
            let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            i64::try_from(d.as_nanos()).unwrap()
        };
        let lo = system();
        let now = nanoseconds_since_unix_epoch();
        let hi = system();
        assert!(lo <= now && now <= hi);
    }

    #[test]
    fn counter_never_goes_back() {
        let mut last = nanosecond_counter_for_timing();
        for _ in 0..1_000_000 {
            let next = nanosecond_counter_for_timing();
            assert!(next >= last);
            last = next;
        }
    }

    #[test]
    fn counter_covers_a_sleep() {
        let start = nanosecond_counter_for_timing();
        std::thread::sleep(Duration::from_millis(10));
        assert!(nanosecond_counter_for_timing() - start >= 10_000_000);
    }
}
