# A generic `Matrix<T>`

Every stage of the pipeline works on an image, but the pixels change type:
`u8` at the start, then `f32`, then `Edge`, then `ThresholdedEdge`. One
generic struct serves all of them.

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
`Copy`: `u8`, `f32`, `Edge`, and `ThresholdedEdge`.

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

Next: [Convolution and the DroG kernel](03-convolution-drog.md).
