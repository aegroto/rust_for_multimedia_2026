# Custom data structures

Every stage of the pipeline works on an image, but the pixels change type:
`u8` at the start, then `f32`, then `Edge`, then `ThresholdedEdge`. The
repository defines a small vocabulary of custom types for them, and each
one leans on a different idiomatic construct of Rust:

| Type | Kind | Construct it leans on |
|---|---|---|
| `Matrix<T>` | generic struct | private fields, a `Copy` bound, traits written by hand |
| `Edge` | struct | a constructor that establishes an invariant |
| `ThresholdedEdge` | enum | a closed set of variants, checked by `match` |
| `SobelMode` | enum | a method attached to the enum |

## `Matrix<T>`: one container for every stage

```rust
pub struct Matrix<T: Copy> {
    values: Vec<T>,
    width: usize,
    height: usize,
}
```

The pixels are stored in one `Vec`, row after row. The position `(x, y)` is
the element at index `y * width + x`.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

The struct is in `src/matrix.rs` L3–7. Its constructor and accessors follow
(L10–48).

[`src/matrix.rs` L3–48][matrix]

[matrix]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/matrix.rs#L3-L48

</details>

## Private fields keep the matrix consistent

A matrix is consistent when `values.len()` equals `width * height`. The
three fields are private, so code outside the module cannot put a `width`
that disagrees with `values`. It has to go through `Matrix::new`, which
receives all three parts together.

Access to a pixel also goes through the struct:

```rust
fn check_indices(&self, x: usize, y: usize) {
    assert!(x < self.width);
    assert!(y < self.height);
}

pub fn get(&self, x: usize, y: usize) -> T {
    self.check_indices(x, y);
    self.values[y * self.width + x]
}
```

Reading outside the matrix stops the program with a panic instead of
returning a pixel from the next row. The check would be redundant if the
fields were public, because anyone could index `values` directly.

## The `Copy` bound

`get` returns a `T`, not a reference. This needs `T: Copy`, so the value can
be duplicated cheaply. All four element types used in the pipeline are
`Copy`: `u8`, `f32`, `Edge`, and `ThresholdedEdge`. The two custom ones get
it from a `#[derive]`, shown below.

The compiler builds a separate version of the struct for each element type,
so indexing a matrix costs the same as indexing a `Vec`. There is no
dynamic dispatch.

## Trait implementations

`Matrix` implements two standard traits by hand, because a generic struct
cannot derive everything:

- `Clone` (L84–92) copies the fields. It needs no extra bound, since
  `Vec<T>` is clonable when `T` is `Copy`.
- `Debug` (L94–109) prints the matrix as a grid. It has the extra bound
  `T: Copy + Display`, because printing each value needs `Display`. A
  `Matrix<Edge>` is still valid without it; it just cannot be printed with
  `{:?}`.

`flipped()` (L50–64) returns a new matrix rotated by 180°. Convolution uses
it in the next chapter.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`Clone` for `Matrix<T>`][clone], `src/matrix.rs` L84–92.
- [`Debug` for `Matrix<T>`][debug], L94–109.
- [`flipped`][flipped], L50–64.

[clone]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/matrix.rs#L84-L92
[debug]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/matrix.rs#L94-L109
[flipped]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/matrix.rs#L50-L64

</details>

## `Edge`: a constructor that establishes an invariant

The two DroG responses are the components of a vector. `Edge` stores that
vector in the form the later stages need it: a normalized direction and a
magnitude.

```rust
#[derive(Copy, Clone, Debug)]
pub struct Edge {
    x_dir: f32,
    y_dir: f32,
    magnitude: f32
}
```

`Edge::new` is the only way to set the fields, and it does more than store:
it scales the two responses, computes the magnitude with `f32::hypot`, and
divides the direction by it. After the constructor, `(x_dir, y_dir)` is
always a unit vector and `magnitude` is its length, so the later stages
read the direction with `dir_norm()` and never normalize again.

The constructor also guards the one case that would break the invariant:
when both responses are zero, the division would give `NaN`, and the
constructor stores a zero direction instead. With private fields there is
exactly one path that builds an `Edge`, and that path maintains the
invariant. The same pattern keeps the matrix consistent: a constructor
that receives everything at once, and fields that no other code can write.

