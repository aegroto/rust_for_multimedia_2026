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

The coordinates are centered before use. The size is assumed to be odd,
so `x_f` and `y_f` range from `-(size / 2)` to `size / 2`. They are
computed as `i32` and then converted to `f32`, because they can be
negative. The function returns a tuple,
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

## `conv2d`: keeping the direct convolution cheap

`conv2d` is a direct convolution: each output pixel sums the kernel
weights against the pixels under the kernel. For a \\(K \times K\\)
kernel on a \\(W \times H\\) image that is \\(K^2\\) multiply–adds per
pixel, and the Canny example calls the function twice, once per
direction. Everything that does not depend on the pixel position is
done once, before the loops:

```rust
let mut convolved_image = Matrix::new(vec![0f32; image.values().len()], image.width(), image.height());

let flipped_kernel = kernel.flipped();

let half_width = flipped_kernel.width() as i32 / 2;
let half_height = flipped_kernel.height() as i32 / 2;
```

- **Work hoisted out of the loops.** The kernel is flipped once per
  call and the half sizes are computed once. The flip itself touches
  \\(K^2 = 49\\) elements, negligible next to the \\(W \times H\\) pixel
  loop. The body of the inner loops is two integer additions for the
  position, the border check, a kernel read, a pixel read, and one
  multiply–add.
- **One allocation.** The output is a single `Vec` allocated at full
  size before the loops, and `Matrix::new` receives it by value, so
  nothing is copied on the way in. Each pixel is accumulated in a
  local `convolved_value` and written once; no allocation happens
  inside the loops.
- **No copy of the input.** The image is borrowed as
  `&Matrix<f32>`, and the border is handled inside the loop by
  skipping positions that fall outside (next section), so the function
  never materializes a padded copy of the image. Its extra memory is
  exactly one output matrix.
- **`f32` throughout.** A single-precision float is half the size of
  an `f64`, so the image, the kernels and the responses take half the
  memory and half the bandwidth to read. For pixels normalized to
  \\([0, 1]\\) the precision is more than enough.
- **No dynamic dispatch.** `Matrix<T>` is generic with a `Copy` bound,
  so `get` and `set` are compiled for `Matrix<f32>` into plain
  indexing, with no vtable on the way (see
  [the previous chapter](02-matrix.md)).

The kernels are separable, and `conv2d` does not exploit it. \\(k_x\\)
is a derivative along \\(x\\) times a smoothing profile along \\(y\\),
so each response could be computed with a horizontal pass followed by
a vertical pass: \\(2K\\) multiply–adds per pixel instead of \\(K^2\\),
\\(3.5\\times\\) fewer for \\(K = 7\\). On the 960 × 1280 test image,
the two direct convolutions perform about 120 million multiply–adds;
two 1-D passes would perform about 34 million. The direct version
keeps one loop nest that works for any kernel and needs no
intermediate matrix between the passes, so the code stays simple at
the price of arithmetic that the CPU performs quickly.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`conv2d` in `src/conv.rs` L3–36][conv-cost]. The output is
  allocated on L4, the kernel is flipped on L6, and the half sizes are
  computed on L8–9.
- [`main` in `examples/canny.rs` L38–41][canny-conv] builds both
  kernels and calls `conv2d` once per direction.

[conv-cost]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/conv.rs#L3-L36
[canny-conv]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/examples/canny.rs#L38-L41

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
  zero on a `usize` would panic when overflow checks are enabled (the
  default in debug builds) and wrap around to a huge value when they are
  disabled.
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

## DroG through `conv2d` in the pipeline

The Canny example ties the two parts together. `drog::kernel` builds the
pair of kernels, the tuple is unpacked with a pattern (see
[the previous chapter](02-matrix.md)), and `conv2d` applies each kernel
to the normalized image:

```rust
println!("Applying DroG...");
let (x_drog_kernel, y_drog_kernel) = drog::kernel(7, 1.0);

let x_drog_response = conv2d(&normalized_image, &x_drog_kernel);
let y_drog_response = conv2d(&normalized_image, &y_drog_kernel);
```

Each call returns a `Matrix<f32>` of the same size as the input: the
response of one kernel at every pixel. The two responses are the
components of the gradient vector, and the next chapter combines them
into a `Matrix<Edge>`.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

The snippet is in `main`, [`examples/canny.rs` L37–41][canny-drog]. The
normalized image is built on L34–35; the two responses are saved on
L43–44 and turned into edges by `drog_response_to_edge`, L63–74.

[canny-drog]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/examples/canny.rs#L37-L41

</details>

## The four versions, measured

The repository benchmarks the two direct `conv2d` calls against three
alternative implementations that produce the same responses. All of
them handle the border like `conv2d` — a position outside the image
contributes nothing — so the outputs match pixel by pixel:

- `two_calls` — the pipeline's version, one direct `conv2d` call per
  kernel;
- `fused` — one loop over the image that applies both kernels, so each
  input pixel is read once instead of twice;
- `separable` — each response as a horizontal plus a vertical 1-D pass
  over the profiles of the separable kernels;
