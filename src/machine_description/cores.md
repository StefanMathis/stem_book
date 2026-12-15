# Magnetic cores

A rotary core locates the [slot profile](slots.md) and any
[flux barriers](flux_barriers.md) in the machine cross section. The
`air_gap_radius` gives the nominal radius of the core face looking towards
the gap. The `yoke_radius` gives the radius of the opposite face. Comparing
the two tells stem whether the core is outside or inside the air gap.

| Core | Air-gap radius | Yoke radius |
| --- | ---: | ---: |
| Outer stator | 55.0 mm (bore) | 85.0 mm (outside) |
| Inner rotor | 54.4 mm (outside) | 19.0 mm (bore) |

Both stacks are 165 mm long along the shaft, a dimension you cannot see in
the cross section. The `iron_fill_factor` of 0.95 accounts for the portion
of the laminated stack occupied by iron. This is separate from the amount
of copper in a slot. Skew would displace the slot pattern circumferentially
along the stack; here it is zero. The axial coil overhang is also zero:
there is no extra straight length specified beyond the two ends of the
stack. This still leaves the end winding that connects the coil sides.

The bare core cross sections show the slots and flux barriers with the
winding and magnet cavities empty.

| Stator core | Rotor core |
| --- | --- |
| ![Outer stator core with 36 slots along the inner circumference](../img/generated/stator_core.svg) | ![Inner rotor core with 28 slots along the outer circumference and four V-shaped flux barriers](../img/generated/rotor_core.svg) |

## Stator core

`SlottedAirGap` repeats the stator profile 36 times around the bore. The
two pole pairs describe the magnetic periodicity; four pole pitches fit
around the circumference, with nine stator slot pitches per pole.
The stator has no flux barrier.

```rust
{{#include ../../examples/src/fls_364_v1/cores.rs:stator_core}}
```

## Rotor core

The rotor repeats its own slot profile 28 times around the outside. It
places the V-shaped flux barrier once per pole, so the four-pole rotor has
four V-shaped pairs of magnets. Both cores share the same electrical-steel
definition. `RotCoreBuilder` accepts `Box<dyn AirGap>` and an optional
`Box<dyn FluxBarrier>` so the same core type can combine different
air-gap contours and barrier geometries.

```rust
{{#include ../../examples/src/fls_364_v1/cores.rs:rotor_core}}
```

## Slot pitch and the angular reference

For `N` equally spaced slots, one slot pitch is `360° / N` mechanically.
That is 10° on the stator and about 12.86° on the rotor. With
`starts_in_slot_middle: false`, each slotted surface starts between slots,
and the centre of its first slot is offset by half its own pitch. Setting
the flag to `true` places that centre on the reference axis instead. It
changes the placement, not the slot count or pitch. The winding table
indexes slots from zero, beginning with that first slot.

An electrical angle is `p` times the corresponding mechanical angle,
where `p` is the number of pole pairs. Thus a stator pitch of 10° mechanical
is 20° electrical in this motor. Methods that return an electrical angle
in radians, such as `CoreExt::first_slot_offset`, should be interpreted
with both conventions in mind.

`CarterFactorModel::Bin12` selects the slotting correction used when the
[effective air gap](machine.md#three-air-gap-widths) is calculated. It does
not change the repeated slot geometry shown here.
