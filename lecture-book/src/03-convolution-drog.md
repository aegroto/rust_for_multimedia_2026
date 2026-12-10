# Implementing the Derivative of Gaussian (DroG) through convolution 

The **derivative of Gaussian** (DroG) filter applies gaussian smoothing to the image while it takes the derivative.
Doing so, small variations are suppressed, which is a desirable property for edge detection.

For a Gaussian with standard deviation \\(\\sigma\\),

\\[
g(x,y)=e^{-(x^2+y^2)/(2\\sigma^2)},\\qquad
k_x=-\\frac{x}{\\sigma^2}\\,g(x,y),\\qquad
k_y=-\\frac{y}{\\sigma^2}\\,g(x,y).
\\]

Note that the two kernels are separable: \\(k_x\\) takes the derivative along \\(x\\) and smooths along \\(y\\); \\(k_y\\) does the opposite.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

[`kernel` in `src/drog.rs`][drog] builds both kernels (L3–24).
[`sobel`][sobel] in `src/sobel.rs` implements a simpler gradient estimation filter: it uses the three-tap central differences `[−1, 0, 1]` without smoothing.

[drog]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/drog.rs#L3-L24
[sobel]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/sobel.rs#L17-L38

</details>

## `conv2d`: a straightforward convolution implementation

`conv2d` is function that implements direct convolution: each output pixel sums the kernel 
weights against the pixels under the kernel. For a \\(K \times K\\)
kernel on a \\(W \times H\\) image that is \\(K^2\\) multiply–adds per
pixel. The Canny example calls the function twice, once per
direction. 

```rust
pub fn conv2d(image: &Matrix<f32>, kernel: &Matrix<f32>) -> Matrix<f32>{
    let mut convolved_image = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

    let flipped_kernel = kernel.flipped();

    let half_width = flipped_kernel.width() as i32 / 2;
    let half_height = flipped_kernel.height() as i32 / 2;

    for ix in 0..image.width() {
        for iy in 0..image.height() {
            let mut convolved_value = 0.0f32;

            for kx in 0..flipped_kernel.width() {
                for ky in 0..flipped_kernel.height() {
                    let k = flipped_kernel.get(kx, ky);

                    let px = ix as i32 + kx as i32 - half_width;
                    let py = iy as i32 + ky as i32 - half_height;

                    if px < 0 || px >= image.width() as i32 ||
                        py < 0 || py >= image.height() as i32 {
                            continue;
                        }
                    let p = image.get(px as usize, py as usize);

                    convolved_value += k * p;
                }
            }

            convolved_image.set(ix, iy, convolved_value);
        }
    }

    convolved_image
```

Everything that does not depend on the pixel position is
done once, before the loops: the kernel is flipped once per call and the half sizes are computed
once: the flip touches \\(K^2 = 49\\) elements, negligible next to the
\\(W \times H\\) pixel loop, and the body of the inner loops is two
integer additions for the position, the border check, a kernel read,
a pixel read, and one multiply–add.

However, as said before, the kernels are separable, but `conv2d` does not exploit it.
On the 960 × 1280 test image, the two direct convolutions perform
about 120 million multiply–adds; two 1-D passes would perform about 34
million.

The direct version keeps one loop nest that works for any kernel and
needs no intermediate matrix between the passes, so the code stays
simple at the price of arithmetic.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

In [`conv2d` in `src/conv.rs` L3–36][conv-cost] the output is allocated
on L4, the kernel is flipped on L6, and the half sizes are computed on
L8–9; [`main` in `examples/canny.rs` L38–41][canny-conv] builds both
kernels and calls `conv2d` once per direction.

[conv-cost]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/conv.rs#L3-L36
[canny-conv]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/examples/canny.rs#L38-L41

</details>

## DroG through `conv2d` in the pipeline

The Canny example ties the two parts together. `drog::kernel` builds the
pair of kernels, the tuple is unpacked and `conv2d` applies each kernel
to the normalized image:

```rust
let (x_drog_kernel, y_drog_kernel) = drog::kernel(7, 1.0);
let x_drog_response = conv2d(&normalized_image, &x_drog_kernel);
let y_drog_response = conv2d(&normalized_image, &y_drog_kernel);
```

Each call returns a `Matrix<f32>` of the same size as the input: the
response of one kernel at every pixel. The two responses are the
components of the gradient vector.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

The snippet is in `main`, [`examples/canny.rs` L37–41][canny-drog]. The
normalized image is built on L34–35; the two responses are saved on
L43–44 and turned into edges by `drog_response_to_edge`, L63–74.

