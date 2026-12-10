# Hysteresis: thresholding and edge linking

A single threshold leaves a choice. A low one keeps noise as edges. A high
one breaks faint edges into pieces. Canny uses two thresholds and then
repairs the result:

1. **Double threshold.** A pixel with magnitude below the low threshold is
   `NULL`. One between the low and the high threshold is `WEAK`. One at or
   above the high threshold is `STRONG`.
2. **Edge linking.** A pixel near a `STRONG` pixel, along the edge, becomes
   `STRONG`. The other pixels become `NULL`.

The Canny example uses 0.2 as the low threshold and 0.35 as the high one.

## An enum for the three states

```rust
#[derive(Copy, Clone, Debug)]
pub enum ThresholdedEdge {
    STRONG,
    WEAK,
    NULL 
}
```

The thresholding maps every `Edge` to one of the three variants:

```rust
.map(|edge| {
    if edge.get_magnitude() < weak_threshold {
        ThresholdedEdge::NULL
    } else if edge.get_magnitude() < strong_threshold {
        ThresholdedEdge::WEAK
    } else {
        ThresholdedEdge::STRONG
    }
})
.collect_vec(),
```

- **A type per stage.** The result is a `Matrix<ThresholdedEdge>`. It is a
  different type from the `Matrix<Edge>` before it, so a function that
  needs classified pixels cannot receive a gradient by mistake.
- **Iterator adaptors.** The function is one expression: it iterates over
  the values, maps each one, and collects the result into a new matrix.
  `collect_vec` comes from the `itertools` crate.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`ThresholdedEdge` in `src/edge.rs` L50–55][enum].
- [`perform_hysteresis_thresholding`][threshold] in
  `src/hysteresis_thresholding.rs` L8–30.

[enum]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/edge.rs#L50-L55
[threshold]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/hysteresis_thresholding.rs#L8-L30

</details>

## Edge linking

Linking looks along the edge, not across it. The direction along the edge is
perpendicular to the gradient: `(-y_dir, x_dir)`. A pixel becomes `STRONG`
when a `STRONG` pixel is found in that direction, within `distance_range`
steps.

```rust
let edge = edges.get(x, y);
let (x_dir, y_dir) = edge.dir_norm();
let x_tan_dir = -y_dir;
let y_tan_dir = x_dir;

for distance in -distance_range..distance_range {
    match neighbour_at(thresholded_edges, x_tan_dir, y_tan_dir, x, y, distance) {
        Some(neighbour) => {
            if matches!(neighbour, ThresholdedEdge::STRONG) {
                return true;
            }
        }
        None => continue,
    }
}
```

- **The same helper on a new element type.** `neighbour_at` is generic over
  the element type, so linking passes a `Matrix<ThresholdedEdge>` to the
  function that suppression used with a `Matrix<Edge>`.
- **`matches!` on an enum.** The macro compares a value with a pattern.
  `matches!(neighbour, ThresholdedEdge::STRONG)` is shorter than a `match`
  with two arms.
- **Two matrices in step.** A `ThresholdedEdge` has no direction, so the
  function reads the direction from the `Matrix<Edge>` and the label from
  the `Matrix<ThresholdedEdge>`. The types keep the two arguments apart, but
  nothing checks that the matrices have the same size.

The function reads `thresholded_edges` and writes a copy of it,
`linked_edges`. A pixel promoted during the loop is therefore not a source
for the pixels visited after it. In a line with one `STRONG` pixel and four
`WEAK` pixels after it, linking with `distance_range` 1 promotes only the
first `WEAK` pixel. The Canny example uses a `distance_range` of 5.

The function does not check that a pixel is `WEAK` before it looks for a
`STRONG` neighbour. A `NULL` pixel that has one becomes `STRONG` as well.
On the test image, linking promotes 3,210 `WEAK` pixels and 498 `NULL`
pixels.

`save_thresholded_edges` in the example draws each variant with a `match`.
A `match` on an enum has to cover every variant, so a fourth state added to
`ThresholdedEdge` would be reported as an error in that code and in every
other incomplete `match`.

![After thresholding (left), strong pixels are white and weak pixels are
gray. After edge linking (right), every remaining pixel is
strong.](assets/hysteresis.png)

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`perform_edge_linking`][perform] in `src/edge_linking.rs` L7–25 copies
  the thresholded matrix and sets every pixel to `STRONG` or `NULL`.
- [`has_strong_neighbour`][has] (L27–58) searches along the edge.
- `save_thresholded_edges` in `examples/canny.rs` L108–126 draws the three
  variants with a `match`.

[perform]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/edge_linking.rs#L7-L25
[has]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/edge_linking.rs#L27-L58

</details>

Next: [What Rust added](06-rust-recap.md).
