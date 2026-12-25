# Assembling and inspecting the machine

The last construction step combines the two [assemblies](assemblies.md).
`RotMachine::new` assigns the stator and rotor roles from the order of the
arguments. The geometry must provide one inner and one outer assembly with
positive clearance; in the FLS-364 V1 the stator is the outer assembly.
The rotor and stator must both have two pole pairs in this example.
Their slot counts, 28 and 36, do not have to agree with each other.

`build()` calls the `build_assemblies()` function from the
[previous page](assemblies.md).

**Build step:** Append `build()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:machine}}
```

## Three air-gap widths

The same cross section gives three useful distances:

| Method | Meaning | FLS-364 V1 |
| --- | --- | ---: |
| `geometric_air_gap()` | Physical clearance between the facing assembly surfaces | 0.600 mm |
| `core_air_gap()` | Distance between the nominal air-gap surfaces of the magnetic cores | 0.600 mm |
| `effective_air_gap()` | Core gap corrected for the reduction in magnetic permeance caused by slotting | about 0.683 mm |

There are no sleeves or surface magnets in the gap, so the two geometric
distances coincide: `55.0 mm − 54.4 mm = 0.600 mm`. Adding a sleeve or
surface magnet in the gap can reduce the physical clearance without
changing the core radii. For the effective gap, stem multiplies the core
gap by the Carter factors of the stator and rotor. The correction
represents the effect of slotting on permeance; it does not alter the
geometry or the manufacturing clearance.

## Evaluate properties

With `MachineExt` and `AssemblyExt` in scope, you can query the whole
machine or either assembly from the same description. For the resistance
of the first stator phase, pass phase number `1`; phase numbering is
one-based even though the slot fill functions use zero-based slot indices.
`resistance` returns a `VarQuantity`: supply the winding temperature when
evaluating it and request the numerical result in ohms.

**Build step:** Replace your current `main` with the finished
one below and run `cargo run`.
Keep the imports, constants and all the construction functions in the same
file.

<!-- tutorial: main -->
```rust
{{#include ../../book_examples/examples/fls_364_v1.rs:main}}
```

The phase resistance increases from 1.0157 Ω at 20 °C to 1.4148 Ω at
120 °C. This follows from the [copper law](materials.md#copper-from-a-reference-value-to-a-temperature-law)
applied to the same conductor geometry. The companion tests also check
the following properties:

| Property | Result |
| --- | ---: |
| Mass of the stator and rotor assemblies | 25.599 kg |
| Rotor moment of inertia about the axis of rotation | 0.017106 kg·m² |
| Mass of the interior magnets | 1.3068 kg |
| Stator phase leakage inductance | approximately 7.555 mH |

The mass covers the parts included in the two descriptions, while the
moment of inertia is that of the rotor alone. The leakage inductance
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
