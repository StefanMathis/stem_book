# More machine descriptions

> **Optional:** Both examples start from the [library we just built](refactoring_our_cargo_project.md).
> You can try either one, both or neither. You can also go straight to
> [serialisation](serialization_and_deserialization.md) or [Part II](physical_models.md).

The [FLS-364 V1](machine_description.md) combines a squirrel cage and
interior permanent magnets in the same rotor. Our next two examples
use one or the other: a rotary asynchronous motor with a squirrel cage
and a linear synchronous motor with permanent magnets.

We'll give each motor its own module in `src/machines` and its own
executable in `src/bin`. We'll reuse our copper and add the other
materials to `src/materials.rs`. Expand the folded code blocks to copy
the definitions into your project.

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

**Build step:** Append the two new materials to `src/materials.rs`.

<details>
<summary>Die-cast aluminium and M800-50A electrical steel</summary>

<!-- tutorial: add_materials hefie2 -->
```rust
{{#include ../book_examples/src/materials.rs:hefie2_materials}}
```

</details>

**Build step:** In `src/lib.rs`, add this line inside `pub mod machines`,
below `pub mod fls_364_v1;`:

<!-- tutorial: register hefie2 -->
```rust
pub mod hefie2;
```

Create `src/machines/hefie2.rs` with the following definitions. The stator
has a single-layer, delta-connected winding with 42 turns per coil.

<details>
<summary>Imports, stator winding and stator slot</summary>

<!-- tutorial: module hefie2 -->
```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_stator}}
```

</details>

**Build step:** Append the rotor slot to `src/machines/hefie2.rs`.
We can call this function `rotor_slot()` again because the other
`rotor_slot()` belongs to the `fls_364_v1` module.

<!-- tutorial: module hefie2 -->
```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_rotor_slot}}
```

