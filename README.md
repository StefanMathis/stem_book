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

By default, both `mdbook build` and `mdbook serve --open` check the snippet anchors,
run the locked companion crate's tests, and check the cumulative FLS-364 V1
tutorial in a separate Cargo project using the manifest shown in the book.
The preprocessor then moves the same snippets into the `my_machines` library,
runs its binaries and checks their output. It tries the ASM112 and linear SPM
additions both independently and together. It checks the ASM112 slot height
experiments, runs the Python sweep against the reader's Rust executable and
plots the resulting CSV. It also checks that the optional custom slot compiles
when `serde` is enabled, tests the receiving executable with and without the
slot registration and loads the shared copper entry. The plotting experiment
uses the dependencies shown on the machine page. Its two SVGs are used directly
in the book and checked against the output of the separate plotting binary.
The same build runs on pull requests and must pass before deployment.

### Quick preview without tests

While editing the book, skip the `check-examples` preprocessor for a
single build:

```bash
MDBOOK_PREPROCESSOR__CHECK_EXAMPLES__RENDERERS='[]' mdbook build
```

For a live preview that reloads as you edit:

```bash
MDBOOK_PREPROCESSOR__CHECK_EXAMPLES__RENDERERS='[]' mdbook serve --open
```

mdBook still includes the Rust snippets and displays the existing figures.
It skips the companion tests, tutorial checks, optional experiments and
figure generation. Run `mdbook build` without the override before committing
to verify the examples and refresh the figures.

## Python scripts

Run these commands from the repository root. Both SVG generators use only
the Python standard library. The workflow inputs are checked in, so you can
edit either illustration without installing Rust or building the book.

### Logo

```bash
python3 scripts/generate_logo.py src/img/generated
```

The script creates the output directory if needed. To export a separate
copy, replace `src/img/generated` with a directory such as `logos`.
The lettering is drawn as paths, so no font installation is needed.

`stem.svg` is the full logo and `stem-symbol.svg` is the machine symbol.
Both have `-black` and `-white` variants. The introduction uses `stem-book.svg`,
which switches the navy parts to white in dark themes.

### Workflow image

```bash
python3 scripts/generate_workflow.py src/img/generated
```

The script reads three drawings (`meas_servo_winding.svg`,
`meas_servo_stator.svg`, `meas_servo_motor.svg`) and two data files
(`meas_servo_factors.csv`, `meas_servo_stator.csv`) from the specified
directory. It writes `meas_servo_workflow.svg` there. Rerun this command
after each layout change. The script embeds the logo directly from
`generate_logo.py`, so you can run the generators in either order.

If any input is missing or the machine data have changed, regenerate the
inputs with Rust, then redraw the workflow:

```bash
cargo run --locked --manifest-path book_examples/Cargo.toml --features plot --example plot -- src/img/generated
python3 scripts/generate_workflow.py src/img/generated
```

The Rust example loads [MEAS-Servo](https://github.com/StefanMathis/stem_test_database/blob/00cf8ebdd6fc74d43481966e534077175ec299be/src/RotMachine/MEAS-Servo.yaml)
from the book's local database and calculates the phase 1 winding factors
and stator properties. The local YAML uses the `surface_magnet_assembly`
and `BlockMagnet` names expected by `stem_machine`.

The copper bar marks the working harmonic (five pole pairs). The feedback
loop shows how stem couples electromagnetic losses and temperatures to
determine the torque available in continuous duty (S1) at each speed.
The torque–speed curve is schematic. The external FEM illustration uses
the analytical plane-stress solution for a thin, homogeneous, isotropic
rotating disc of constant thickness with a free bore and rim (Poisson's
ratio 0.30). Colours span the von Mises stress range from blue (minimum)
to red (maximum at the bore). Neither plot is a simulation of the MEAS-Servo.

### Rotor slot sweep

The hand-written ASM112 description in `book_examples/tutorial/asm112.json`
is adapted from the `stem_machine` 0.2.2 test database (MIT). To repeat the
sweep manually, build the executable from the repository root:

```bash
cargo build --locked --manifest-path book_examples/Cargo.toml --bin displacement
```

Then run the following from `book_examples/tutorial/`:

```bash
python3 sweep.py ../target/debug/displacement
```

The script writes `sweep.csv` in the working directory. The normal book build
runs it in a temporary project, saves the CSV in `src/img/generated/` and
uses the `plot` example to draw `slot_profiles.svg` and `slot_sweep.svg`
from the recorded dimensions and results. The workflow diagram is
`src/img/slot_sweep_workflow.svg`.

### Build checks

Run `mdbook build` from the book root. mdBook passes the book as JSON to
`scripts/_mdbook_check_examples.py` on standard input. This preprocessor
checks the examples and regenerates the SVGs and CSVs in `src/img/generated/`.
Edit the generators
or their source data to make changes that survive the next build.

## Running the examples

```bash
cargo run --locked --manifest-path book_examples/Cargo.toml --bin fls_364_v1
cargo run --locked --manifest-path book_examples/Cargo.toml --bin asm112
cargo run --locked --manifest-path book_examples/Cargo.toml --bin linear_spm
cargo run --locked --manifest-path book_examples/Cargo.toml --bin compare_rotors
cargo run --locked --manifest-path book_examples/Cargo.toml --bin displacement -- book_examples/tutorial/asm112.json
cargo run --locked --manifest-path book_examples/Cargo.toml --bin mass -- book_examples/tutorial/*.yaml
cargo run --locked --manifest-path book_examples/Cargo.toml --bin export > exported.yaml
cargo run --locked --manifest-path book_examples/Cargo.toml --bin mass -- exported.yaml
cargo run --locked --manifest-path book_examples/Cargo.toml --example serialization
cargo run --locked --manifest-path book_examples/Cargo.toml --features plot --example plot -- figures
```

The plot example writes the FLS-364 V1, custom slot, ASM112 and linear SPM figures
to the requested directory. It also generates the inputs for the introduction.

The `catalogue` binary opens `database/` in its working directory. To try it
with the companion database, run `cargo run --locked --bin catalogue` from
`book_examples/`.

Each worked machine has a module in `book_examples/src/machines/`, a runnable
program in `book_examples/src/bin/` and checks in `book_examples/tests/`.
Use the same file stem for all three (for example, `linear_spm.rs`). Register
new modules in `book_examples/src/lib.rs`. The library target is named
`my_machines` to match the reader's project. The constructors use the Rust
definitions in `book_examples/src/materials.rs`. The serialization example
and the MEAS-Servo illustration use the YAML database via `persistence::database()`.

Source examples live in `book_examples/` and are included in the chapters with
mdBook's named anchors. Keep the working source and the book's assertions in
sync when changing an example. The FLS-364 V1 construction and database
entries are adapted from
[`stem_machine`](https://github.com/StefanMathis/stem_machine/tree/main/examples/fls_364_v1)
and [`stem_test_database`](https://github.com/StefanMathis/stem_test_database).
