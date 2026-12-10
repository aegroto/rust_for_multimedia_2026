# Convolution and the DroG kernel

A finite difference responds to noise as well as to edges. The
**derivative of Gaussian** (DroG) smooths the image with a Gaussian while
it takes the derivative, so small variations are suppressed.

For a Gaussian with standard deviation \\(\\sigma\\),

\\[
g(x,y)=e^{-(x^2+y^2)/(2\\sigma^2)},\\qquad
k_x=-\\frac{x}{\\sigma^2}\\,g(x,y),\\qquad
k_y=-\\frac{y}{\\sigma^2}\\,g(x,y).
\\]

The two kernels are separable. \\(k_x\\) takes the derivative along \\(x\\)
and smooths along \\(y\\); \\(k_y\\) does the opposite.

```rust
let exp_coefficient = -(x_square + y_square) / (2.0 * std_dev_square);

x_kernel.set(x, y, -(x_f / std_dev_square) * f32::exp(exp_coefficient));
y_kernel.set(x, y, -(y_f / std_dev_square) * f32::exp(exp_coefficient));
```

The coordinates are centered before use, so `x_f` and `y_f` range from
`-(size / 2)` to `size / 2`. They are computed as `i32` and then converted
to `f32`, because they can be negative. The function returns a tuple,
`(Matrix<f32>, Matrix<f32>)`, with one kernel per direction.

For `kernel(7, 1.0)`, which the Canny example uses, the middle row of
`x_kernel` is:

| x | -3 | -2 | -1 | 0 | 1 | 2 | 3 |
|---|---:|---:|---:|---:|---:|---:|---:|
| `x_kernel` | 0.033 | 0.271 | 0.607 | 0 | -0.607 | -0.271 | -0.033 |

The weights change sign at the center, like the `-1, 0, 1` of a central
difference.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`kernel` in `src/drog.rs`][drog] builds both kernels (L3–24). The
  coordinates are centered on L11–12 and the weights are set on L19–20.
- [`sobel`][sobel] in `src/sobel.rs` is the earlier gradient in this
  repository. It uses the three-tap central differences
  `[−1, 0, 1]` without smoothing, and returns a `Matrix<u8>`.

[drog]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/drog.rs#L3-L24
[sobel]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/sobel.rs#L17-L38

</details>

## `conv2d`: signed positions

`conv2d` computes the sum of the kernel weights times the pixels around
each position. For a kernel position `kx`, it reads the pixel at
`ix + kx - half_width`, which can fall outside the image:

```rust
let px = ix as i32 + kx as i32 - half_width;
let py = iy as i32 + ky as i32 - half_height;

if px < 0 || px >= image.width() as i32 ||
   py < 0 || py >= image.height() as i32 {
    continue;
}
let p = image.get(px as usize, py as usize);
```

- **Two integer types.** Image sizes and indices are `usize`, which cannot
  be negative. The positions are computed as `i32`, checked, and converted
  back to `usize` only after the check. A subtracted offset that went below
  zero on a `usize` would wrap around to a huge value.
- **Explicit conversions.** `as` marks every change of type, so the places
  where a negative value is possible are visible in the code.
- **A branch for the border.** A kernel position outside the image
  contributes nothing.

`conv2d` calls `kernel.flipped()` before the loop (L6). With the flipped
kernel, the operation is a convolution in the mathematical sense. Since the
DroG kernels change sign at the center, the flip decides the sign of the
response: a bright-to-dark step along `x` gives an `x` response of about
`-2.28` with the flip and `+2.28` without it. The gradient magnitude is the
same in both cases.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

[`conv2d` in `src/conv.rs` L3–36][conv]. The kernel is flipped on L6, the
half sizes are computed on L8–9, and the positions are checked on L19–26.

[conv]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/conv.rs#L3-L36

</details>

## Saving a response as an image

The responses on the test image range from `-2.23` to `2.16`. To save them
as a grayscale image, `denormalize` computes `f32::round(v * 255.0) as u8`.

A float-to-integer `as` cast in Rust saturates: a negative value becomes 0
and a value above 255 becomes 255. As a result, the saved image shows only
the positive responses. In the figure, each contour is bright on one side
of the edge and black on the other.

![The x response (left) and the y response (right) of the DroG kernels on
the test image, saved as grayscale images. Negative responses appear
black.](assets/drog-responses.png)

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`denormalize` in `src/helpers/mod.rs` L15–17][denormalize].
- `save_normalized_image` in `examples/canny.rs` L81–90 calls it.

[denormalize]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/helpers/mod.rs#L15-L17

</details>

Next: [The gradient: `Edge` and non-maximum suppression](04-edge-nonmax.md).
