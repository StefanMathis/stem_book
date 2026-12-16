# Slots

A slot describes the cross section of **one** cavity in a core. Its outline
sets both the shape cut out of the core and the space available to the
winding. The [core](cores.md) will place and repeat this profile around its
air-gap surface. At this stage the profile has no radius or slot index.

In the slot's local coordinate system, the air-gap edge lies at `y = 0`,
and the outline extends into the core along positive `y`. The *top* is the
air-gap side, where the slot opens between the tooth tips, and the *bottom*
is the side towards the yoke. The opening is part of the outline but is
distinct from the winding area used to calculate the fill factors in this
example.

The profiles are drawn at the same scale in their local coordinates. The
slot openings are at the top of both views, on the air-gap side.

| Stator slot | Rotor slot |
| --- | --- |
| ![Stator slot with a narrow opening and rounded corners](../img/generated/stator_slot.svg) | ![Shallower rotor slot with a narrow opening and straight-sided steps](../img/generated/rotor_slot.svg) |

## Stator slot: dimensions and a side angle

The stator profile has a 2 mm wide, 0.75 mm high opening and a total height
of 17.75 mm. The drawing data give the bottom width, the angle **between**
the slot sides, and the corner radii. `SemiTrapezoidWithoutSlopesBuilder`
uses those dimensions to determine the profile with no separate sloped
transitions at the top and bottom. The side walls can still be inclined.
The Rust builder takes the angle in radians, hence `to_radians()`.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:stator_slot}}
```

## Rotor slot: widths at successive heights

The rotor slot has a 1.5 mm wide opening and a 6.76 mm wide bottom.
`SemiTrapezoidWidthsAndHeightsBuilder` specifies widths at the junctions of
the profile and the heights of the sections between them. For example,
`side_height` is the 5.54 mm height of the main side section;
`top_height` and `opening_height` describe separate sections near the
air gap. With zero `bottom_height` and equal bottom and bottom-side
widths, there is no bottom slope.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:rotor_slot}}
```

Both builders convert to `SemiTrapezoidSlot`. Choose the builder that
corresponds to the dimensions on your drawing. The conversion validates
the geometry (for example, the opening height must be smaller than the total
height). The `consider_tooth_tip_leakage` flag enables a contribution in
the slot leakage calculation; it does not change the drawn outline.

**Optional experiment:** To see how much area the opening accounts for,
replace only `main` and run `cargo run`. The winding area excludes the
opening.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:slot_area}}
```

## Defining your own slot

What if none of the builders fits your drawing? Implement [`Slot`][slot]
for your own type. You supply the opening width, opening height and
outline. From those three inputs, stem can even calculate a **slot leakage
coefficient**.

**Optional extension:** Let's describe the FLS-364 V1 rotor slot a second
way so we can compare the results directly. Append the following block to
`src/main.rs` alongside `rotor_slot()`. You can skip this section and
continue with [Interior magnets and flux barriers](flux_barriers.md).

<!-- tutorial: extension -->
```rust
{{#include ../../book_examples/src/custom_slot.rs:custom_slot}}

{{#include ../../book_examples/src/custom_slot.rs:custom_slot_impl}}
```

Start at the left edge of the opening and follow the numbered points
down the left wall, across the bottom and back up the right wall. Leave
the opening between points 8 and 1 unconnected. This is the clockwise
order specified by `Slot` in its local coordinates (positive `y` points
down the page in the drawing).

The coordinates in `points_mm` are in millimetres; `Polysegment` expects
metres. `Cow::Owned` returns the outline we just constructed. A slot that
stores its outline can return `Cow::Borrowed` instead.

| Outline in point order | Winding region and partial area |
| --- | --- |
| ![Points 1 to 8 trace the slot clockwise in local coordinates, with positive y pointing into the core](../img/generated/custom_slot.svg) | ![A horizontal cut of width s(u) lies a distance u above the slot bottom. The orange region below it has area A(u).](../img/generated/slot_leakage.svg) |

### From the outline to a leakage coefficient

The rotor cage has one bar per slot. Its layout, `CoilLayout::Single`,
treats the winding region as one layer, indexed by `0`, excluding the
opening. Replace only `main` with the following and run `cargo run`:

<!-- tutorial: extension_experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:slot_leakage}}
```

<!-- tutorial: output -->
```text
Predefined slot: 0.331097
Custom slot:     0.331097
```

`CustomRotorSlot` contains **no leakage calculation**. Both types use the
[default implementation][leakage] provided by `Slot`. For this single
layer, it numerically evaluates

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

Measure `u` from the slot bottom towards the air gap, opposite to the
local `y` direction. At each cut, `s(u)` is the slot width and `A(u)` is
the area below the cut. `A` is the whole winding area (both shaded regions)
and `h` is its height, `6.79 − 0.75 = 6.04 mm`.

This estimate assumes uniform current density in the layer and a core
permeability much greater than that of air. The result is a dimensionless
self-inductance leakage coefficient, not an inductance in henries.
Slot-opening and tooth-tip leakage are separate contributions. The six
decimal places above show agreement between the two descriptions, not
the accuracy of the estimate.

Try narrowing the bottom by changing the first coordinates of points 4
and 5 to `-3.00` and `3.00`. Run the comparison again. Only the custom
slot's coefficient changes. Restore `-3.38` and `3.38` before trying the
[same profiles in the rotor core](cores.md#rotor-core).

When designing a new profile, check the assumptions of the default
methods. For example, an outline that is asymmetric about the `y` axis
requires its own implementation of [`Slot::slices`][slices].

The same approach extends to other components. Implement [`Magnet`][magnet],
[`Wire`][wire] or [`Winding`][winding] to use your own designs alongside
the predefined ones. Each trait lists its required and provided methods.

[slot]: https://docs.rs/stem_slot/0.5.2/stem_slot/slot/trait.Slot.html
[leakage]: https://docs.rs/stem_slot/0.5.2/stem_slot/slot/trait.Slot.html#method.self_inductance_leakage_coefficient
[slices]: https://docs.rs/stem_slot/0.5.2/stem_slot/slot/trait.Slot.html#method.slices
[magnet]: https://docs.rs/stem_magnet/0.6.3/stem_magnet/magnet/trait.Magnet.html
[wire]: https://docs.rs/stem_wire/0.4.0/stem_wire/wire/trait.Wire.html
[winding]: https://docs.rs/stem_winding/0.2.1/stem_winding/winding/trait.Winding.html
