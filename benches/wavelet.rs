use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tx2_iff::wavelet::Cdf53Transform;

fn wavelet_forward_benchmark(c: &mut Criterion) {
    let width = 256;
    let height = 256;
    let image: Vec<i32> = (0..(width * height)).map(|i| (i % 256) as i32 - 128).collect();

    c.bench_function("wavelet_forward_256x256", |b| {
        b.iter(|| {
            let transform = Cdf53Transform::new(5);
            transform.forward(black_box(&image), width, height).unwrap()
        })
    });
}

fn wavelet_inverse_benchmark(c: &mut Criterion) {
    let width = 256;
    let height = 256;
    let image: Vec<i32> = (0..(width * height)).map(|i| (i % 256) as i32 - 128).collect();

    let transform = Cdf53Transform::new(5);
    let decomposition = transform.forward(&image, width, height).unwrap();

    c.bench_function("wavelet_inverse_256x256", |b| {
        b.iter(|| transform.inverse(black_box(&decomposition)).unwrap())
    });
}

criterion_group!(benches, wavelet_forward_benchmark, wavelet_inverse_benchmark);
criterion_main!(benches);
