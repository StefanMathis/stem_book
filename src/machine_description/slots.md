# Slots

A _slot_ is a cavity on the air-gap side of a magnetic core that accommodates
the conductors of a winding. In the [cross section of the FLS-364 V1](../machine_description.md),
you can see 36 slots evenly spaced around the stator bore and 28 around
the outer circumference of the rotor.

For now, we only need to describe the cross section of a single slot in
each core. This is what the [`Slot`][slot] trait represents. We'll specify
how often to repeat each profile and where to place it when we define the
[magnetic cores](cores.md).

The outline of a slot is defined in its local coordinate system, where the
air-gap edge lies at `y = 0` and the outline extends into the core along
positive `y`. The *top* is the air-gap side, where the slot opens between the
tooth tips, and the *bottom* is the side towards the yoke. Both profiles
below are drawn at the same scale.

| Stator slot | Rotor slot |
| --- | --- |
| ![Stator slot with a narrow opening and rounded corners](../img/generated/stator_slot.svg) | ![Shallower rotor slot with a narrow opening and straight-sided steps](../img/generated/rotor_slot.svg) |

We'll first construct both profiles using the
[`stem_slot`](https://crates.io/crates/stem_slot) crate. But what if none
of its predefined slot types can represent your geometry? In an
[optional extension](#defining-your-own-slot), we'll recreate the rotor
slot using our own type and compare the slot leakage coefficients obtained
from the two descriptions.

## Stator slot

For the stator we use a [`SemiTrapezoidSlot`][semi_trapezoid_slot].
There are several ways to dimension such a slot. One drawing might give
the widths at different heights, another the bottom width and the angle
between the slot sides.

For this reason, `stem_slot` provides several builder structs for the same
slot type. Choose the builder that matches your drawing, fill in its fields
and call `try_into()` to construct the slot. The conversion checks the
geometry and returns an error if, for example, the opening width is negative
or the outline intersects itself.

You'll encounter this pattern frequently throughout stem. Named fields
have another advantage: when several dimensions have the same `Length`
type, it's easy to swap two positional arguments without the compiler
noticing. With a builder, each value appears next to the name of the
dimension it describes.

For the FLS-364 V1 stator, we use
[`SemiTrapezoidWithoutSlopesBuilder`][without_slopes_builder].
The name refers to the absence of sloped transitions at the top and bottom
of the slot. The side walls themselves are inclined.

Why is `slot_angle` set to 10°? The angle between the two walls matches
the angular slot pitch of our 36-slot stator: `360° / 36 = 10°`. When we
place two adjacent slots around the bore, their facing walls are parallel.
The tooth between them therefore has a constant width along its straight
sides. The builder expects the angle in radians, hence `to_radians()`.

**Build step:** Append `stator_slot()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_slot}}
```

**Optional experiment:** The stator slot has a rectangular opening 2 mm
wide and 0.75 mm high. While `area()` returns the total cross-sectional
area of the slot, `winding_area()` excludes the opening. The two values
should therefore differ by `2 × 0.75 = 1.50 mm²`.

Replace only `main` and run `cargo run`:

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:slot_area}}
```

<!-- tutorial: output -->
```text
Stator slot: 132.31 mm², of which 130.81 mm² is winding area
```

## Rotor slot

For the rotor slot, we use a different builder for the same
`SemiTrapezoidSlot` type. The
[`SemiTrapezoidWidthsAndHeightsBuilder`][widths_and_heights_builder]
specifies the widths at the junctions of the profile and the heights of
the sections between them. For example,
`side_height` is the 5.54 mm height of the main side section; `top_height` and
`opening_height` describe separate sections near the air gap. With zero
`bottom_height` and equal bottom and bottom-side widths, there is no bottom
slope.

**Build step:** Append `rotor_slot()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_slot}}
```

Both builders set `consider_tooth_tip_leakage` to `true`. This includes
the tooth-tip contribution in the winding's slot leakage calculation.
The flag affects neither the slot geometry nor the winding-region
coefficient we'll calculate below.

## Defining your own slot

If none of the predefined slot types fits your motor, you can implement the
[`Slot`][slot] trait for your own type.

In this **optional extension**, we'll recreate the rotor slot with a custom
type and verify that both descriptions yield the same slot leakage
coefficient. If you'd like to skip the extension, continue with the
[closing thoughts](#closing-thoughts).

### Trait implementation

Although `Slot` provides numerous methods for geometric and electromagnetic
calculations, we only need to implement three of them for our rotor slot:
`opening_width`, `opening_height` and `outline`.

Append the following block to `src/main.rs` alongside `rotor_slot()`.

<!-- tutorial: extension -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1/custom_slot.rs:custom_slot}}

{{#include ../../book_examples/src/machines/fls_364_v1/custom_slot.rs:custom_slot_impl}}
```

