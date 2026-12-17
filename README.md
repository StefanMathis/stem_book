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
runs the locked companion crate's tests, and checks the cumulative FLS-364 V1
tutorial in a separate Cargo project using the manifest shown in the book.
It also runs the optional experiments and generates the SVG figures before
rendering. The same build runs on pull requests and must pass before deployment.

## Logo

The book build generates the stem logo in `src/img/generated/`. To export it
independently, run `python3 scripts/generate_logo.py <output-directory>`.
The script uses only the Python standard library and includes the lettering
as paths, so no font installation is needed.

`stem.svg` is the full logo and `stem-symbol.svg` is the machine symbol.
Both have `-black` and `-white` variants. The introduction uses `stem-book.svg`,
which switches the navy parts to white in dark themes.

## Running the examples

```bash
cargo run --locked --manifest-path book_examples/Cargo.toml --example fls_364_v1
cargo run --locked --manifest-path book_examples/Cargo.toml --example serialization
cargo run --locked --manifest-path book_examples/Cargo.toml --features plot --example plot -- figures
```

The plot example writes the FLS-364 V1 and custom slot figures to the requested
directory. It also generates the inputs for the introduction.

### MEAS-Servo workflow

`mdbook build` runs both stages automatically. To work on the diagram alone,
run the `plot` command above, then:

```bash
python3 scripts/generate_workflow.py figures
```

1. Rust loads [MEAS-Servo](https://github.com/StefanMathis/stem_test_database/blob/00cf8ebdd6fc74d43481966e534077175ec299be/src/RotMachine/MEAS-Servo.yaml)
   from the book's local database, draws `meas_servo_winding.svg`,
   `meas_servo_stator.svg` and `meas_servo_motor.svg`, and exports phase 1
   winding factors and stator properties as CSV. The local YAML uses the
   `surface_magnet_assembly` and `BlockMagnet` names expected by `stem_machine`.
2. Python embeds those SVGs and plots the CSV data in `meas_servo_workflow.svg`
   using only the standard library. Rerun this stage to adjust the layout.

The copper bar marks the working harmonic (five pole pairs). The MTPA sketch
assumes a non-salient motor with constant magnet flux. The mesh and stress
colours illustrate the external FEM workflow. Neither sketch represents a
simulation of the MEAS-Servo.

Source examples live in `book_examples/` and are included in the chapters with
mdBook's named anchors. Keep the working source and the book's assertions in
sync when changing an example. The FLS-364 V1 construction and database
entries are adapted from
[`stem_machine`](https://github.com/StefanMathis/stem_machine/tree/main/examples/fls_364_v1)
and [`stem_test_database`](https://github.com/StefanMathis/stem_test_database).
