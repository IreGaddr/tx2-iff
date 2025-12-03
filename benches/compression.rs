use criterion::{criterion_group, criterion_main, Criterion};

// Placeholder benchmark - will implement when encoder/decoder are complete
fn compression_benchmark(_c: &mut Criterion) {
    // TODO: Implement compression benchmarks
}

criterion_group!(benches, compression_benchmark);
criterion_main!(benches);