The outline starts at the left edge of the opening and follows the numbered
points down the left wall, across the bottom and back up the right wall. The
opening between points 8 and 1 is left unconnected. The outline follows
the clockwise order specified by `Slot` in its local coordinate system.
It appears counterclockwise in the drawing because the positive `y` axis
points downwards.

The coordinates in `points_mm` are in millimetres; `Polysegment` expects
metres. `Cow::Owned` returns the outline we just constructed. A slot that
stores its outline internally can return `Cow::Borrowed` instead.

| Outline in point order | Winding region and partial area |
| --- | --- |
| ![Points 1 to 8 trace the slot clockwise in local coordinates, with positive y pointing into the core](../img/generated/custom_slot.svg) | ![A horizontal cut of width s(u) lies a distance u above the slot bottom. The orange region below it has area A(u).](../img/generated/slot_leakage.svg) |

### Comparing the slot leakage coefficients

When a current passes through a conductor inside a slot, it creates a
magnetic field. Part of the magnetic flux crosses the slot from one tooth
to the other and closes through the surrounding core without crossing the
air gap. We call this portion of the flux slot leakage flux.

If the current changes over time, the resulting change in flux linkage
induces a voltage that opposes the change in current, in accordance with
Lenz's law. For a single winding layer, the contribution of the winding
region to the slot leakage inductance is given by:[^slot-leakage]

<math display="block" aria-label="L sub s equals mu nought times the axial core length times the square of the number of turns in the layer times lambda sub s">
  <msub><mi>L</mi><mi>s</mi></msub><mo>=</mo>
  <msub><mi>μ</mi><mn>0</mn></msub>
  <mspace width="0.2em"></mspace>
  <msub><mi>l</mi><mi mathvariant="normal">ax</mi></msub>
  <mspace width="0.2em"></mspace>
  <msubsup><mi>w</mi><mi mathvariant="normal">sp</mi><mn>2</mn></msubsup>
  <mspace width="0.2em"></mspace>
  <msub><mi>λ</mi><mi>s</mi></msub>
</math>

Here μ₀ is the vacuum permeability, *l*<sub>ax</sub> is the axial length
of the core and *w*<sub>sp</sub> is the number of turns in the layer.
The dimensionless coefficient *λ*<sub>s</sub> captures the influence of the
slot geometry. stem accounts for slot-opening and tooth-tip leakage separately.

The rotor cage of the FLS-364 V1 has one bar per slot. We therefore model
the winding region as a single layer ([`CoilLayout::Single`][coil-layout]).
Layers are numbered from zero, so we pass `0` as the layer index.

**Optional experiment:** Let's compare the coefficients for
`SemiTrapezoidSlot` and `CustomRotorSlot`. Replace only `main` with the
following and run `cargo run`:

