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

```rust
{{#include ../../examples/src/fls_364_v1/slots.rs:stator_slot}}
```

## Rotor slot: widths at successive heights

The rotor slot has a 1.5 mm wide opening and a 6.76 mm wide bottom.
`SemiTrapezoidWidthsAndHeightsBuilder` specifies widths at the junctions of
the profile and the heights of the sections between them. For example,
`side_height` is the 5.54 mm height of the main side section;
`top_height` and `opening_height` describe separate sections near the
air gap. With zero `bottom_height` and equal bottom and bottom-side
widths, there is no bottom slope.

```rust
{{#include ../../examples/src/fls_364_v1/slots.rs:rotor_slot}}
```

Both builders convert to `SemiTrapezoidSlot`. Choose the builder that
corresponds to the dimensions on your drawing. The conversion validates
the geometry (for example, the opening height must be smaller than the total
height). The `consider_tooth_tip_leakage` flag enables a contribution in
the slot leakage calculation; it does not change the drawn outline.
