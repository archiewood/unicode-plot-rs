# unicodeplots (Rust)

A dependency-free Rust reimplementation of part of
[UnicodePlots.jl](https://github.com/JuliaPlots/UnicodePlots.jl), written from its
test files and golden output files (commit `67a3d29`) without consulting its `src/`.

## Command line

Download a binary for macOS, Linux or Windows from the
[latest release](https://github.com/archiewood/unicode-plot-rs/releases/latest), or run
`cargo install --git https://github.com/archiewood/unicode-plot-rs`.

    unicode-plot line data.csv --title "Sales"
    seq 1 100 | unicode-plot hist
    printf 'Paris,2.2\nMadrid,3.2\n' | unicode-plot bar

It draws `line`, `scatter`, `density`, `bar`, `hist` and `box` plots from CSV, TSV or
whitespace separated data; see `unicode-plot --help`.

## Library

    cargo run --example demo
    cargo test

`tests/goldens.rs` rebuilds the upstream test plots and compares them byte for byte
with 223 upstream reference files, in both 24-bit and 8-bit colour. Set `GOLDEN_OUT=dir`
to write mismatching output there.

## Covered

Line, scatter, stairs and function plots; bar plots; box plots; horizontal histograms;
density plots; braille, octant, block, ASCII, dot, density and heatmap canvases.

## Not covered

Heatmap plots and colormaps, contour, surface, isosurface, volume, spy, polar, geo and
image plots, vertical histograms, dates, units, intervals, data frames, PNG export.

## Known guesses

The reference files do not settle these, so they may differ from upstream:

- ASCII canvas: 46 of the 512 pixel patterns appear in the reference files. The others
  use the glyph of the closest known pattern.
- Non-finite or extreme data, and very small plots. `tests/edge_cases.rs` only checks
  that these do not panic.
- Text width counts characters, so wide (CJK, emoji) labels misalign.

MIT licensed, like upstream; see `LICENSE.md` for the original notice.
