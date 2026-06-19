use std::{
    cell::UnsafeCell,
    hint::black_box,
    sync::{
        Barrier,
        atomic::{AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

use criterion::{Criterion, criterion_group, criterion_main};

#[derive(Default)]
#[repr(align(64))]
struct State {
    amo: AtomicU32,
    mutex: std::sync::Mutex<u32>,
    spin: spin::Mutex<u32>,
    unsync: UnsafeCell<u32>,
}

unsafe impl Sync for State {}

impl State {
    fn amo_add(&self) -> u32 {
        self.amo.fetch_add(1, Ordering::Relaxed)
    }

    fn amo_fetch_or(&self) -> u32 {
        self.amo.fetch_or(1, Ordering::Relaxed)
    }

    fn mutex_add(&self) -> u32 {
        let mut guard = self.mutex.lock().unwrap();
        let prev = *guard;
        *guard += 1;
        prev
    }

    fn spin_add(&self) -> u32 {
        let mut guard = self.spin.lock();
        let prev = *guard;
        *guard += 1;
        prev
    }

    #[cfg(target_arch = "x86_64")]
    fn unsync_add(&self) -> u32 {
        let mut ret: u32 = 1;
        unsafe {
            core::arch::asm!(
                "xadd dword ptr [{ptr:r}], {out:e}",
                ptr = in(reg) self.unsync.get(),
                out = inout(reg) ret,
            )
        }
        ret
    }
}

fn benchmark(c: &mut Criterion) {
    for threads in [1u32, 2, 8, 16] {
        run_benches(c, threads, "amo-add", State::amo_add);
        run_benches(c, threads, "amo-or", State::amo_fetch_or);
        run_benches(c, threads, "mutex", State::mutex_add);
        run_benches(c, threads, "spin", State::spin_add);
        run_benches(c, threads, "unsync", State::unsync_add);
    }
}

fn run_benches<T, F>(c: &mut Criterion, threads: u32, name: &str, f: F)
where
    F: Fn(&State) -> T + Sync + Copy,
{
    c.bench_function(&format!("{name}-avg-t{threads}"), |b| {
        b.iter_custom(|iter| {
            let iter = iter.try_into().unwrap();
            let mut results = run_bench_single(threads, iter, f);
            results.sort_unstable();
            results.iter().sum::<Duration>() / threads
        });
    });

    c.bench_function(&format!("{name}-max-t{threads}"), |b| {
        b.iter_custom(|iter| {
            let iter = iter.try_into().unwrap();
            let results = run_bench_single(threads, iter, f);
            results.iter().cloned().max().unwrap()
        });
    });
}

fn run_bench_single<T, F>(threads: u32, iter_per_thread: u32, f: F) -> Vec<Duration>
where
    F: Fn(&State) -> T + Sync,
{
    let barrier = Barrier::new(threads.try_into().unwrap());
    let state = Box::new(State::default());
    let ret = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    barrier.wait();
                    let t = Instant::now();
                    for _ in 0..black_box(iter_per_thread) {
                        black_box(f(&state));
                    }
                    t.elapsed()
                })
            })
            .collect();
        handles.into_iter().map(|j| j.join().unwrap()).collect()
    });
    black_box(state);
    ret
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