How do we specify a bar that fits this profile? For the FLS-364 V1 we
gave the [rectangular copper bar](machine_description/wires.md#rotor-wire)
its own width and height. Here we cast the cage directly into the rotor
slots. A [`CastWire`][cast] needs only the conductor material: the
winding zone determines the cross section of the bar.

**Build step:** Append `build()` to `src/machines/hefie2.rs`. We can
reuse the stator's `RotCoreBuilder` for the rotor: both cores have two pole
pairs, a 165 mm stack of M800-50A electrical steel and `flux_barrier: None`.
We change the radii, the coil overhang and the slotted air-gap surface:

<!-- tutorial: module hefie2 -->
```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_build}}
```

**Build step:** Create `src/bin/hefie2.rs` and run it:

<!-- tutorial: bin hefie2 -->
```rust
{{#include ../book_examples/src/bin/hefie2.rs}}
```

```console
cargo run --bin hefie2
```

<!-- tutorial: output -->
```text
HEFIE2 112L-4: 36 stator slots, 28 rotor bars
Clearance: 0.250 mm
Rotor slot fill factor: 100 %
```

The stator bore radius is 51.5 mm. Subtracting the rotor radius of
51.25 mm gives the 0.250 mm clearance reported by the example. The
rotor slot fill factor is 100 %: in this model, aluminium occupies the
entire winding zone.

Unlike the FLS-364 V1, the HEFIE2 relies on currents induced in its cage
to produce torque in steady operation. What would happen to the current
induced by the fundamental field if the rotor reached synchronous speed?

### Which cage is more sensitive to current displacement?

Remember how the [rotor phase resistance](machine_description/windings.md#which-frequency-does-the-rotor-see)
of the FLS-364 V1 increased with frequency? What should we expect from
the much deeper rotor slots of the HEFIE2?

**Optional experiment:** Create `src/bin/compare_rotors.rs`. Both `build()`
functions return a `RotMachine`, so we can perform the same calculation
on both motors in a single loop. We'll divide each resistance by its DC
value to compare the relative increase at the same temperature.

<!-- tutorial: bin compare_rotors -->
```rust
{{#include ../book_examples/src/bin/compare_rotors.rs}}
```

```console
cargo run --bin compare_rotors
```

<!-- tutorial: output -->
```text
FLS-364 V1 at 20 °C
  0 Hz   97.03 µΩ  R/R_DC = 1.00
 50 Hz   98.48 µΩ  R/R_DC = 1.01
300 Hz  143.33 µΩ  R/R_DC = 1.48
HEFIE2 112L-4 at 20 °C
  0 Hz  105.42 µΩ  R/R_DC = 1.00
 50 Hz  120.66 µΩ  R/R_DC = 1.14
300 Hz  257.03 µΩ  R/R_DC = 2.44
```

At standstill on a 50 Hz supply, the fundamental field induces currents
at 50 Hz in both cages. At this frequency, the phase resistance has
already risen by about 14 % in the HEFIE2, compared with less than 2 %
in the FLS-364 V1. At 300 Hz, the HEFIE2's phase resistance is more
than twice its DC value.

How much of the difference can we attribute to slot depth alone? The
two cages also differ in bar profile, conductor material and end-ring
dimensions. The model accounts for current displacement in the bars
inside the stack, but the phase resistance also includes the end rings
and any bar overhang.

## Linear SPM motor

Our second example is a linear synchronous motor with surface-mounted
permanent magnets (SPM). Its stator is a smooth core without slots. The
double-layer tooth-coil winding sits in the air gap beneath a sleeve.
The moving part, called the *rotor* in
stem, carries two block magnets side by side at each of its ten poles.

![Linear motor with a slotless stator, air-gap winding zones beneath a sleeve, two sleeves facing across the air gap and ten pairs of surface magnets on a smooth rotor core](img/generated/linear_spm.svg)

### Where do the coils go if there are no slots?

Our constructor adapts the [linear example in
`stem_machine`][linear-example]. We start with a three-phase
[`ToothCoilWinding`][tooth-coil] with five pole pairs and 50 turns per
coil. Both cores are 10 mm high and have an axial length of 20 mm.
Each assembly has a 2 mm thick sleeve made of glass-fibre reinforced
polymer (GFRP).

**Build step:** Append the following materials to `src/materials.rs`.

<details>
<summary>GFRP, samarium–cobalt magnets and M330-35A electrical steel</summary>

<!-- tutorial: add_materials linear_spm -->
```rust
{{#include ../book_examples/src/materials.rs:linear_materials}}
```

</details>

**Build step:** Add this line inside `pub mod machines` in `src/lib.rs`:

<!-- tutorial: register linear_spm -->
```rust
pub mod linear_spm;
```

Create `src/machines/linear_spm.rs` with the following imports and winding
definition:

<details>
<summary>Imports and stator winding</summary>

<!-- tutorial: module linear_spm -->
```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_setup}}
```

</details>

**Build step:** Append `build()` to `src/machines/linear_spm.rs`.
Look at the `slots` field of the stator's [`PlainAirGap`][plain-air-gap].
Here it divides the 200 mm wide stator into twelve pitches **without
cutting slots into the steel**. The winding occupies 60 % of each pitch,
or `0.6 × 200 mm / 12 = 10 mm` in the direction of motion. The two
layers sit side by side, so each [winding zone](machine_description/cores.md#winding-zones)
is 5 mm wide and 5 mm high.

<!-- tutorial: module linear_spm -->
```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_build}}
```

The rotor carries no winding. We replace the stator's air-gap description
with a plain surface and mount a [`MagnetAssembly`][magnet-assembly] on it.
The two counts specify one block along the axial length and two side by
side per pole. We attach the magnets to the assembly rather than cutting
[flux barriers](machine_description/flux_barriers.md) into the core.

### How far apart are the assemblies?

The radii of two concentric rotary assemblies determine their clearance.
But we can move two flat assemblies closer together without changing
either of them. That's why [`LinMachine::new`][lin-machine] takes an
additional argument. Which of the [three air-gap widths](machine_description/assemblies.md#three-air-gap-widths)
should we supply?

![The 16 mm between the smooth cores comprise a 5 mm winding, two 2 mm sleeves separated by 2 mm of air and 5 mm magnets.](img/generated/linear_spm_air_gaps.svg)

We pass the **geometric air gap**, the 2 mm clearance between the sleeves.
From one core to the other we cross the winding, both sleeves, the clearance
and the magnets: `5 + 2 + 2 + 2 + 5 = 16 mm`.

Notice how the stator sleeve bridges the spaces between adjacent coils.
Even though the winding covers only 60 % of each pitch, its full 5 mm
height contributes to the core gap. Since neither core has slot openings,
the effective air gap is also 16 mm.

**Build step:** Create `src/bin/linear_spm.rs` and run it to check all
three widths:

<!-- tutorial: bin linear_spm -->
```rust
{{#include ../book_examples/src/bin/linear_spm.rs}}
```

```console
cargo run --bin linear_spm
```

<!-- tutorial: output -->
```text
Linear SPM: 24 stator winding zones, 20 surface magnets
Geometric air gap: 2.0 mm; core air gap: 16.0 mm; effective air gap: 16.0 mm
```

## Your own motor

Is there a motor you've always wanted to investigate? Try adding it to
your library. If it's a rotary motor with a squirrel cage, you can even
add its `build()` call to the array in `compare_rotors.rs` and see how
its cage compares with the other two.

On the [next page](serialization_and_deserialization.md), we'll return
to the FLS-364 V1 and save its description for use in another program.

[hefie2]: https://docs.rs/crate/stem_machine/0.2.0/source/stem_test_database/src/RotMachine/HEFIE2%20112L-4.yaml
[cast]: https://docs.rs/stem_wire/0.4.1/stem_wire/cast/struct.CastWire.html
[tooth-coil]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/tooth_coil/struct.ToothCoilWinding.html
[magnet-assembly]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/assembly/struct.MagnetAssembly.html
[linear-example]: https://docs.rs/stem_machine/0.2.0/stem_machine/#defining-electrical-machines
[lin-machine]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.LinMachine.html#method.new
[plain-air-gap]: https://docs.rs/stem_core/0.4.7/stem_core/air_gap/plain/struct.PlainAirGap.html
