use criterion::{black_box, criterion_group, criterion_main, Criterion};
// Assuming your struct is imported here
use microbenchmark_chacha::{U32x4}; 

fn bench_bitxor(c: &mut Criterion) {
    let a = U32x4([1, 2, 3, 4]);
    let b = U32x4([5, 6, 7, 8]);

    c.bench_function("u32x4 bitxor", |bench| {
        bench.iter(|| black_box(a) ^ black_box(b))
    });
}

criterion_group!(benches, bench_bitxor);
criterion_main!(benches);
