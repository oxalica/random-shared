use criterion::{criterion_group, criterion_main, Criterion};
use rand::{rngs::SmallRng, seq::IndexedMutRandom, SeedableRng};
use slab::Slab;
use std::{collections::VecDeque, hint::black_box, marker::PhantomData, time::Instant};

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL_ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "jemalloc")]
#[global_allocator]
static GLOBAL_ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

const SEED: u64 = 0xDEAD_BEEF_BEEF_DEAD;

trait MyAllocator {
    type Pointer;
    fn new(capacity: usize) -> Self;
    fn alloc(&mut self) -> Self::Pointer;
    fn dealloc(&mut self, ptr: Self::Pointer);
}

struct NoopAlloc;
impl MyAllocator for NoopAlloc {
    type Pointer = usize;

    fn new(_capacity: usize) -> Self {
        Self
    }

    fn alloc(&mut self) -> Self::Pointer {
        black_box(42)
    }
    fn dealloc(&mut self, ptr: Self::Pointer) {
        black_box(ptr);
    }
}

struct GlobalAlloc<T>(PhantomData<T>);
impl<T: Default> MyAllocator for GlobalAlloc<T> {
    type Pointer = Box<T>;

    fn new(_capacity: usize) -> Self {
        Self(PhantomData)
    }

    fn alloc(&mut self) -> Self::Pointer {
        let mut ptr = <Box<T>>::default();
        black_box(&mut *ptr);
        ptr
    }

    fn dealloc(&mut self, mut ptr: Self::Pointer) {
        black_box(&mut *ptr);
        drop(ptr);
    }
}

struct SlabAlloc<T>(Slab<T>);
impl<T: Default> MyAllocator for SlabAlloc<T> {
    type Pointer = usize;

    fn new(capacity: usize) -> Self {
        Self(Slab::with_capacity(capacity))
    }

    fn alloc(&mut self) -> Self::Pointer {
        let ptr = self.0.insert(T::default());
        black_box(&mut self.0[ptr]);
        ptr
    }

    fn dealloc(&mut self, ptr: Self::Pointer) {
        let mut value = self.0.remove(ptr);
        black_box(&mut value);
    }
}

fn bench<A: MyAllocator>(c: &mut Criterion, name: &str, max_alive: usize) {
    c.bench_function(&format!("{name}-{max_alive}-rand"), |b| {
        b.iter_custom(|iters| {
            let mut allocator = A::new(max_alive);
            // NB: In the loop below, we alloc before dealloc. So there should only be (max_alive - 1) elements.
            let mut alive = (0..(max_alive - 1))
                .map(|_| allocator.alloc())
                .collect::<Vec<_>>();

            let mut rng = SmallRng::seed_from_u64(SEED);
            let inst = Instant::now();
            for _ in 0..iters {
                let elem = alive.choose_mut(&mut rng).unwrap();
                let prev = std::mem::replace(elem, allocator.alloc());
                allocator.dealloc(prev);
            }
            inst.elapsed()
        });
    });

    c.bench_function(&format!("{name}-{max_alive}-seq"), |b| {
        b.iter_custom(|iters| {
            let mut allocator = A::new(max_alive);
            // NB: See above.
            let mut alive = (0..(max_alive - 1))
                .map(|_| allocator.alloc())
                .collect::<VecDeque<_>>();

            let inst = Instant::now();
            for _ in 0..iters {
                let prev = alive.pop_front().unwrap();
                alive.push_back(allocator.alloc());
                allocator.dealloc(prev);
            }
            inst.elapsed()
        });
    });
}

fn criterion_benchmark(c: &mut Criterion) {
    let mut bench_with_len = |max_alive: usize| {
        bench::<NoopAlloc>(c, "noop", max_alive);

        bench::<GlobalAlloc<[usize; 1]>>(c, "global-1w", max_alive);
        bench::<GlobalAlloc<[usize; 4]>>(c, "global-4w", max_alive);
        bench::<GlobalAlloc<[usize; 8]>>(c, "global-8w", max_alive);

        bench::<SlabAlloc<[usize; 1]>>(c, "slab-1w", max_alive);
        bench::<SlabAlloc<[usize; 4]>>(c, "slab-4w", max_alive);
        bench::<SlabAlloc<[usize; 8]>>(c, "slab-8w", max_alive);
    };

    bench_with_len(64);
    bench_with_len(1 << 10);
    bench_with_len(64 << 10);
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
