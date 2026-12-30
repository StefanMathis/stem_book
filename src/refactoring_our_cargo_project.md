# Refactoring our Cargo project

So far, every new experiment with the FLS-364 V1 has meant replacing `main`.
Let's move our material definitions and machine construction functions into a
library so each experiment can have its own `main` function instead! We'll use
this library throughout the rest of the book.

## From a program to a library

We'll stay in the `my_machines` project we [created earlier](machine_description.md).
Here's what its source directory will look like after the refactoring:

```text
src/
├── lib.rs
├── materials.rs
├── machines/
│   └── fls_364_v1.rs
└── bin/
    └── fls_364_v1.rs
```

We'll keep the material definitions separate from the machine descriptions.
This way, we can reuse our definition of copper in any number of motors.

**Build step:** Create `src/materials.rs` with these imports:

<!-- tutorial: materials -->
```rust
{{#include ../book_examples/src/materials.rs:imports}}
```

Move everything we added in [Materials](machine_description/materials.md)
from `src/main.rs` into the new file, starting with `copper_const()` and
ending with `m270_50a()`. This includes the constants `IRON_FILL_FACTOR`,
`H_A_PER_M` and `B_TESLA`.

**Build step:** Create the `src/machines` directory and move `src/main.rs` into
`src/machines/fls_364_v1.rs`. Then delete the `main` function. Add the following
import at the top:

<!-- tutorial: machine -->
```rust
{{#include ../book_examples/src/machines/fls_364_v1.rs:material_imports}}
```

**Build step:** Create `src/lib.rs`, the root of our library:

<!-- tutorial: library -->
```rust
pub mod materials;

pub mod machines {
    pub mod fls_364_v1;
}
```

Run `cargo check --lib` to verify that the project is a valid Rust library. We
can now create the FLS-364 V1 in any executable in the package with
`my_machines::machines::fls_364_v1::build()`.[^modules]

## Running our first executable

**Build step:** Create the `src/bin` directory and save the following
program as `src/bin/fls_364_v1.rs`:

<!-- tutorial: bin fls_364_v1 -->
```rust
{{#include ../book_examples/src/bin/fls_364_v1.rs:executable}}
```

Cargo treats each `.rs` file directly inside `src/bin` as a separate
executable. We can build and run the newly created executable with:

```console
cargo run --bin fls_364_v1
```

<!-- tutorial: output -->
```text
FLS-364 V1: 25.599 kg
```

Same motor, same mass. The only difference in our program is where
`build()` comes from.

## Adding another executable

**Optional experiment:** Let's keep the mass calculation and add the
[plotting experiment](machine_description/machine.md#inspection-and-visualization)
as a second executable. If you skipped that experiment, install the Cairo
development libraries and update `Cargo.toml` as described there.

Create `src/bin/plot.rs` with these two imports:

<!-- tutorial: plot_imports -->
```rust
use my_machines::machines::fls_364_v1::build;
use stem_machine::prelude::*;
```

Copy the `main` function from the plotting experiment below the imports.
Now you can switch between the two programs without editing either file:

```console
cargo run --bin plot
cargo run --bin fls_364_v1
```

In `src/machines/fls_364_v1.rs`, try changing `yoke_radius` in
`stator_core()` from `mm(85.0)` to `mm(95.0)` and run both programs
again. How does this affect the mass and the cross section of our motor?
Restore the original radius afterwards.

## Where to go next

With our library in place, we're ready for [Part II](physical_models.md).
The remainder of Part I is optional. Feel free to read it now or come
back to it later:

- [More examples](more_examples.md) explores
  two further examples: a rotary asynchronous motor and a linear synchronous motor.
- [Deserialization and serialization](serialization_and_deserialization.md)
  shows how to vary the rotor slot geometry without recompiling our
  program. We'll investigate current displacement and automate a
  parameter sweep with Python.
  We'll also introduce [`serde_mosaic`](https://crates.io/crates/serde_mosaic),
  a file-based database that lets several machines share the same material
  definitions.

[^modules]: For a refresher on packages, crates and modules, see
    [Chapter 7 of *The Rust Programming Language*](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html).