[canny-drog]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/examples/canny.rs#L37-L41

</details>

## Exploiting the kernel's separability

As stated in the introduction, the two DroG kernels are separable.
Applying two 1-D kernels separately may enhance performance as it requires less multiplications per pixel, so it's worth a shot to benchmark some variants of the same method:

The variants are `two_calls`, the baseline pipeline's version with one
direct `conv2d` call per kernel, and `separable`, that computes each response as a horizontal plus a vertical 1-D
pass over the profiles of the separable kernels. 
The `fused` versions have one loop over the image that applies both kernels, so each input pixel is read only once instead of twice.

The benchmark runs with `cargo bench` (relying on the *criterion* crate) on the 960 × 1280
test image with `kernel(7, 1.0)`, and reports the median of ten
samples:

| Version | Multiply–adds per pixel | Time | Speedup |
|---|---:|---:|---:|
| `two_calls` (baseline) | 98 | 143.1 ms | — |
| `fused` | 98 | 128.2 ms | 1.1× |
| `separable` | 28 | 35.9 ms | 4.0× |
| `separable_fused` | 28 | 32.3 ms | 4.4× |

Fusion saves about a tenth of the time with the arithmetic unchanged:
its gain is bandwidth, the input read once instead of twice.
Separability reduces the arithmetic to \\(28/98 = 2/7\\) of the direct
version and the clock confirms it: \\(3.5\times\\) fewer multiply–adds
become a \\(4.0\times\\) shorter run.

The measurement tips the balance: the next section documents the
switch to `separable_fused` and the regression tests that keep the
responses identical.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

The `separable_fused` variants is in [`src/conv/variants.rs`][variants] along other variants.

`src/conv/tests.rs` checks each variant against `conv2d` on a random
image, borders included: the fused version accumulates in the same
order and matches to within \\(10^{-6}\\), the separable ones reorder
the sum and match to within \\(10^{-4}\\).

`benches/conv.rs` drives the four measurements.

[conv-bench]: https://github.com/aegroto/rust_for_multimedia_2026/blob/master/src/conv.rs#L3-L36
[variants]: https://github.com/aegroto/rust_for_multimedia_2026/blob/master/src/conv/variants.rs#L149
</details>

## Switching the main code path to `separable_fused`

The sections above described the pipeline as it was: two direct
`conv2d` calls, kept simple, and then measured. The measurement
decides. `separable_fused` computes the same responses in less than a
quarter of the time, \\(4.4\times\\) on the benchmark image, so the
Canny example now calls it instead of `conv2d`:

```rust
println!("Applying DroG...");
let (derivative, smoothing) = variants::profiles(7, 1.0);

let (x_drog_response, y_drog_response) =
    variants::conv2d_separable_fused(&normalized_image, &derivative, &smoothing);
```

`drog::kernel` built two \\(7\times7\\) matrices, each the outer
product of a derivative and a smoothing profile. The pipeline now
builds the two 7-tap profiles directly — `variants::profiles(7, 1.0)`
returns them as a pair of `Vec<f32>` — and the 1-D passes apply the
outer product implicitly.

The single call computes both responses. The price is two `f32` planes alive during the call;
just under 10 MB on the 960 × 1280 image, memory the direct version never allocated.
However, the time speedup is worth the extra memory in practical use cases.

The border rule is unchanged, so the outputs match pixel by pixel,
and the regression tests guarantee it: they run the old pipeline
(`drog::kernel` plus two `conv2d` calls) and the new one (`profiles`
plus `conv2d_separable_fused`) on the same random image, borders
included, across several kernel sizes and deviations.

A regression test verifies at the source that
`derivative[i] * smoothing[j]` equals `x_kernel.get(i, j)` — and
the symmetric product `y_kernel` — to within \\(10^{-6}\\), a difference 
small enough to ensure no visible variations in the output.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

The switch is in `main` in `examples/canny.rs`: the imports of
`conv::conv2d` and `drog` became `conv::variants`, and the two
`conv2d` calls became the `profiles` + `conv2d_separable_fused` pair
shown above, while the responses still feed `drog_response_to_edge`
unchanged.

The regression tests are in `src/conv/tests.rs`:
`profiles_outer_product_matches_drog_kernel` pins the profiles to
`drog::kernel`, and `separable_fused_pipeline_matches_two_calls`
compares the old and the new pipeline across several sizes and
deviations, on top of `separable_fused_matches_two_calls` from the
previous section.
</details>

Next: [The gradient: `Edge` and non-maximum suppression](04-edge-nonmax.md).
