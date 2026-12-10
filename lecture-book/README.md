# Lecture book

Lecture notes on the Canny edge detector implemented in this repository.
Each page covers one stage of the algorithm, the part of the code that
implements it, and the Rust features used there.

- The pages are in [`src/`](src/). `mdbook serve lecture-book` previews them
  and `mdbook build lecture-book` builds them. `lecture-book/book/` is
  generated and gitignored.
- Source citations are in `Implementation reference` blocks. Each one names
  the file and lines in this checkout and links to the revision of the code
  that the notes describe.
- The figures in `src/assets/` are outputs of `cargo run --example canny`
  (nightly toolchain), which writes one image per stage to `output/`. The
  exception is `src/assets/pipeline-types.svg`, the chain-of-types diagram
  in the introduction: it is a hand-written vector image, so it needs no
  regeneration.
- When the code changes, update the line numbers, the measured counts in
  `src/01-introduction.md` and `src/05-hysteresis.md`, and the figures.

## Regenerating the figures

Run `cargo run --example canny` from the repository root, then:

```bash
cd output
T=$(mktemp -d)
A=<repository>/lecture-book/src/assets
PANELS="gray x_drog_response y_drog_response edges_magnitude
        suppressed_edges_magnitude thresholded_edges linked_edges"
for f in $PANELS; do
    magick "$f.png" -resize 320x -strip "$T/$f.png"
done
for f in suppressed_edges_magnitude thresholded_edges linked_edges; do
    magick "$f.png" -resize 428x -strip "$T/big-$f.png"
done

opts=(-geometry +4+4 -background '#444444')
gray=(-strip -type Grayscale -depth 8)

magick montage "$T/gray.png" "$T/x_drog_response.png" \
    "$T/y_drog_response.png" "$T/edges_magnitude.png" \
    -tile 4x1 "${opts[@]}" "$T/top.png"
magick montage "$T/big-suppressed_edges_magnitude.png" \
    "$T/big-thresholded_edges.png" "$T/big-linked_edges.png" \
    -tile 3x1 "${opts[@]}" "$T/bottom.png"
magick "$T/top.png" \
    \( "$T/bottom.png" -background '#444444' -gravity center -extent 1312x579 \) \
    -append "${gray[@]}" "$A/pipeline.png"

magick montage "$T/x_drog_response.png" "$T/y_drog_response.png" \
    -tile 2x1 "${opts[@]}" "${gray[@]}" "$A/drog-responses.png"
magick montage "$T/edges_magnitude.png" "$T/suppressed_edges_magnitude.png" \
    -tile 2x1 "${opts[@]}" "${gray[@]}" "$A/nonmax.png"
magick montage "$T/thresholded_edges.png" "$T/linked_edges.png" \
    -tile 2x1 "${opts[@]}" "${gray[@]}" "$A/hysteresis.png"
```
