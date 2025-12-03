use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tx2_iff::fixed::Fixed;
use tx2_iff::noise::{NoiseParams, PpfNoise};

fn ppf_noise_benchmark(c: &mut Criterion) {
    let noise = PpfNoise::new(NoiseParams::default());

    c.bench_function("ppf_noise_single", |b| {
        b.iter(|| noise.noise_2d(black_box(10), black_box(20)))
    });
}

fn fbm_benchmark(c: &mut Criterion) {
    let noise = PpfNoise::new(NoiseParams {
        octaves: 6,
        ..Default::default()
    });

    c.bench_function("fbm_6_octaves", |b| {
        b.iter(|| {
            noise.fbm(
                black_box(Fixed::from_int(10)),
                black_box(Fixed::from_int(20)),
            )
        })
    });
}

criterion_group!(benches, ppf_noise_benchmark, fbm_benchmark);
criterion_main!(benches);
