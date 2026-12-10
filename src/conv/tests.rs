use crate::drog;
use crate::matrix::Matrix;

use super::conv2d;
use super::variants;

fn max_abs_diff(a: &Matrix<f32>, b: &Matrix<f32>) -> f32 {
    a.values()
        .iter()
        .zip(b.values())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0f32, f32::max)
}

fn test_image() -> Matrix<f32> {
    let width = 97;
    let height = 61;

    let mut state = 12345u32;
    let values = (0..width * height)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as f32 / 255.0
        })
        .collect();

    Matrix::new(values, width, height)
}

#[test]
fn fused_matches_two_calls() {
    let image = test_image();
    let (x_kernel, y_kernel) = drog::kernel(7, 1.0);

    let expected_x = conv2d(&image, &x_kernel);
    let expected_y = conv2d(&image, &y_kernel);

    let (x, y) = variants::conv2d_fused(&image, &x_kernel, &y_kernel);

    assert!(max_abs_diff(&expected_x, &x) < 1e-6);
    assert!(max_abs_diff(&expected_y, &y) < 1e-6);
}

#[test]
fn separable_matches_two_calls() {
    let image = test_image();
    let (x_kernel, y_kernel) = drog::kernel(7, 1.0);
    let (derivative, smoothing) = variants::profiles(7, 1.0);

    let expected_x = conv2d(&image, &x_kernel);
    let expected_y = conv2d(&image, &y_kernel);

    let x = variants::conv2d_separable(&image, &derivative, &smoothing);
    let y = variants::conv2d_separable(&image, &smoothing, &derivative);

    assert!(max_abs_diff(&expected_x, &x) < 1e-4);
    assert!(max_abs_diff(&expected_y, &y) < 1e-4);
}

#[test]
fn separable_fused_matches_two_calls() {
    let image = test_image();
    let (x_kernel, y_kernel) = drog::kernel(7, 1.0);
    let (derivative, smoothing) = variants::profiles(7, 1.0);

    let expected_x = conv2d(&image, &x_kernel);
    let expected_y = conv2d(&image, &y_kernel);

    let (x, y) = variants::conv2d_separable_fused(&image, &derivative, &smoothing);

    assert!(max_abs_diff(&expected_x, &x) < 1e-4);
    assert!(max_abs_diff(&expected_y, &y) < 1e-4);
}

#[test]
fn profiles_outer_product_matches_drog_kernel() {
    for (size, std_dev) in [(3usize, 0.5f32), (7, 1.0), (11, 1.5)] {
        let (x_kernel, y_kernel) = drog::kernel(size, std_dev);
        let (derivative, smoothing) = variants::profiles(size, std_dev);

        for i in 0..size {
            for j in 0..size {
                assert!((x_kernel.get(i, j) - derivative[i] * smoothing[j]).abs() < 1e-6);
                assert!((y_kernel.get(i, j) - smoothing[i] * derivative[j]).abs() < 1e-6);
            }
        }
    }
}

#[test]
fn separable_fused_pipeline_matches_two_calls() {
    for (size, std_dev) in [(3usize, 0.5f32), (5, 0.8), (7, 1.0), (9, 1.4)] {
        let image = test_image();
        let (x_kernel, y_kernel) = drog::kernel(size, std_dev);
        let (derivative, smoothing) = variants::profiles(size, std_dev);

        let expected_x = conv2d(&image, &x_kernel);
        let expected_y = conv2d(&image, &y_kernel);

        let (x, y) = variants::conv2d_separable_fused(&image, &derivative, &smoothing);

        assert!(max_abs_diff(&expected_x, &x) < 1e-4);
        assert!(max_abs_diff(&expected_y, &y) < 1e-4);
    }
}
