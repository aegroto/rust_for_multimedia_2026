# Lecture book

Lecture notes on the Canny edge detector implemented in this repository.
Each page covers one stage of the algorithm, the part of the code that
implements it, and the Rust features used there.

The pages are in [`src/`](src/): `mdbook serve lecture-book` previews them
and `mdbook build lecture-book` builds them, and `lecture-book/book/` is
generated and gitignored.

Source citations are in `Implementation reference` blocks, each one naming
the file and lines in this checkout and linking to the revision of the
code that the notes describe. Code added after that revision links to the
`master` branch instead.

The figures in `src/assets/` are outputs of `cargo run --example canny`,
which writes one image per stage to `output/`. The exception is
`src/assets/pipeline-types.svg`, the chain-of-types diagram in the
introduction, a hand-written vector image that needs no regeneration.

When the code changes, update the line numbers, the measured counts in
`src/01-introduction.md` and `src/05-hysteresis.md`, and the figures.

## Crops

The introduction shows 300 × 400 crops of the full-size outputs, all
taken at the same position:

```bash
cd output
A=<repository>/lecture-book/src/assets
T=$(mktemp -d)
for p in gray:grayscale x_drog_response:drog-x y_drog_response:drog-y \
         edges_magnitude:magnitude suppressed_edges_magnitude:nonmax \
         thresholded_edges:thresholded; do
    magick "${p%%:*}.png" -crop 300x400+325+496 +repage \
        -strip -type Grayscale -depth 8 "$A/crop-${p##*:}.png"
done
magick linked_edges.png -crop 300x400+325+496 +repage "$T/linked.png"
```

`src/assets/thresholds.png` compares the final edges for three pairs of
thresholds. Its last panel is the crop of `linked_edges.png`; the other
two come from running the example again with `0.2, 0.35` and then
`0.1, 0.2` in place of the thresholds in `examples/canny.rs`, cropping
`output/linked_edges.png` as above after each run and keeping the crops
as `strong-035.png` and `strong-020.png`:

```bash
magick strong-035.png strong-020.png "$T/linked.png" \
    -tile 3x1 -geometry +4+4 -background '#444444' \
    -strip -type Grayscale -depth 8 "$A/thresholds.png"
```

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

magick montage "$T/edges_magnitude.png" "$T/suppressed_edges_magnitude.png" \
    -tile 2x1 "${opts[@]}" "${gray[@]}" "$A/nonmax.png"
magick montage "$T/thresholded_edges.png" "$T/linked_edges.png" \
    -tile 2x1 "${opts[@]}" "${gray[@]}" "$A/hysteresis.png"
```
