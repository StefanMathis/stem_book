# stem_book

This repository contains the manual for stem (Simulation Toolbox for
Electric Machines), a Rust framework for describing and simulating electrical
machines. It is hosted here:
[https://stefanmathis.github.io/stem_book/](https://stefanmathis.github.io/stem_book/).

The manual is written in [Markdown](https://www.markdownguide.org/) and is built
using [`mdbook`](https://rust-lang.github.io/mdBook/). 

To build the book locally, install mdBook 0.5.2, Python 3, Rust/Cargo and the
Cairo development libraries and `pkg-config` (`libcairo2-dev` and `pkg-config`
on Debian and Ubuntu). From the repository root, run:

```bash
mdbook build
```

Every build, including via `mdbook serve --open`, checks the snippet anchors,
runs the locked companion crate's tests, and generates the FLS-364 V1 SVG
figures from the tutorial code before rendering. The same build runs on pull
requests and must pass before deployment.

## Running the examples

```bash
cargo run --locked --manifest-path examples/Cargo.toml --example fls_364_v1
cargo run --locked --manifest-path examples/Cargo.toml --example serialization
cargo run --locked --manifest-path examples/Cargo.toml --features plot --example plot -- fls_364_v1.svg
```

To export all seven book figures to a directory, pass `--book-figures DIR`
in place of `fls_364_v1.svg` in the last command.

Source examples live in `examples/` and are included in the chapters with
mdBook's named anchors. Keep the working source and the book's assertions in
sync when changing an example. The FLS-364 V1 construction and database
entries are adapted from
[`stem_machine`](https://github.com/StefanMathis/stem_machine/tree/main/examples/fls_364_v1)
and [`stem_test_database`](https://github.com/StefanMathis/stem_test_database).