<!-- tutorial: extension_experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:slot_leakage}}
```

<!-- tutorial: output -->
```text
Predefined slot: 0.331097
Custom slot:     0.331097
```

Note that we didn't implement this functionality for `CustomRotorSlot`. Both
slot types use the same default implementation of
[`self_inductance_leakage_coefficient`][leakage] provided by `Slot`. The six
decimal places show how closely the two descriptions agree, not the accuracy of
the underlying algorithm.

Try narrowing the slot bottom by changing the `x` coordinates of points 4
and 5 to `-3.00` and `3.00`. Run the comparison again. Only the custom
slot's coefficient changes. Restore `-3.38` and `3.38` before trying the
[same profiles in the rotor core](cores.md#rotor-core).

### From slot geometry to leakage coefficient

For a single winding layer, stem calculates the leakage coefficient directly
from the slot outline by numerically evaluating the following integral:[^slot-leakage]

<math display="block" aria-label="Lambda sub s equals the integral from zero to h of the square of A of u over A, divided by s of u, with respect to u">
  <msub><mi>λ</mi><mi>s</mi></msub><mo>=</mo>
  <msubsup><mo>∫</mo><mn>0</mn><mi>h</mi></msubsup>
  <msup>
    <mrow><mo>(</mo><mfrac><mrow><mi>A</mi><mo>(</mo><mi>u</mi><mo>)</mo></mrow><mi>A</mi></mfrac><mo>)</mo></mrow>
    <mn>2</mn>
  </msup>
  <mfrac><mn>1</mn><mrow><mi>s</mi><mo>(</mo><mi>u</mi><mo>)</mo></mrow></mfrac>
  <mspace width="0.2em"></mspace><mi mathvariant="normal">d</mi><mi>u</mi>
</math>

The distance `u` is measured from the slot bottom towards the air gap,
opposite to the local `y` direction. At each cut, `s(u)` is the slot width and
`A(u)` is the area below the cut. `A` is the whole winding area (both shaded
regions) and `h` is its height (in this particular case `6.79 − 0.75 = 6.04 mm`).

If the current density is uniform throughout the layer, the area ratio
`A(u)/A` represents the fraction of the total current carried by the
orange region in the drawing. This is the current enclosed
by a field line crossing the slot at height `u` and returning through the
core. The model assumes that the field lines cross the slot horizontally
and that the core permeability is much greater than that of air.

When designing a new profile, check the assumptions of the default
methods. For example, an outline that is asymmetric about the `y` axis
requires its own implementation of [`Slot::slices`][slices].

## Closing thoughts

We've seen how different builders allow us to construct the same slot type
from different sets of geometric parameters.

The optional extension demonstrates how easy it is to define a custom slot by
describing its opening and outline. Later, we'll be able to use the same custom
slot in the [rotor core](cores.md#rotor-core). The same approach extends to
other component traits such as [`Magnet`][magnet], [`Wire`][wire] and
[`Winding`][winding]. stem makes no distinction between predefined types and
your own.

On the next page, we'll explore another feature of the rotor core that
you can customize: its [interior magnets and flux barriers](flux_barriers.md).

[^slot-leakage]: G. Müller, K. Vogt and B. Ponick, *Berechnung elektrischer Maschinen*, 6th edition, Wiley-VCH, Weinheim, 2008, § 3.5.2.1. Equation (3.5.12) gives the integral for *λ*<sub>s</sub> and Eq. (3.5.13) gives the leakage inductance *L*<sub>s</sub>.

[coil-layout]: https://docs.rs/stem_types/0.1.0/stem_types/enum.CoilLayout.html
[slot]: https://docs.rs/stem_slot/0.5.5/stem_slot/slot/trait.Slot.html
[leakage]: https://docs.rs/stem_slot/0.5.5/stem_slot/slot/trait.Slot.html#method.self_inductance_leakage_coefficient
[semi_trapezoid_slot]: https://docs.rs/stem_slot/0.5.5/stem_slot/semi_trapezoid/struct.SemiTrapezoidSlot.html
[without_slopes_builder]: https://docs.rs/stem_slot/0.5.5/stem_slot/semi_trapezoid/struct.SemiTrapezoidWithoutSlopesBuilder.html
[widths_and_heights_builder]: https://docs.rs/stem_slot/0.5.5/stem_slot/semi_trapezoid/struct.SemiTrapezoidWidthsAndHeightsBuilder.html
[slices]: https://docs.rs/stem_slot/0.5.5/stem_slot/slot/trait.Slot.html#method.slices
[magnet]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/magnet/trait.Magnet.html
[wire]: https://docs.rs/stem_wire/0.4.1/stem_wire/wire/trait.Wire.html
[winding]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html