- `separable_fused` — the four 1-D passes shared between the two
  responses: one row sweep builds both intermediates, one column sweep
  builds both responses.

The benchmark runs with `cargo bench` (criterion) on the 960 × 1280
test image with `kernel(7, 1.0)`, and reports the median of ten
samples:

| Version | Multiply–adds per pixel | Time | Speedup |
|---|---:|---:|---:|
| `two_calls` (baseline) | 98 | 143.1 ms | — |
| `fused` | 98 | 128.2 ms | 1.1× |
| `separable` | 28 | 35.9 ms | 4.0× |
| `separable_fused` | 28 | 32.3 ms | 4.4× |

The absolute times depend on the machine; the ratios are the point.
Fusion saves about a tenth of the time with the arithmetic unchanged:
its gain is bandwidth, the input read once instead of twice.
Separability reduces the arithmetic to \\(28/98 = 2/7\\) of the direct
version and the clock confirms it: \\(3.5\times\\) fewer multiply–adds
become a \\(4.0\times\\) shorter run. Until these numbers existed, the
direct version stayed in the pipeline for the reasons of the previous
section: one loop nest that works for any kernel, no intermediate
matrices, and a convolution that was still a small fraction of the
whole pipeline. The measurement tips the balance: the next section
documents the switch to `separable_fused` and the regression tests
that keep the responses identical.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- The three variants are in `src/conv/variants.rs`, a public module of
  [`conv2d` in `src/conv.rs` L3–36][conv-bench]:
  `conv2d_fused`, `profiles`, `conv2d_separable` and
  `conv2d_separable_fused`.
- `src/conv/tests.rs` checks each variant against `conv2d` on a random
  image, borders included: the fused version accumulates in the same
  order and matches to within \\(10^{-6}\\), the separable ones reorder
  the sum and match to within \\(10^{-4}\\).
- `benches/conv.rs` drives the four measurements through criterion,
  declared with `harness = false` in `Cargo.toml`.

The variants, the tests and the benchmark were added after commit
90b47fe, so they have no pinned links.

[conv-bench]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/conv.rs#L3-L36

</details>

## The pipeline switches to `separable_fused`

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

- **Profiles instead of kernels.** `drog::kernel` built two
  \\(7\times7\\) matrices, each the outer product of a derivative and
  a smoothing profile. The pipeline now builds the two 7-tap profiles
  directly — `variants::profiles(7, 1.0)` returns them as a pair of
  `Vec<f32>` — and the 1-D passes apply the outer product implicitly.
  The substitution is checked at the source: a regression test
  verifies that `derivative[i] * smoothing[j]` equals
  `x_kernel.get(i, j)` — and the symmetric product `y_kernel` — to
  within \\(10^{-6}\\), for several sizes and deviations.
- **One call, both responses.** The row sweep convolves every row
  with both profiles and builds the intermediates `a` and `b`; the
  column sweep convolves the columns of `a` with the smoothing
  profile and the columns of `b` with the derivative profile. Each
  input pixel is read once, and the 28 multiply–adds per pixel are
  shared between the two directions instead of paid twice.
- **The price.** The intermediates are two `f32` planes alive during
  the call — just under 10 MB on the 960 × 1280 image — memory the
  direct version never allocated. And the loop is specific to
  separable kernels: `conv2d` stays in the library — `sobel` still
  uses it — for any kernel that does not factor.
- **Identical responses, guaranteed by tests.** The border rule is
  unchanged, so the outputs match pixel by pixel. The regression
  tests run the old pipeline (`drog::kernel` plus two `conv2d`
  calls) and the new one (`profiles` plus `conv2d_separable_fused`)
  on the same random image, borders included, across several kernel
  sizes and deviations: the separable passes reorder the sum, so the
  match is to within \\(10^{-4}\\) — a difference no downstream stage
  can see.

Run the example before and after the switch and the outputs agree:
the final edge images — suppressed, thresholded, linked — are
identical pixel by pixel, and the intermediate response images differ
only where a reordered sum lands on a quantization boundary of the
`u8` PNG save: a handful of pixels out of 1.2 million, each by one
gray level. `drog_response_to_edge` and everything after it receive
the same values as before.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- The switch is in `main` in `examples/canny.rs`: the imports of
  `conv::conv2d` and `drog` became `conv::variants`, and the two
  `conv2d` calls became the `profiles` + `conv2d_separable_fused`
  pair shown above. The responses still feed `drog_response_to_edge`
  unchanged.
- The regression tests are in `src/conv/tests.rs`:
  `profiles_outer_product_matches_drog_kernel` pins the profiles to
  `drog::kernel`, and `separable_fused_pipeline_matches_two_calls`
  compares the old and the new pipeline across several sizes and
  deviations, on top of `separable_fused_matches_two_calls` from the
  previous section.

The switch and the new tests were added after commit c63bdf8, so they
have no pinned links.

</details>

Next: [The gradient: `Edge` and non-maximum suppression](04-edge-nonmax.md).
