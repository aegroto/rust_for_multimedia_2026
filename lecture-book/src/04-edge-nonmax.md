# The gradient: `Edge` and non-maximum suppression

The two DroG responses give a vector at every pixel. It points across the
edge, in the direction in which brightness increases. Its length is the
strength of the edge. The struct `Edge` keeps both.

```rust
#[derive(Copy, Clone, Debug)]
pub struct Edge {
    x_dir: f32,
    y_dir: f32,
    magnitude: f32
}

impl Edge {
    pub fn new(vec_x: f32, vec_y: f32) -> Self {
        let vec_x = FRAC_1_SQRT_2 * vec_x;
        let vec_y = FRAC_1_SQRT_2 * vec_y;
        let magnitude = f32::hypot(vec_x, vec_y);

        let magnitude_recip = if magnitude != 0.0 {
            magnitude.recip()
        } else {
            1.0
        };

        Self {
            x_dir: vec_x * magnitude_recip,
            y_dir: vec_y * magnitude_recip,
            magnitude
        }
    }
}
```

## A constructor that establishes an invariant

The fields are private, and `Edge::new` is the only way to set them. After
the constructor, `(x_dir, y_dir)` is always a unit vector. Later stages can
use it as a direction without normalizing it again.

`Edge::new(3.0, 4.0)` has magnitude `5 / √2 ≈ 3.54` and direction
`(0.6, 0.8)`. When both responses are zero, the division by the
magnitude would give `NaN`, and the `if` handles that case by returning
a zero vector.

The factor `1 / √2` reduces every vector by the same amount, so it
leaves directions unchanged. The DroG kernels have no normalization
factor, so responses on the test image range from `-2.23` to `2.16`;
with the factor 99.8 % of the magnitudes are at most 1, without it
99.5 %.

`#[derive(Copy, Clone, Debug)]` generates the three trait
implementations, which works here because the fields are `f32`;
`Matrix<T>` has to implement its traits by hand (see the
[previous chapter](02-matrix.md)), because it is generic.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

In [`Edge` in `src/edge.rs` L3–48][edge] the constructor is L11–27 and
`Edge::zero()` is L29–31, and `drog_response_to_edge` in
`examples/canny.rs` L63–74 builds the `Matrix<Edge>` from the two
responses.

[edge]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/edge.rs#L3-L48

</details>

## Non-maximum suppression

An edge is thick in the gradient magnitude: the magnitude is high on several
neighbouring pixels. To thin it, each pixel is compared with the pixels
along its gradient direction. It is kept when none of them has a greater
magnitude.

The direction is continuous, but the image has eight neighbours (`x` grows
to the right and `y` downwards). The code rounds the direction to one of
them: it takes a step along an axis when the absolute value of the
direction component on that axis is greater than 0.25.

```text
              x - 1          x             x + 1
           +--------------+--------------+--------------+
           |              |              |              |
 y - 1     | (-1,-1)      | (0,-1)       | (1,-1)       |
           | diagonal     | vertical     | diagonal     |
           |              |              |              |
           +--------------+--------------+--------------+
           |              |              |              |
 y         | (-1,0)       | pixel (x,y)  | (1,0)        |
           | horizontal   |              | horizontal   |
           |              |              |              |
           +--------------+--------------+--------------+
           |              |              |              |
 y + 1     | (-1,1)       | (0,1)        | (1,1)        |
           | diagonal     | vertical     | diagonal     |
           |              |              |              |
           +--------------+--------------+--------------+
```

A direction of 14° has components `(0.970, 0.242)` and selects the
horizontal neighbours. At 15° the components are `(0.966, 0.259)`, and the
diagonal neighbours are selected.

```rust
pub fn neighbour_at<E: Copy>(
    edges: &Matrix<E>,
    x_dir: f32,
    y_dir: f32,
    x: usize,
    y: usize,
    distance: i32,
) -> Option<E> {
    let neighbour_x_offset =
        (x_dir.signum() as i32) * (if x_dir.abs() > 0.25 { distance } else { 0 });
    let neighbour_y_offset =
        (y_dir.signum() as i32) * (if y_dir.abs() > 0.25 { distance } else { 0 });

    let neighbour_x = x as i32 + neighbour_x_offset;
    let neighbour_y = y as i32 + neighbour_y_offset;

    if neighbour_x < 0
        || neighbour_x >= edges.width() as i32
        || neighbour_y < 0
        || neighbour_y >= edges.height() as i32
    {
        None
    } else {
        Some(edges.get(neighbour_x as usize, neighbour_y as usize))
    }
}
```

`neighbour_at` returns `Option<E>`: the value is `None` when the position
is outside the image, and the caller skips it. `Option` makes "there is no
neighbour here" part of the return type, so the caller has to handle that
case.

```rust
pub fn is_local_max(edges: &Matrix<Edge>, x: usize, y: usize, distance_range: usize) -> bool {
    let distance_range = distance_range as i32;
    let edge = edges.get(x, y);
    let (x_dir, y_dir) = edge.dir_norm();

    for distance in -distance_range..distance_range {
        match neighbour_at(edges, x_dir, y_dir, x, y, distance) {
            Some(neighbour) => {
                if edge.get_magnitude() < neighbour.get_magnitude() {
                    return false;
                }
            }
            None => continue,
        }
    }

    true
}
```

`neighbour_at` is generic: it works on any `Matrix<E>` where `E` is
`Copy`, and edge linking reuses it on a `Matrix<ThresholdedEdge>`.

The comparison uses `<`, so a pixel survives when no visited neighbour is
strictly greater. Two neighbours with the same magnitude both survive.

The loop is `for distance in -distance_range..distance_range`. The range
`..` excludes its last value, so the loop visits the distances from
`-distance_range` to `distance_range - 1`. The Canny example calls it with
a `distance_range` of 5.

![Gradient magnitude (left) and the same image after non-maximum
suppression (right).](assets/nonmax.png)

<details class="impl-ref" open>
<summary>Implementation reference</summary>

[`perform_nonmax_suppression`][perform] in
`src/nonmax_suppression.rs` L3–14 copies the input and replaces every
pixel that is not a local maximum with `Edge::zero()`;
[`neighbour_at`][neighbour] (L16–41) computes the neighbour's position,
with the axis thresholds on L24–27; and [`is_local_max`][local]
(L43–60) contains the loop.

[perform]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/nonmax_suppression.rs#L3-L14
[neighbour]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/nonmax_suppression.rs#L16-L41
[local]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/nonmax_suppression.rs#L43-L60

</details>

Next: [Hysteresis: thresholding and edge linking](05-hysteresis.md).
