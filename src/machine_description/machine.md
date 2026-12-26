# Assembling and inspecting the machine

The last construction step combines the two [assemblies](assemblies.md).
`RotMachine::new` assigns the stator and rotor roles from the order of the
arguments. The geometry must provide one inner and one outer assembly with
positive clearance; in the FLS-364 V1 the stator is the outer assembly.
The rotor and stator must both have two pole pairs in this example.
Their slot counts, 28 and 36, do not have to agree with each other.

In `build()` we create the steel and copper definitions once. `Arc::clone`
lets us pass a handle to each material to `stator()` and move the original
handles into `rotor()` without copying the material data.

**Build step:** Append `build()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:machine}}
```

`RotMachine::new` performs the [air-gap calculation](assemblies.md#setting-the-air-gap-widths)
from the previous page automatically. It checks the clearance and sets
the core and effective air gaps on both assemblies, replacing any values
we may have supplied earlier.

## Evaluate properties

With `MachineExt` and `AssemblyExt` in scope, you can query the whole
machine or either assembly from the same description. Let's check the air
gaps and calculate the total leakage inductance of the first stator phase.
We'll also find out how much the machine weighs and how much inertia its
rotor contributes to the drive.

**Build step:** Replace your current `main` with the finished
one below and run `cargo run`.
Keep the imports, constants and all the construction functions in the same
file.

<!-- tutorial: main -->
```rust
{{#include ../../book_examples/examples/fls_364_v1.rs:main}}
```

<!-- tutorial: output -->
```text
Geometric air gap: 0.600 mm; effective air gap: 0.683 mm
Stator phase leakage: 7.555 mH
Mass of both assemblies: 25.599 kg
Rotor moment of inertia: 0.017106 kg·m²
```

The air gaps agree with our earlier calculation. The mass covers the parts
included in both assemblies, including 1.3068 kg of interior magnets, while
the moment of inertia is that of the rotor alone. The leakage inductance
combines estimated slot, end-winding and air-gap contributions. Unlike
radial clearance, it depends on the calculation assumptions as well as
the dimensions.

## Plot the cross section

The stator and rotor drawables are already in the same coordinate system.
Draw both in one viewport to see the gap, the stator winding zones coloured
by phase, and the relationship between the rotor cage and the interior
magnets. To regenerate the full set of book figures from the repository
root, enable the companion crate's `plot` feature and pass an output
directory:

```console
cargo run --locked --manifest-path book_examples/Cargo.toml --features plot --example plot -- figures
```

The [plotting example][plot-source] writes `figures/fls_364_v1.svg` using
one viewport for both streams of drawables. Run the command above in the
book repository; plotting is separate from the program you built here.

[plot-source]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/src/visualization.rs
