# What Rust added

Each chapter showed one stage of the Canny detector and the Rust features
used to write it. This page collects them.

| Rust feature | Where | What it gave the code |
|---|---|---|
| Generics | `Matrix<T: Copy>`, `neighbour_at<E: Copy>` | One matrix type for `u8`, `f32`, `Edge`, and `ThresholdedEdge`. One neighbour lookup for two stages. |
| Private fields | `Matrix`, `Edge` | The size of a matrix and the unit length of a direction are set by the constructor only. |
| Enums | `SobelMode`, `ThresholdedEdge` | A fixed set of alternatives in one type: `SobelMode` selects a kernel and `ThresholdedEdge` records a state. `match` and `matches!` select by variant. |
| Distinct types per stage | `Matrix<Edge>`, `Matrix<ThresholdedEdge>` | A function receives the kind of pixels it expects. |
| `Option` | `neighbour_at` | A missing neighbour at the border is a `None`, and callers handle it. |
| Iterator adaptors | `normalize_image_matrix`, `perform_hysteresis_thresholding` | A pass over all pixels in one expression. |
| Borrows | every stage | Functions borrow their inputs with `&` and return a new matrix. The input is never changed by accident. |
| Integer types | `conv2d`, `neighbour_at` | `usize` for sizes and indices, `i32` for positions that can be negative. |
| Modules | `src/lib.rs` | One file per stage, declared as a public module. |
| Conditional compilation | `src/helpers/` | The tests are compiled only with `cargo test`. |
| Benchmarks | `benches/conv.rs` | The *criterion* crate measures the convolution variants, and the fastest one replaces the direct one. |

## Copy the input, then change the copy

Two stages use the same pattern. They clone the input matrix and then
change some of its pixels:

```rust
let mut suppressed_edges = edges.clone();
```

The input is borrowed as `&Matrix<Edge>` and cannot be changed. The result
is a separate matrix, and the order in which pixels are visited does not
affect the values that are read.

## A different iterator for the same loop

Rayon adds a parallel iterator. The two functions in `src/helpers/mod.rs`
differ only in the iterator trait:

```rust
image.values().iter().map(|v| normalize(*v)).collect::<Vec<f32>>()

image.values().par_iter().map(|v| normalize(*v)).collect::<Vec<f32>>()
```

`par_iter` comes from the `ParallelIterator` trait, which has most of the
methods of `Iterator`. The closure must still only read its input.

A measurement on the test image gave 191 µs for `iter` and 108 µs for
`par_iter`. The work is small, so the gain is modest.

<details class="impl-ref" open>
<summary>Implementation reference</summary>

[`normalize_image_matrix`][serial] and
[`normalize_image_matrix_pariter`][parallel] are in
`src/helpers/mod.rs` (L19–34).

Those numbers come from `bench_iter` and `bench_pariter` in
[`src/helpers/bench.rs` L20–31][bench], a benchmark of the unstable
`test` crate that needed a nightly toolchain (`cargo +nightly bench`).
The file is no longer in the repository: the benchmarks that replaced it
rely on the *criterion* crate, in [`benches/conv.rs`][conv-bench].

[`src/lib.rs`][lib] declares the modules (L4–12).

[serial]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/helpers/mod.rs#L19-L25
[parallel]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/helpers/mod.rs#L27-L34
[bench]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/helpers/bench.rs#L20-L31
[conv-bench]: https://github.com/aegroto/rust_for_multimedia_2026/blob/master/benches/conv.rs
[lib]: https://github.com/aegroto/rust_for_multimedia_2026/blob/90b47fe57707c97de3c21b4e8254affbf342875e/src/lib.rs#L4-L12

</details>
