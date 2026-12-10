//! Alternative implementations of the DroG convolution, used to measure
//! what the direct `conv2d` costs compared to a fused loop and to the
//! separable decomposition of the kernels.

use crate::matrix::Matrix;

/// One loop over the image, both kernels applied at once. The border is
/// handled like `conv2d`: a kernel position outside the image
/// contributes nothing.
pub fn conv2d_fused(
    image: &Matrix<f32>,
    kernel_x: &Matrix<f32>,
    kernel_y: &Matrix<f32>,
) -> (Matrix<f32>, Matrix<f32>) {
    let mut x_response = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());
    let mut y_response = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

    let flipped_x = kernel_x.flipped();
    let flipped_y = kernel_y.flipped();

    let half_width = flipped_x.width() as i32 / 2;
    let half_height = flipped_x.height() as i32 / 2;

    for ix in 0..image.width() {
        for iy in 0..image.height() {
            let mut convolved_x = 0.0f32;
            let mut convolved_y = 0.0f32;

            for kx in 0..flipped_x.width() {
                for ky in 0..flipped_x.height() {
                    let weight_x = flipped_x.get(kx, ky);
                    let weight_y = flipped_y.get(kx, ky);

                    let px = ix as i32 + kx as i32 - half_width;
                    let py = iy as i32 + ky as i32 - half_height;

                    if px < 0 || px >= image.width() as i32 ||
                        py < 0 || py >= image.height() as i32 {
                            continue;
                        }
                    let p = image.get(px as usize, py as usize);

                    convolved_x += weight_x * p;
                    convolved_y += weight_y * p;
                }
            }

            x_response.set(ix, iy, convolved_x);
            y_response.set(ix, iy, convolved_y);
        }
    }

    (x_response, y_response)
}

/// The 1-D profiles whose outer product is the DroG kernel of `drog::kernel`:
/// `derivative[i] * smoothing[j]` equals the `x` kernel weight at `(i, j)`.
pub fn profiles(size: usize, std_dev: f32) -> (Vec<f32>, Vec<f32>) {
    let std_dev_square = std_dev.powi(2);

    let mut derivative = vec![0.0; size];
    let mut smoothing = vec![0.0; size];

    for i in 0..size {
        let x_f = (i as i32 - size as i32 / 2) as f32;
        let x_square = x_f * x_f;

        let exp_coefficient = -x_square / (2.0 * std_dev_square);

        derivative[i] = -(x_f / std_dev_square) * f32::exp(exp_coefficient);
        smoothing[i] = f32::exp(exp_coefficient);
    }

    (derivative, smoothing)
}

/// 1-D convolution along `x` (each row), with the border handled like
/// `conv2d`: a tap outside the image contributes nothing.
fn conv1d_x(image: &Matrix<f32>, kernel: &[f32]) -> Matrix<f32> {
    let mut convolved_image = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

    let flipped_kernel: Vec<f32> = kernel.iter().rev().cloned().collect();

    let half_size = flipped_kernel.len() as i32 / 2;

    for ix in 0..image.width() {
        for iy in 0..image.height() {
            let mut convolved_value = 0.0f32;

            for (k, weight) in flipped_kernel.iter().enumerate() {
                let px = ix as i32 + k as i32 - half_size;

                if px < 0 || px >= image.width() as i32 {
                    continue;
                }

                convolved_value += weight * image.get(px as usize, iy);
            }

            convolved_image.set(ix, iy, convolved_value);
        }
    }

    convolved_image
}

/// 1-D convolution along `y` (each column), same border handling.
fn conv1d_y(image: &Matrix<f32>, kernel: &[f32]) -> Matrix<f32> {
    let mut convolved_image = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

    let flipped_kernel: Vec<f32> = kernel.iter().rev().cloned().collect();

    let half_size = flipped_kernel.len() as i32 / 2;

    for ix in 0..image.width() {
        for iy in 0..image.height() {
            let mut convolved_value = 0.0f32;

            for (k, weight) in flipped_kernel.iter().enumerate() {
                let py = iy as i32 + k as i32 - half_size;

                if py < 0 || py >= image.height() as i32 {
                    continue;
                }

                convolved_value += weight * image.get(ix, py as usize);
            }

            convolved_image.set(ix, iy, convolved_value);
        }
    }

    convolved_image
}

/// One separable response: a row pass with `row_kernel`, then a column
/// pass with `column_kernel`.
pub fn conv2d_separable(
    image: &Matrix<f32>,
    row_kernel: &[f32],
    column_kernel: &[f32],
) -> Matrix<f32> {
    conv1d_y(&conv1d_x(image, row_kernel), column_kernel)
}

/// The separable responses computed in two sweeps: one row pass that
/// builds both intermediates, then one column pass that builds both
/// responses.
pub fn conv2d_separable_fused(
    image: &Matrix<f32>,
    derivative: &[f32],
    smoothing: &[f32],
) -> (Matrix<f32>, Matrix<f32>) {
    // Row pass: a = rows convolved with the derivative profile,
    // b = rows convolved with the smoothing profile.
    let mut a = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());
    let mut b = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

    let flipped_derivative: Vec<f32> = derivative.iter().rev().cloned().collect();
    let flipped_smoothing: Vec<f32> = smoothing.iter().rev().cloned().collect();

    let half_size = flipped_derivative.len() as i32 / 2;

    for ix in 0..image.width() {
        for iy in 0..image.height() {
            let mut convolved_a = 0.0f32;
            let mut convolved_b = 0.0f32;

            for (k, weight_a) in flipped_derivative.iter().enumerate() {
                let weight_b = flipped_smoothing[k];

                let px = ix as i32 + k as i32 - half_size;

                if px < 0 || px >= image.width() as i32 {
                    continue;
                }

                let p = image.get(px as usize, iy);

                convolved_a += weight_a * p;
                convolved_b += weight_b * p;
            }

            a.set(ix, iy, convolved_a);
            b.set(ix, iy, convolved_b);
        }
    }

    // Column pass: x response = columns of a convolved with the
    // smoothing profile, y response = columns of b convolved with the
    // derivative profile.
    let mut x_response = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());
    let mut y_response = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

    for ix in 0..image.width() {
        for iy in 0..image.height() {
            let mut convolved_x = 0.0f32;
            let mut convolved_y = 0.0f32;

            for (k, weight_x) in flipped_smoothing.iter().enumerate() {
                let weight_y = flipped_derivative[k];

                let py = iy as i32 + k as i32 - half_size;

                if py < 0 || py >= image.height() as i32 {
                    continue;
                }

                let p_a = a.get(ix, py as usize);
                let p_b = b.get(ix, py as usize);

                convolved_x += weight_x * p_a;
                convolved_y += weight_y * p_b;
            }

            x_response.set(ix, iy, convolved_x);
            y_response.set(ix, iy, convolved_y);
        }
    }

    (x_response, y_response)
}
