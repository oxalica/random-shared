use criterion::{Criterion, criterion_group, criterion_main};

#[inline(never)]
fn zero() -> usize {
    0
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("background", |b| {
        b.iter(|| zero());
    });

    c.bench_function("gettid", |b| {
        b.iter(|| {
            let _ = rustix::thread::gettid();
        });
    });

    c.bench_function("thread_local_ptr", |b| {
        #[inline(never)]
        fn my_gettid() -> usize {
            thread_local! {
                static TAG: u8 = const { 0 };
            }
            TAG.with(|p| std::ptr::from_ref(p) as usize)
        }
        b.iter(|| my_gettid());
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
