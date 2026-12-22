# Wires

A wire describes the conductor material and cross section for a turn or a
cage bar. The winding will specify how many turns or bars there are and
how they are connected. The same copper description supplies density and
temperature-dependent resistivity to both the stator strands and the
rotor bars.

## Stator: five strands per turn

Each turn contains two solid copper strands of 0.67 mm diameter and three
of 0.71 mm diameter. In `RoundWire::new`, those are the **bare conductor**
diameters. The inner diameter is zero for a solid conductor. Insulation
thickness is specified separately and adds to the radius on both sides
when calculating the insulated diameter.

`WireGroup` records a strand geometry and its multiplicity. Combining the
groups into a `StrandedWire` lets stem sum the conductor areas and the
insulated strand areas separately. The former is relevant to resistance;
the latter is used in the overall [slot fill factor](assemblies.md#inspect-slot-fill).
It does not describe the exact packing of the strands in the slot.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_wire}}
```

The five strands conduct in parallel **within each turn**. This is
independent of the number of [parallel winding paths](windings.md#distributed-stator-winding),
which describes how the coils of a phase are connected.

## Rotor: rectangular cage bar

The rotor bar has a 5.5 mm high by 6.7 mm wide copper cross section. The
insulation thickness is zero, so the overall and conductor areas are both
36.85 mm². `RectangularWire` describes this cross section; the bar length
and the geometry of the end rings are accounted for when the cage is
combined with its core.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_bar}}
```

**Optional experiment:** Replace only `main` and run `cargo run` to
calculate the two bar areas. There is no insulation on the bar, so both
values are 36.85 mm².

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:bar_area}}
```
