# The Canny pipeline in Rust

An edge is a place where the intensity of an image changes abruptly: the
outline of the cat, the rim of an eye, the seam of a fold. Canny's edge
detector, published by John Canny in 1986, turns a picture into the
drawing of those places.

It is still the point of reference of edge detection because it makes
its quality criteria explicit: mark every real edge and nothing else,
mark it exactly once, and mark it where the intensity actually changes.

The sections below follow `assets/myownlena.png` (960 × 1280 pixels)
through the pipeline. Step 0 prepares the input, and the five steps after
it are the algorithm proper.

Every figure shows the same 300 × 400 crop of the cat's face, framed so
that both eyes stay in view, and every image is one that
`examples/canny.rs` saves in `output/` right after computing a stage.

## 0. Pre-processing

Canny's detector measures changes of intensity, not of color, and its
convolutions compute their sums in floating point. The example
therefore starts with a step that is not specific to Canny: any algorithm
that works on intensity needs the same one.

The three RGB channels are averaged into one intensity value per pixel,
and `normalize_image_matrix` divides by 255 to give a `Matrix<f32>` with
values in [0, 1]. Converting that matrix back to an image changes
nothing: this is the starting point that the five Canny steps receive.

<figure>
    <img src="assets/crop-grayscale.png"
         alt="The crop after averaging the three RGB channels." />
    <figcaption>Grayscale</figcaption>
</figure>

## 1. Smooth the image

A raw derivative would amplify the noise that every real image carries,
so the detector smooths the intensity with a Gaussian before
differentiating. In this example the two operations are fused: a
**derivative of Gaussian** (DroG) kernel, the derivative of that Gaussian,
smooths the image and measures its change of intensity along one axis in
a single convolution.

The x kernel measures horizontal change and responds to vertical
edges; the y kernel does the opposite. Each response below is bright on
one side of an edge and black on the other, because the saturating cast
in `denormalize_image_matrix` maps negative values to 0; the broad,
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
gradient combines them into one vector per pixel. `Edge::new` does it:
the normalized direction points across the edge toward the brighter
side, and the magnitude, computed with `f32::hypot`, says how sharp the
change is. The figure below shows the magnitude.

<figure>
    <img src="assets/crop-magnitude.png"
         alt="The gradient magnitude of the crop." />
    <figcaption>Gradient magnitude</figcaption>
</figure>

## 3. Non-maximum suppression

The magnitude alone cannot say where the edge is: the smoothing has
widened every edge into a ridge several pixels wide. The gradient is
perpendicular to the edge, so along the gradient direction the edge is
the crest of the ridge, and non-maximum suppression keeps only that
crest.

A pixel survives when no pixel along that direction, up to a distance
of 5, has a greater magnitude. The bands collapse to ridges one pixel
wide.

<figure>
    <img src="assets/crop-nonmax.png"
         alt="The gradient magnitude of the crop after non-maximum suppression." />
    <figcaption>Non-maximum suppression</figcaption>
</figure>

## 4. Double threshold

A single cutoff forces a compromise — set it high and the edges break
into fragments, set it low and noise survives — so the detector splits
the difference: at least 0.35 is surely an edge (`STRONG`), below 0.2
is discarded (`NULL`), and the band in between is kept as a candidate
(`WEAK`). In the figure strong pixels are white and weak pixels are
gray.

<figure>
    <img src="assets/crop-thresholded.png"
         alt="The crop after the two thresholds. Strong pixels are white, weak pixels are gray." />
    <figcaption>Double threshold</figcaption>
</figure>

## 5. Hysteresis

The last step decides the candidates by their context: a weak pixel is
kept only when it is connected to a strong one, so that a faint
stretch of a real edge survives while an isolated fleck of noise does
not.

Edge linking searches along the direction of the edge itself,
perpendicular to the gradient, for a `STRONG` pixel within a distance
of 5.

A candidate connected to a strong one belongs to the same edge and is
promoted, and so is a `NULL` pixel, because the function never checks
that a pixel is `WEAK` first.

Every pixel without a strong neighbour becomes `NULL`, and what
survives is the final result of the pipeline.

<figure>
    <img src="assets/crop-linked.png"
         alt="The final edges of the crop after edge linking." />
    <figcaption>Edge linking</figcaption>
</figure>

On the whole 960 × 1280 image, the pipeline whittles the pixels down
as follows:

| Stage | Pixels |
|---|---:|
| Total | 1,228,800 |
| Non-zero after non-maximum suppression | 129,200 |
| `STRONG` after thresholding | 15,833 |
| `WEAK` after thresholding | 16,796 |
| `STRONG` after edge linking | 19,541 |

Non-maximum suppression removes about nine pixels out of ten. Edge
linking promotes 3,708 pixels to `STRONG`: 3,210 that were `WEAK` and
498 that were `NULL`.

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
