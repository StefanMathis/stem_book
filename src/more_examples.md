# More examples

On this page, you'll find examples of how to describe different types of
electrical machines using stem. Each example builds on our
[refactored Cargo project](refactoring_our_cargo_project.md) and can be
followed independently. All examples are optional; the remainder of the
book assumes no knowledge of them.

- [Asynchronous motor](#asynchronous-motor)
- [Linear SPM motor](#linear-spm-motor)

Each example follows the same pattern. We define any additional materials,
construct the stator and rotor assemblies and finally combine them into a
machine. Familiar code is collapsed by default (▶).

## Asynchronous motor

### Machine description

The [HEFIE2 112L-4][hefie2] is the asynchronous motor from which the
FLS-364 V1 was derived. Both machines have 36 stator slots, 28 rotor
slots and four poles. They also share the same stator and rotor yoke
radii and axial length.

Compare their cross sections:

| FLS-364 V1 | HEFIE2 112L-4 |
| --- | --- |
| ![Shallow rotor slots above four V-shaped flux barriers](img/generated/fls_364_v1.svg) | ![Deep rotor slots tapering towards the shaft, without flux barriers or magnets](img/generated/hefie2.svg) |

Notice how much deeper the rotor slots of the HEFIE2 are. Unlike the
rotor of the FLS-364 V1, the HEFIE2's rotor has neither permanent magnets
nor flux barriers.

**Build step:** Append two new material definitions to `src/materials.rs`:
die-cast aluminium for the squirrel cage and M800-50A electrical steel
for both cores.

<details>
<summary>Die-cast aluminium and M800-50A electrical steel</summary>

<!-- tutorial: add_materials hefie2 -->
```rust
{{#include ../book_examples/src/materials.rs:hefie2_materials}}
```

</details>

**Build step:** Add `pub mod hefie2;` inside `pub mod machines` in
`src/lib.rs`. Create `src/machines/hefie2.rs` with the imports and the
complete stator assembly. The stator has a single-layer, delta-connected
winding with 42 turns per coil.

<details>
<summary>Stator: imports, winding, slot, core and assembly</summary>

<!-- tutorial: module hefie2 -->
```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_stator}}
```

</details>

For the cage of the FLS-364 V1, we used a
[rectangular copper bar](machine_description/wires.md#rotor-wire). In the
HEFIE2, the aluminium is cast directly into the rotor slots.

To describe such a bar, we use [`CastWire`][cast]. All we need to specify
is the conductor material. The winding zone determines the cross section
of the bar.

Like the [`SffWire`][sff] we encountered earlier, `CastWire` therefore
requires the winding zone area to calculate its resistance. Unlike `SffWire`,
however, `CastWire` doesn't require us to specify a slot fill factor.
Can you guess what it is?

**Build step:** Append the rotor assembly to `src/machines/hefie2.rs`.

<details>
<summary>Rotor: slot, cast aluminium cage, core and assembly</summary>

<!-- tutorial: module hefie2 -->
```rust
{{#include ../book_examples/src/machines/hefie2.rs:hefie2_rotor}}
```

</details>

**Build step:** Append `build()` to `src/machines/hefie2.rs` to combine
the two assemblies. Both cores share the same definition of M800-50A.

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
Geometric air gap: 0.250 mm
Rotor slot fill factor: 100 %
```

The stator bore radius is 51.5 mm. Subtracting the rotor radius of
51.25 mm gives the 0.250 mm geometric air gap reported by the example. The
rotor slot fill factor is 100 %: in this model, aluminium occupies the
entire winding zone.

Unlike the FLS-364 V1, the HEFIE2 relies on currents induced in its cage
to produce torque in steady operation. What would happen to the current
induced by the fundamental field if the rotor reached synchronous speed?

### Current displacement

Given the depth of the HEFIE2's rotor slots, we'd expect
[current displacement](machine_description/windings.md#current-displacement)
to increase the rotor resistance considerably at standstill. Why would
we deliberately design a rotor that way?

When starting an asynchronous motor directly from the grid, increasing
the rotor resistance can increase the starting torque up to a certain
limit. This can help the motor accelerate under load. During normal
operation at low slip, however, we'd like to keep the rotor resistance
low to minimise losses.

Remember how the
[rotor current frequency](machine_description/windings.md#which-frequency-does-the-rotor-see)
drops as the rotor approaches synchronous speed? A deep bar lets us take
advantage of this change. At standstill, current crowds towards the air
gap. At low slip, it spreads more evenly over the bar's cross section.

How much more pronounced is this effect in the deep rotor slots of the
HEFIE2 than in the shallow ones of the FLS-364 V1?

**Optional experiment:** Create `src/bin/compare_rotors.rs`. Both `build()`
functions return a `RotMachine`, so we can perform the same calculation
on both motors in a single loop. We'll divide each resistance by its DC
value to compare the relative increase at the same temperature.

We'll also calculate the [resistance correction factor](machine_description/windings.md#current-displacement)
*k*<sub>r</sub> for the part of the bar inside the stack. The rotor
core provides a [`CurrentDisplacementCalculator`][calculator] based on
the slot profile. We use [`wire_at()`][wire-at] to get the first bar's
material. For now, leave **A** active and **B** commented out.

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
  0 Hz   97.03 µΩ  R/R_DC = 1.00  k_r = 1.00
 50 Hz   98.48 µΩ  R/R_DC = 1.01  k_r = 1.02
300 Hz  143.33 µΩ  R/R_DC = 1.48  k_r = 1.58
HEFIE2 112L-4 at 20 °C
  0 Hz  105.42 µΩ  R/R_DC = 1.00  k_r = 1.00
 50 Hz  120.66 µΩ  R/R_DC = 1.14  k_r = 1.17
300 Hz  257.03 µΩ  R/R_DC = 2.44  k_r = 2.65
```

At standstill on a 50 Hz supply, the fundamental field induces currents
at 50 Hz in both cages. At this frequency, the phase resistance has
already risen by about 14 % in the HEFIE2, compared with less than 2 %
in the FLS-364 V1. These resistances alone don't tell us which motor
develops more starting torque.

The difference between the cages is even more pronounced at 300 Hz.
That's the rotor current frequency we found for the
[fifth and seventh spatial harmonics](machine_description/windings.md#which-frequency-does-the-rotor-see)
at synchronous speed.

Why is *k*<sub>r</sub> larger than `R/R_DC`? At 300 Hz, the resistance
of the HEFIE2 bar inside the stack is 2.65 times its DC value, whereas
the phase resistance is only 2.44 times its DC value. The phase resistance
also includes the contributions of the end rings and any bar overhang.
In this model, those contributions don't change with frequency.

**Optional experiment:** The HEFIE2 has deeper slots, but its bars are
also made of aluminium rather than copper. What happens to *k*<sub>r</sub>
if we assume copper for both slot profiles?

The calculator needs two material properties: the electrical conductivity
σ (`conductivity`) and the relative permeability μ<sub>r</sub> (`mu_r`).
We obtain the conductivity by taking the reciprocal of the electrical
resistivity. We can change both inputs without modifying either machine
description.

In `src/bin/compare_rotors.rs`, comment out the three `let` statements
under **A** and uncomment the single `let` statement under **B**. The
calculator now uses the properties of copper at 20 °C for both rotors.

Run `cargo run --bin compare_rotors` again. Compare the last column only:
the phase resistances still use the original cages. Does using copper for
both rotors increase or decrease the difference between the correction
factors? Can we now attribute the difference to slot depth alone?

Afterwards, uncomment the three statements under **A** and comment out
the one under **B**.

## Linear SPM motor

### Machine description

Our second example is a hypothetical linear synchronous motor with
surface-mounted permanent magnets (SPM). In contrast to the slotted cores
discussed so far, both cores are smooth. The stator carries an
_air-gap winding_, in our case a double-layer tooth-coil winding with twelve “slots”.
The moving part, called the *rotor* in stem, carries two block magnets
side by side at each of its ten poles.

![Linear motor with a slotless stator, air-gap winding zones beneath a sleeve, two sleeves facing across the air gap and ten pairs of surface magnets on a smooth rotor core](img/generated/linear_spm.svg)

The orange rectangles show two sleeves made of glass-fibre reinforced
polymer (GFRP). One holds the winding against the stator core and the other
holds the magnets against the rotor core. In some machines, the sleeves
also protect the winding and magnets from the medium in the air gap,
such as a chemically aggressive liquid.

We'll reuse the copper, M270-50A electrical steel and NMF-12J ferrite
from the FLS-364 V1. Only the sleeves need a new material.

**Build step:** Append the GFRP definition to `src/materials.rs`.

<details>
<summary>Glass-fibre reinforced polymer (GFRP)</summary>

<!-- tutorial: add_materials linear_spm -->
```rust
{{#include ../book_examples/src/materials.rs:gfrp}}
```

</details>

A tooth-coil winding on a core without teeth? And twelve slots in a
slotless stator?

Remember that the winding describes how the coil sides are connected,
whereas the core determines where they're placed. We can therefore use
a [`ToothCoilWinding`][tooth-coil] even if there are no physical teeth
around which to wind the coils.

**Build step:** Add `pub mod linear_spm;` inside `pub mod machines` in
`src/lib.rs`. Create `src/machines/linear_spm.rs` with the imports and
the complete stator assembly.

<!-- tutorial: module linear_spm -->
```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_stator}}
```

With `slots: 12`, [`PlainAirGap`][plain-air-gap] divides the 200 mm wide
stator surface into twelve slot pitches without cutting slots into the
steel. We set `winding_coverage` to 0.6, so the winding occupies 60 % of
each pitch, or `0.6 × 200 mm / 12 = 10 mm` in the direction of motion.
The two layers sit side by side ([`CoilLayout::DoubleHorizontal`][coil-layout]),
so each [winding zone](machine_description/cores.md#winding-zones) is
5 mm wide. We set `air_gap_winding_height` to 5 mm as well.

Can you spot all 24 winding zones in the illustration? There are eleven
pairs and a single zone at either end of the stator. With
`starts_in_slot_middle: true`, the stator starts halfway through the
first slot. Its two coil sides therefore appear at opposite ends of the
stator.

For the FLS-364 V1, the flux barrier determined the width and thickness of
the [interior magnets](machine_description/cores.md#winding-zones-and-interior-magnets),
while the core determined their axial length. Here we mount the magnets
directly on the surface of the rotor core. We'll use a
[`BlockMagnet`][block-magnet] to define the geometry of one magnet and a
[`MagnetAssembly`][magnet-assembly] to describe how we arrange identical
magnets to form a pole.

**Build step:** Append the rotor assembly to `src/machines/linear_spm.rs`.

<!-- tutorial: module linear_spm -->
```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_rotor}}
```

Each magnet spans the entire axial length of the core, so we set
`num_axial` to 1. The tangential direction here is the direction of
motion. With `num_tangential` set to 2, we place two magnets side by
side in that direction. With ten poles, we should have twenty magnets
in total.

Could we fit another magnet alongside those two? We'll
[put this to the test](#will-the-magnets-fit) once we've finished
constructing our machine.

**Build step:** Append `build()` to `src/machines/linear_spm.rs` to combine
the two assemblies. Both use the same electrical steel and identical sleeves.

<!-- tutorial: module linear_spm -->
```rust
{{#include ../book_examples/src/machines/linear_spm.rs:linear_build}}
```

Did you notice the extra length argument `mm(2.0)` in the call to
[`LinMachine::new`][lin-machine]? Why didn't we need to specify a
length when we called [`RotMachine::new`][rot-new]?

### Air-gap widths

In a rotary machine, the radii of the stator and rotor assemblies determine
the [geometric air gap](machine_description/assemblies.md#three-air-gap-widths).
In a linear machine, however, we can move the two assemblies closer together
or further apart without changing either of them. We therefore need to
specify the geometric air gap explicitly. In our example, we chose `mm(2.0)`.

Unlike the FLS-364 V1, the linear motor has several components between
its magnetic cores:

![The 16 mm between the smooth cores comprise a 5 mm winding, two 2 mm sleeves separated by 2 mm of air and 5 mm magnets.](img/air_gap_widths.svg)

The core air gap is the sum of the winding height, the magnet height,
the thicknesses of both sleeves and the geometric air gap:

`5 + 2 + 2 + 2 + 5 = 16 mm`

Since both cores are smooth, their
[Carter factors](machine_description/assemblies.md#effective-air-gap) are both
one. The effective air gap is therefore also 16 mm.

**Build step:** Let's check our predictions. Do we have 24 winding zones,
20 surface magnets and the three air-gap widths we calculated above?
Create `src/bin/linear_spm.rs` and run it:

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
Magnet shapes in cross section: 20; total magnet mass: 79.2 g
Geometric air gap: 2.0 mm; core air gap: 16.0 mm; effective air gap: 16.0 mm
```

### How many magnets can you see?

Did you notice that we obtained the number 20 twice? What exactly did we count?

[`num_surface_magnets()`][magnet-count] counts the individual magnets on the
rotor, whereas [`surface_magnets(false)`][magnet-shapes] gives us their shapes
in the cross section. We pass `false` to count each shape as a whole rather
than splitting it into its north and south halves.

**Optional experiment:** What if we replace each 20 mm long magnet with
two 10 mm long magnets placed end to end in the axial direction? Before
running the program, predict which of the two counts will change. What
will happen to the [total magnet mass][magnet-mass]?

In `magnet_assembly()` in `src/machines/linear_spm.rs`, change `num_axial`
from `NonZeroUsize::new(1)` to `NonZeroUsize::new(2)`. We already divide
the axial length of the core by `num_axial` to get the length of each
magnet, so that's the only change we need. Run `cargo run --bin linear_spm`
again and compare the first two lines with the original output.

The rotor now carries 40 magnets, but a cross section through either
half of the rotor still shows just 20. Since we haven't left any gaps
between the segments, the same 79.2 g of ferrite now forms twice as many
blocks. Could you tell the two rotors apart from the illustration alone?

Restore `num_axial` to `NonZeroUsize::new(1)` afterwards.

### Will the magnets fit?

**Optional experiment:** The pole pitch is `200 mm / 10 = 20 mm`. What
happens if we try to fit three 8 mm wide magnets side by side per pole?
At what stage of construction can stem detect the problem?[^magnet-fit]

In `magnet_assembly()` in `src/machines/linear_spm.rs`, change
`num_tangential` from `NonZeroUsize::new(2)` to `NonZeroUsize::new(3)`.
Run `cargo run --bin linear_spm` again. Look for the two components
named in the error message. Afterwards, restore `num_tangential` to
`NonZeroUsize::new(2)` and rerun the program.

[^magnet-fit]: Three magnets form a valid `MagnetAssembly` on their own.
    Only when [`LinAssembly::new`][lin-assembly] places them on this core
    does the pole pitch come into play. Each group spans 24 mm, so surface
    magnets on adjacent poles overlap by 4 mm.

[coil-layout]: https://docs.rs/stem_types/0.1.0/stem_types/enum.CoilLayout.html#variant.DoubleHorizontal
[hefie2]: https://docs.rs/crate/stem_machine/0.2.0/source/stem_test_database/src/RotMachine/HEFIE2%20112L-4.yaml
[cast]: https://docs.rs/stem_wire/0.4.1/stem_wire/cast/struct.CastWire.html
[sff]: https://docs.rs/stem_wire/0.4.1/stem_wire/sff/struct.SffWire.html
[calculator]: https://docs.rs/stem_slot/0.5.5/stem_slot/current_displacement/struct.CurrentDisplacementCalculator.html#method.eval
[wire-at]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.wire_at
[tooth-coil]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/tooth_coil/struct.ToothCoilWinding.html
[block-magnet]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/block/struct.BlockMagnet.html
[magnet-assembly]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/assembly/struct.MagnetAssembly.html
[magnet-count]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#tymethod.num_surface_magnets
[magnet-shapes]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.surface_magnets
[magnet-mass]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#tymethod.surface_magnets_mass
[lin-assembly]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.LinAssembly.html#method.new
[lin-machine]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.LinMachine.html#method.new
[rot-new]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.RotMachine.html#method.new
[plain-air-gap]: https://docs.rs/stem_core/0.4.7/stem_core/air_gap/plain/struct.PlainAirGap.html
