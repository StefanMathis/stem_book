# Windings

A winding specifies which conductors go in which slots and how they are
connected. It can be defined before giving those slots a physical shape.
In the FLS-364 V1 the stator windings connect to the three supply phases.
The rotor cage is a separate circuit, closed by the end rings.

## Distributed stator winding

The stator has 36 slots, four poles and three phases. That gives
`36 / (4 × 3) = 3` slots per pole per phase. It is a single-layer winding:
each occupied slot has one coil side. The two sides of a full-pitch coil
are separated by one pole pitch, or nine slot pitches in this motor.

`WindingTableConstructor::Tingley` generates the slot assignments.
A winding table indexes slots and layers from zero, while phase numbers
start at one. An entry such as `-2` identifies a coil side of phase 2
with negative polarity; `0` denotes an empty zone. The polarity
distinguishes opposite conductor directions for the same phase. The
[assembly plot](assemblies.md) shows the phases in different colours
and marks the polarity of their winding zones.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_winding}}
```

Each coil has 30 turns made from the five-strand wire. There is one
current path through the coils of each phase (`parallel_paths = 1`);
the three phases are connected in star. The `coil_throw_reduction` and
`zone_shift` parameters are for double-layer layouts and are ignored
here. With no end-winding half-turn length override, the winding uses
its built-in length estimate. The end-winding leakage coefficient is
an input to the leakage estimate rather than an additional dimension.

## Squirrel-cage rotor winding

The cage has one copper bar in each of the 28 rotor slots. Two end rings
connect the bars, one at each end of the core. Their cross sections are
described by an axial width of 11 mm and a radial height of 11.2 mm.
The given pole-pair count matches the rotor core and the stator winding;
it does not imply that the bars are grouped into separately wired phases.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_winding}}
```

With `consider_current_displacement: true`, the resistance and slot leakage
calculations for the rotor bars can account for the effect of electrical
frequency on current distribution in the bar. The setting does not change
the bar cross section. The [assembly](assemblies.md) brings the bar and
coil definitions together with the geometry of their slots.

**Optional experiment:** Replace only `main` and run `cargo run` to print
the stator winding table. Passing `true` shows the full table rather than
only its repeating part.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:winding_table}}
```