`Edge` needs no hand-written trait, unlike `Matrix<T>`: a
`#[derive(Copy, Clone, Debug)]` is enough, because the three fields are
`f32`, which implements all three. The hand-written `Debug` of the matrix
prints a grid and asks for `T: Copy + Display`, a bound a `#[derive]`
would not produce. Chapter 4 walks through the constructor in detail and
follows `Edge` through non-maximum suppression.

## `ThresholdedEdge`: an enum instead of numeric codes

After the two thresholds, every pixel is in one of three states: surely an
edge (`STRONG`), surely not (`NULL`), or a candidate in between (`WEAK`).
An enum gives the states names and makes them part of the type:

```rust
#[derive(Copy, Clone, Debug)]
pub enum ThresholdedEdge {
    STRONG,
    WEAK,
    NULL
}
```

The states could have been the numbers 0, 1, and 2 in a `Matrix<u8>`. The
enum says more: a function that needs classified pixels declares a
`Matrix<ThresholdedEdge>`, and a `Matrix<Edge>` passed by mistake does not
compile. The variants carry no data, so the value is as cheap as a number,
and the `#[derive]` gives it `Copy` so it can be a matrix element.

Reading the state is a `match`, and a `match` on an enum has to cover every
variant:

```rust
edges.values().iter().map(|edge| match edge {
    ThresholdedEdge::STRONG => 1.0,
    ThresholdedEdge::WEAK => 0.5,
    ThresholdedEdge::NULL => 0.0,
})
```

A fourth state added to the enum is reported by the compiler in this
`match` and in every other one, not missed at run time. Chapter 5 uses the
type in the thresholding and linking stages.

## `SobelMode`: a method on an enum

Sobel, the earlier gradient in this repository, comes in a horizontal and a
vertical flavor. An enum can carry an `impl` block like a struct, so the
choice and the kernel it selects stay together:

```rust
pub enum SobelMode {
    Horizontal,
    Vertical
}

impl SobelMode {
    pub fn get_kernel(&self) -> Matrix<f32> {
        match self {
            SobelMode::Horizontal => horizontal_kernel(),
            SobelMode::Vertical => vertical_kernel(),
        }
    }
}
```

The caller writes `sobel(image, SobelMode::Vertical)` and the function body
does not need to know which kernel was requested. The `match` in
`get_kernel` covers both variants; a third direction added to the enum
would stop the compilation there until a kernel was wired to it.

## Tuples where a struct would be ceremony

Not every grouping needs a named type. The two DroG kernels are built
together and used one at a time, so `drog::kernel` returns them as a tuple,
and the caller unpacks it with a pattern:

```rust
let (x_drog_kernel, y_drog_kernel) = drog::kernel(7, 1.0);
```

`Edge::dir_norm` does the same on a smaller scale: it returns the
direction as `(f32, f32)`, and the suppression and linking stages unpack it
as `let (x_dir, y_dir) = edge.dir_norm();`. A tuple keeps related values
together without a one-off struct, and the pattern in the `let` reads them
apart.

Taken together, the types are a vocabulary, and the compiler enforces its
grammar. The element type of a `Matrix` says which stage the pixels are in,
so a stage cannot receive the matrix of another. Behind each type there is
one construct doing the work: private fields and a constructor hold the
invariants of `Matrix` and `Edge`, a generic parameter with a `Copy` bound
lets one container serve every stage without dynamic dispatch, enums close
the small sets of alternatives, and `#[derive]` and hand-written traits
split the trait implementations between what is automatic and what is not.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

- [`Edge` in `src/edge.rs` L3–48][edge]. The constructor is L11–27;
  `dir_norm` is L45–47.
- [`ThresholdedEdge` in `src/edge.rs` L50–55][thresholded]. The `match`
  above is in `save_thresholded_edges`, `examples/canny.rs` L108–126.
- [`SobelMode` in `src/sobel.rs` L3–15][sobelmode].
- [`kernel` in `src/drog.rs` L3–24][drog] returns the tuple of kernels. It
  is unpacked in `examples/canny.rs` L38.
- The direction tuple is unpacked in [`is_local_max`][localmax] L46 and in
  `has_strong_neighbour`, `src/edge_linking.rs` L42.

[edge]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/edge.rs#L3-L48
[thresholded]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/edge.rs#L50-L55
[sobelmode]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/sobel.rs#L3-L15
[drog]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/drog.rs#L3-L24
[localmax]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/nonmax_suppression.rs#L43-L60

</details>

Next: [Convolution and the DroG kernel](03-convolution-drog.md).
