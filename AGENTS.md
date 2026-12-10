# AGENTS.md

This repository implements a Canny edge detector in Rust. The lecture book
in `lecture-book/` documents it one stage per page. Follow the rules below
when writing or changing anything under `lecture-book/`.

`lecture-book/src/03-convolution-drog.md` is the reference page for this
style: when a rule here leaves room for doubt, write like that page.

## What a page contains

- One page covers one stage of the pipeline: what the stage does, the code
  that implements it and the Rust constructs used there.
- The page starts with the subject itself: what it is and why it is useful.
  No historical or rhetorical lead-in.
- Each page stands on its own. A reader who jumps straight to a page finds
  the definitions it needs.

## Prose

- Write in plain, direct English, in the present tense. Say what the code
  does and why a choice was made.
- Keep one idea per paragraph and keep paragraphs short.
- Say each thing once, in the section where it belongs. Do not repeat an
  explanation to remind the reader of it.
- Leave out what the code already shows, such as casts, allocations and the
  body of a loop, unless the prose makes a point of it.
- Leave out caveats, verification narratives and the history of the
  repository (when something was added, which commit changed it).
- When a section presents a trade-off, end it with the practical judgement
  in one sentence.
- Measured numbers are welcome. State them plainly, and use a table when
  variants are compared.
- Avoid hype and filler: no "powerful", "elegant", "simply", "it is worth
  noting", and no rhetorical questions.

## Code

- Put code in fenced blocks tagged `rust`.
- Copy it verbatim from the source: no reformatting, no renames and no
  added comments.
- When a page explains a function, show the complete function, signature
  included, in one block. Do not assemble a function from excerpts.
- A short expression that only illustrates a construct (a `match`, a `let`
  pattern, an iterator chain) can be shown on its own.
- Do not show code that the prose does not discuss.

## Titles and headings

- The page title (`#`) describes the content. Spell out an acronym the
  first time it appears, as in "Derivative of Gaussian (DroG)".
- The entry for the page in `src/SUMMARY.md` mirrors the page title and can
  be shorter.
- A section heading (`##`) names the function or type in backticks and
  what the section says about it, for example "`conv2d`: a straightforward
  convolution implementation". Prefer a few broad sections over many small
  ones.

## Implementation reference

- A section that discusses code ends with a reference block, kept short:

  ```html
  <details class="impl-ref" open>
  <summary>Implementation reference</summary>

  [`kernel` in `src/drog.rs` L3–24][drog] builds both kernels.

  [drog]: https://github.com/aegroto/rust_for_multimedia_2026/blob/<revision>/src/drog.rs#L3-L24

  </details>
  ```

- The prose of the block names the file and the line range and says what
  the code does there in one or two sentences. It does not explain the code
  again.
- A link points to a pinned revision, the one the notes describe, so that
  the line numbers stay correct. Code added after that revision links to
  the `master` branch.
- Do not write that a link is missing or that code has no pinned revision.

## Links between pages

- Do not announce what a later page will do. The last line of a page is
  `Next: [Title of the next page](file.md).`, except on the last page.
- A brief pointer to an earlier page is fine when it avoids repeating a
  definition.

## Formatting

- Hard-wrap prose at about 76 columns, as the existing pages are. Do not
  wrap tables, link definitions or code.
- Put function names, types, file paths and values in single backticks.
- Write ranges with an en dash (`L3–24`), dimensions with a multiplication
  sign (`960 × 1280`) and a space between a number and its unit
  (`108 µs`, `10 MB`).
- Write mathematics with `\\( \\)` inline and `\\[ \\]` on its own lines.
- Italicize a crate name when it is introduced, as in "the *criterion*
  crate".
- Use `<figure>` with `<img>` and `<figcaption>` for the panels of the
  introduction and an inline image for a side-by-side comparison.
- Keep the spelling of the existing pages, British included
  (`neighbour`).

## Accuracy

- Check every statement about the code against the source: names, line
  numbers, thresholds and defaults.
- Every measured value comes from an actual run on the test image
  `assets/myownlena.png`. Re-measure before changing one.
- When the code changes, update the line numbers, the measured counts in
  `src/01-introduction.md` and `src/05-hysteresis.md`, and the figures, as
  described in `lecture-book/README.md`.

## Building

- `mdbook build lecture-book` writes the rendered book to
  `lecture-book/book/`. That directory is generated and gitignored: never
  edit it.
- Build the book after a change to make sure every page still renders.
