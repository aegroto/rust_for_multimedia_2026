use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};

use rust_for_multimedia_2023::conv::{conv2d, variants};
use rust_for_multimedia_2023::drog;
use rust_for_multimedia_2023::helpers::normalize_image_matrix;
use rust_for_multimedia_2023::matrix::Matrix;

fn load_normalized_image() -> Matrix<f32> {
    let image = image::io::Reader::open("assets/myownlena.png")
        .unwrap()
        .decode()
        .unwrap()
        .to_luma8();

    let pixels = image.as_flat_samples().as_slice().to_vec();
    let matrix = Matrix::new(
        pixels,
        image.width() as usize,
        image.height() as usize
    );

    normalize_image_matrix(&matrix)
}

fn bench_conv(c: &mut Criterion) {
    let image = load_normalized_image();
    let (x_kernel, y_kernel) = drog::kernel(7, 1.0);
    let (derivative, smoothing) = variants::profiles(7, 1.0);

    let mut group = c.benchmark_group("conv2d-drog");
    group.sample_size(10);

    group.bench_function("two_calls", |b| {
        b.iter(|| {
            let x_response = conv2d(black_box(&image), &x_kernel);
            let y_response = conv2d(black_box(&image), &y_kernel);

            black_box((x_response, y_response));
        })
    });

    group.bench_function("fused", |b| {
        b.iter(|| variants::conv2d_fused(black_box(&image), &x_kernel, &y_kernel))
    });

    group.bench_function("separable", |b| {
        b.iter(|| {
            let x_response = variants::conv2d_separable(black_box(&image), &derivative, &smoothing);
            let y_response = variants::conv2d_separable(black_box(&image), &smoothing, &derivative);

            black_box((x_response, y_response));
        })
    });

    group.bench_function("separable_fused", |b| {
        b.iter(|| variants::conv2d_separable_fused(black_box(&image), &derivative, &smoothing))
    });

    group.finish();
}

criterion_group!(benches, bench_conv);
criterion_main!(benches);
