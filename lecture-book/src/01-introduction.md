# Canny edge detection: a practical image processing tool implemented in Rust

An edge is a place where the intensity of an image changes abruptly: the
outline of the cat, the rim of an eye, the seam of a fold. Canny's edge
detector, published by John Canny in 1986, turns a picture into the
drawing of those places.

It is still the point of reference of edge detection because it makes
its quality criteria explicit: mark every real edge and nothing else,
mark it exactly once, and mark it where the intensity actually changes.

The sections below shows the visual effect of the Canny's pipeline steps on the sample image `assets/myownlena.png`.

Every figure shows the same 300 × 400 crop of the cat's face, framed so
that both eyes stay in view. Every image is one that `examples/canny.rs`
saves in `output/` right after computing a stage, except two panels of
the last figure, which come from runs with other thresholds.

## 0. Pre-processing

For a matter of simplicity, we will perform edge detection on a single channel.
Therefore, we will transform the original RGB image to grayscale.

The three RGB channels are averaged into one intensity value per pixel,
and `normalize_image_matrix` divides by 255 to give a `Matrix<f32>` with
values in [0, 1].

<figure>
    <img src="assets/crop-grayscale.png"
         alt="The crop after averaging the three RGB channels." />
    <figcaption>Grayscale version of the sample image</figcaption>
</figure>

## 1. Smoothing

A raw derivative filter (e.g. Sobel) may amplify the noise that every natural image carries,
so the detector smooths the intensity with a Gaussian before
differentiating. For Canny's detection, it is canonical to fuse the two operations in a
single **Derivative of Gaussian** (DroG) kernel. 
This kernel smooths the image and measures its change of intensity along one axis in
a single convolution.

The x kernel measures horizontal change and responds to vertical
edges; the y kernel does the opposite. The broad,
clean bands, instead of specks of noise, are the effect of the
smoothing.

<figure>
    <img src="assets/crop-drog-x.png"
         alt="The crop after the x DroG kernel. Negative values appear black." /><img src="assets/crop-drog-y.png"
         alt="The crop after the y DroG kernel. Negative values appear black." />
    <figcaption>DroG responses (x left, y right)</figcaption>
</figure>

## 2. Compute the gradient

The two responses are the change of intensity along each axis; the
gradient combines them into one vector per pixel. The two values are wrapped in an `Edge` data structure
that normalizes direction points across the edge toward the brighter
side, and the magnitude, computed with `f32::hypot`, says how sharp the
change is.

<figure>
    <img src="assets/crop-magnitude.png"
         alt="The gradient magnitude of the crop." />
    <figcaption>Gradient magnitude</figcaption>
</figure>

## 3. Non-maximum suppression

The magnitude output is noisy, as multiple neighbouring pixels may have similar intensities.
This may cause the shape of each edge to be irregular and thick, while we expect edges to be thin.
For this reason, a process called non-maximum suppression is applied.
Each pixel is grouped with its neighbours in its gradient direction and only the highest 
highest intensity is kept, the remaining are zeroed.

A pixel survives when no pixel along that direction, up to a distance
of 5, has a greater magnitude. The bands collapse to ridges one pixel
wide.

<figure>
    <img src="assets/crop-nonmax.png"
         alt="The gradient magnitude of the crop after non-maximum suppression." />
    <figcaption>Non-maximum suppression</figcaption>
</figure>

## 4. Double threshold

At this point, the magnitude values should be cast to a set of discrete flags 
that express where a pixel is part of an edge or not.
In Canny's, a double threshold is used, subdividing pixels in `STRONG` (highest intensities), 
`WEAK` (mid intensities, still valuable candidates) and `NONE` (lowest or zero intensities, excluded from the edge search).

<figure>
    <img src="assets/crop-thresholded.png"
         alt="The crop after the two thresholds. Strong pixels are white, weak pixels are gray." />
    <figcaption>Double threshold results. Strong pixels are white, weak pixels are gray.</figcaption>
</figure>

## 5. Hysteresis and edge linking

In this last step, the pixel category is binarized based on their context: 
a `WEAK` pixel is kept only when it is connected to a `STRONG` one, 
such that isolated noise does not participate in forming the edges.

Then, edge linking searches along the direction of the edge itself,
perpendicular to the gradient, for each `STRONG` pixel within a distance
of 5.

Every pixel without a strong neighbour becomes `NULL`, and what
survives is the final edge map.

<figure>
    <img src="assets/thresholds.png"
         alt="The final edges of the crop for three pairs of thresholds. Lower thresholds keep more edges." />
    <figcaption>Edge linking with low / high thresholds of 0.2 / 0.35
    (left), 0.1 / 0.2 (centre) and 0.06 / 0.12 (right), the values the
    example uses</figcaption>
</figure>

The thresholds decide how much of the drawing survives. With the
example's values, the whole 960 × 1280 image keeps the following
pixels:

| Stage | Pixels |
|---|---:|
| Total | 1,228,800 |
| Non-zero after non-maximum suppression | 129,200 |
| `STRONG` after thresholding | 50,391 |
| `WEAK` after thresholding | 33,393 |
| `STRONG` after edge linking | 56,530 |

Non-maximum suppression removes about nine pixels out of ten. Edge
linking promotes 6,139 pixels to `STRONG`: 5,735 that were `WEAK` and
404 that were `NULL`.

The three pairs of thresholds give these final counts:

| Low / high threshold | Pixels after edge linking |
|---|---:|
| 0.2 / 0.35 | 19,541 |
| 0.1 / 0.2 | 37,863 |
| 0.06 / 0.12 | 56,530 |

Only the high threshold changes the final image. Edge linking keeps
every pixel next to a `STRONG` one, including one that the low
threshold had set to `NULL`.

## Implementation overview

In this repository each step is a function in its own module, and
`examples/canny.rs` calls them in order. Every stage takes one or two
matrices and returns a new one, so the pipeline is also a chain of
types.

<figure>
    <img src="assets/pipeline-types.svg"
         alt="The Canny pipeline as a vertical chain of highlighted function calls, from averaging the three RGB channels through normalize_image_matrix, conv2d with the two DroG kernels, Edge::new, perform_nonmax_suppression, perform_hysteresis_thresholding and perform_edge_linking. Between two calls, in plain text, stands the matrix type produced by the call above: Matrix&lt;u8&gt;, Matrix&lt;f32&gt;, the pair of DroG responses, Matrix&lt;Edge&gt; and Matrix&lt;ThresholdedEdge&gt;." />
    <figcaption>The pipeline as a chain of calls: every pill is one call in
    <code>examples/canny.rs</code>, and the type on the spine below it is the
    matrix it returns.</figcaption>
</figure>

The element type tells where a pixel is in the pipeline. A `Matrix<Edge>`
holds a gradient, a `Matrix<ThresholdedEdge>` holds the result of the two
thresholds, and no stage accepts the wrong one.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

The `main` function of [`examples/canny.rs` L15–61][canny] lists the five
stages in the order above, with one `save_*` call after each of them, and
[`src/lib.rs` L4–L12][lib] declares one public module per stage.

[canny]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/examples/canny.rs#L15-L61
[lib]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/lib.rs#L4-L12

</details>

Next: [Custom data structures](02-matrix.md).
