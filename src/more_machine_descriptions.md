# More machine descriptions

> **Optional:** You can skip either example or go straight to
> [saving and reloading the FLS-364 V1](serialization_and_deserialization.md).

The [FLS-364 V1](machine_description.md) combines a squirrel cage and
interior permanent magnets in the same rotor. Our next two examples
use one or the other: a rotary asynchronous motor with a squirrel cage
and a linear synchronous motor with permanent magnets.

Both examples are separate programs in the [book repository][examples].
Run the commands below from the repository root. You can leave your
FLS-364 V1 project as it is. We'll focus on the parts of each constructor
that differ from what we've already seen. In both examples, `mm` stands
for `Length::new::<millimeter>` and `database.read()` retrieves a material
by name. We'll see how that works on the [next page](serialization_and_deserialization.md#reusing-materials).

## Asynchronous motor: HEFIE2 112L-4

What could we do with the space occupied by the ferrite magnets if
we didn't need them? Compare the rotors of these two four-pole motors:

| FLS-364 V1 | HEFIE2 112L-4 |
| --- | --- |
| ![Shallow rotor slots above four V-shaped flux barriers](img/generated/fls_364_v1.svg) | ![Deep rotor slots tapering towards the shaft, without flux barriers or magnets](img/generated/hefie2.svg) |

Both have 36 stator slots and 28 rotor bars. The [HEFIE2 112L-4][hefie2]
has no flux barriers. Its rotor slots extend 17.93 mm into the core,
compared with just 6.79 mm in the FLS-364 V1. Notice how the slots get
narrower towards the shaft. The negative `slot_angle` gives us parallel
sides on each *tooth* between two adjacent slots.

```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_rotor_slot}}
```

How do we specify a bar that fits this profile? For the FLS-364 V1 we
gave the [rectangular copper bar](machine_description/wires.md#rotor-wire)
its own width and height. Here we cast the cage directly into the rotor
slots. A [`CastWire`][cast] needs only the conductor material: the
winding zone determines the cross section of the bar.

In the [complete constructor][hefie2-source] we first build the stator
with a single-layer, delta-connected winding of 42 turns per coil. We
can reuse its `RotCoreBuilder` for the rotor: both cores have two pole
pairs, a 165 mm stack of M800-50A electrical steel and `flux_barrier: None`.
We change the radii, the coil overhang and the slotted air-gap surface:

```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_rotor}}
```

```console
cargo run --locked --manifest-path book_examples/Cargo.toml --example hefie2
```

The stator bore radius is 51.5 mm. Subtracting the rotor radius of
51.25 mm gives the 0.250 mm clearance reported by the example. The
rotor slot fill factor is 100 %: in this model, aluminium occupies the
entire winding zone.

Unlike the FLS-364 V1, the HEFIE2 relies on currents induced in its cage
to produce torque in steady operation. What would happen to the current
induced by the fundamental field if the rotor reached synchronous speed?

## Linear SPM motor

Our second example is a linear synchronous motor with surface-mounted
permanent magnets (SPM). Its stator is a smooth core without slots. The
double-layer tooth-coil winding sits in the air gap, divided into twelve
zones, and is covered by a sleeve. The moving part, called the *rotor* in
stem, carries two block magnets side by side at each of its ten poles.

![Linear motor with a slotless stator, air-gap winding zones beneath a sleeve, two sleeves facing across the air gap and ten pairs of surface magnets on a smooth rotor core](img/generated/linear_spm.svg)

### Where do the coils go if there are no slots?

Our [constructor][linear-source] adapts the [linear example in
`stem_machine`][linear-example]. We start with a three-phase
[`ToothCoilWinding`][tooth-coil] with five pole pairs and 50 turns per
coil. Both cores have an axial length of 20 mm. Each assembly has a
2 mm thick sleeve made of glass-fibre reinforced polymer (GFRP).

Look at the `slots` field of the [`PlainAirGap`][plain-air-gap] below.
Here it divides the 200 mm wide stator into twelve pitches **without
cutting slots into the steel**. The winding occupies 60 % of each pitch,
so each 11 mm high winding zone is `0.6 × 200 mm / 12 = 10 mm` wide in
the direction of motion.

```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_stator}}
```

### How far apart are the assemblies?

The rotor carries no winding. We replace the stator's air-gap description
with a plain surface and mount a [`MagnetAssembly`][magnet-assembly] on it.
The two counts specify one block along the axial length and two side by
side per pole. We attach the magnets to the assembly rather than cutting
[flux barriers](machine_description/flux_barriers.md) into the core.

```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_rotor}}
```

The radii of two concentric rotary assemblies determine their clearance.
But we can move two flat assemblies closer together without changing
either of them. That's why [`LinMachine::new`][lin-machine] takes an
additional argument. Which of the [three air-gap widths](machine_description/assemblies.md#three-air-gap-widths)
should we supply?

![Detail of the linear SPM motor showing both smooth cores, the 11 mm winding, the 5 mm magnets and the two 2 mm sleeves separated by 2 mm of air.](img/generated/linear_spm_air_gaps.svg)

We pass the **geometric air gap**, the 2 mm clearance between the sleeves.
From one core to the other we cross the winding, both sleeves, the clearance
and the magnets: `11 + 2 + 2 + 2 + 5 = 22 mm`.

Notice how the stator sleeve bridges the spaces between adjacent coils.
Even though the winding covers only 60% of each pitch, its full 11 mm
height contributes to the core gap. Since neither core has slot openings,
the effective air gap is also 22 mm.

Run the example to check all three widths:

```console
cargo run --locked --manifest-path book_examples/Cargo.toml --example linear_spm
```

We've now described three machines in Rust. On the [next page](serialization_and_deserialization.md),
we'll return to the FLS-364 V1 and save its description for use in another
program.

[examples]: https://github.com/StefanMathis/stem_book/tree/main/book_examples
[hefie2]: https://docs.rs/crate/stem_machine/0.2.0/source/stem_test_database/src/RotMachine/HEFIE2%20112L-4.yaml
[hefie2-source]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/src/machines/hefie2.rs
[cast]: https://docs.rs/stem_wire/0.4.1/stem_wire/cast/struct.CastWire.html
[linear-source]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/src/machines/linear_spm.rs
[tooth-coil]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/tooth_coil/struct.ToothCoilWinding.html
[magnet-assembly]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/assembly/struct.MagnetAssembly.html
[linear-example]: https://docs.rs/stem_machine/0.2.0/stem_machine/#defining-electrical-machines
[lin-machine]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.LinMachine.html#method.new
[plain-air-gap]: https://docs.rs/stem_core/0.4.7/stem_core/air_gap/plain/struct.PlainAirGap.html
