# The Canny pipeline in Rust

Canny's edge detector has five steps:

1. Smooth the image and compute the **gradient** at every pixel: a direction
   and a magnitude.
2. **Non-maximum suppression:** keep only the pixels that are local maxima of
   the magnitude along the gradient direction.
3. **Double threshold:** label each kept pixel as strong, weak, or neither.
4. **Hysteresis:** keep a weak pixel only when it is connected to a strong
   one.

In this repository each step is a function in its own module, and
`examples/canny.rs` calls them in order. Every stage takes one or two
matrices and returns a new one, so the pipeline is also a chain of types.

```text
 myownlena.png (RGB)
      |
      | average of the three channels                  examples/canny.rs
      v
 Matrix<u8>                    grayscale image
      |
      | normalize_image_matrix   (divide by 255)      helpers/mod.rs
      v
 Matrix<f32>                   values in [0, 1]
      |
      | conv2d with the two DroG kernels (7x7, sigma 1) drog.rs, conv.rs
      v
 (Matrix<f32>, Matrix<f32>)    x response, y response
      |
      | Edge::new for every pixel                     edge.rs
      v
 Matrix<Edge>                  gradient direction and magnitude
      |
      | perform_nonmax_suppression                   nonmax_suppression.rs
      v
 Matrix<Edge>                  ridges one pixel wide
      |
      | perform_hysteresis_thresholding (0.2, 0.35)  hysteresis_thresholding.rs
      v
 Matrix<ThresholdedEdge>       STRONG, WEAK or NULL
      |
      | perform_edge_linking                        edge_linking.rs
      v
 Matrix<ThresholdedEdge>       final edges
```

The element type tells where a pixel is in the pipeline. A `Matrix<Edge>`
holds a gradient, a `Matrix<ThresholdedEdge>` holds the result of the two
thresholds, and no stage accepts the wrong one.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- The `main` function of `examples/canny.rs` (L15–61) lists the five stages
  in the order above, with one `save_*` call after each of them.
- [`src/lib.rs` L4–L12][lib] declares one public module per stage.

[lib]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/lib.rs#L4-L12

</details>

## The output of each stage

The figures below follow `assets/myownlena.png` (960 × 1280 pixels)
through the pipeline. Every figure shows the same 300 × 400 crop of the
cat's face, framed so that both eyes stay in view, and every image is one
that `examples/canny.rs` saves in `output/` right after computing a stage.

The detector looks for changes of intensity, not of color, so the example
averages the three RGB channels into one value per pixel. The convolution
computes its sums in floating point, so `normalize_image_matrix` divides by
255 and gives a `Matrix<f32>` with values in [0, 1]. Converting that matrix
back to an image changes nothing.

<figure>
    <img src="assets/crop-grayscale.png"
         alt="The crop after averaging the three RGB channels." />
    <figcaption>Grayscale</figcaption>
</figure>

A raw derivative would amplify the noise of the image, so the detector
smooths before differentiating. A DroG kernel does both in one convolution:
it is the derivative of a Gaussian, so convolving with it smooths the image
and measures the change of intensity along one axis at the same time. The
x kernel measures horizontal change and responds to vertical edges; the y
kernel does the opposite. Each response is bright on one side of an edge
and black on the other, because the saturating cast in
`denormalize_image_matrix` maps negative values to 0.

<figure>
    <img src="assets/crop-drog-x.png"
         alt="The crop after the x DroG kernel. Negative values appear black." /><img src="assets/crop-drog-y.png"
         alt="The crop after the y DroG kernel. Negative values appear black." />
    <figcaption>DroG responses (x left, y right)</figcaption>
</figure>

`Edge::new` combines the two responses into one vector per pixel: the
normalized direction points across the edge toward the brighter side, and
the magnitude, computed with `f32::hypot`, says how sharp the change is.
The figure shows the magnitude.

<figure>
    <img src="assets/crop-magnitude.png"
         alt="The gradient magnitude of the crop." />
    <figcaption>Gradient magnitude</figcaption>
</figure>

Smoothing widens every edge into a ridge several pixels wide, so the
magnitude alone cannot say where the edge is. The gradient is perpendicular
to the edge, so along the gradient direction the edge is the crest of the
ridge. Non-maximum suppression keeps only that crest: a pixel survives when
no pixel along the gradient direction, up to a distance of 5, has a greater
magnitude. The bands collapse to ridges one pixel wide.

<figure>
    <img src="assets/crop-nonmax.png"
         alt="The gradient magnitude of the crop after non-maximum suppression." />
    <figcaption>Non-maximum suppression</figcaption>
</figure>

A single cutoff forces a compromise: set it high and the edges break into
fragments, set it low and noise survives. The double threshold splits the
difference: at least 0.35 is surely an edge (`STRONG`), below 0.2 is
discarded (`NULL`), and the band in between is kept as a candidate
(`WEAK`). In the figure strong pixels are white and weak pixels are gray.

<figure>
    <img src="assets/crop-thresholded.png"
         alt="The crop after the two thresholds. Strong pixels are white, weak pixels are gray." />
    <figcaption>Double threshold</figcaption>
</figure>

The last stage decides the candidates by their context. Edge linking
searches along the direction of the edge itself, perpendicular to the
gradient, for a `STRONG` pixel within a distance of 5. A candidate connected
to a strong one belongs to the same edge and is promoted, and so is a
`NULL` pixel, because the function never checks that a pixel is `WEAK`
first. Every pixel without a strong neighbour becomes `NULL`, and what
survives is the final result of the pipeline.

<figure>
    <img src="assets/crop-linked.png"
         alt="The final edges of the crop after edge linking." />
    <figcaption>Edge linking</figcaption>
</figure>

| Stage | Pixels |
|---|---:|
| Total | 1,228,800 |
| Non-zero after non-maximum suppression | 129,200 |
| `STRONG` after thresholding | 15,833 |
| `WEAK` after thresholding | 16,796 |
| `STRONG` after edge linking | 19,541 |

Non-maximum suppression removes about nine pixels out of ten. Edge linking
promotes 3,708 pixels to `STRONG`: 3,210 that were `WEAK` and 498 that were
`NULL`.

Next: [A generic `Matrix<T>`](02-matrix.md).
