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

`SlottedAirGap` uses the profile from `stator_slot()` in [Slots](slots.md)
and repeats it 36 times around the bore. The two pole pairs describe the
magnetic periodicity; four pole pitches fit
around the circumference, with nine stator slot pitches per pole.
The stator has no flux barrier.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:stator_core}}
```

## Rotor core

The rotor repeats one slot profile 28 times around the outside. It places
the barrier from `rotor_flux_barrier()` once per pole, so the four-pole
rotor has four V-shaped pairs of magnets. Both cores share the same electrical-steel
definition. `RotCoreBuilder` accepts `Box<dyn AirGap>` and an optional
`Box<dyn FluxBarrier>` so the same core type can combine different
air-gap contours and barrier geometries.

This time, pass the slot into the function. `SlottedAirGap::new` accepts
an `Arc<dyn Slot>`, so the caller can choose any profile that implements
`Slot`. We'll use `Arc::new(rotor_slot())` in the [assembly](assemblies.md).

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:rotor_core}}
```

**Optional experiment:** If you defined
[`CustomRotorSlot`](slots.md#defining-your-own-slot), replace only `main`
and run `cargo run`. The two calls differ only in the slot argument.

<!-- tutorial: extension_experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:custom_core}}
```

Both cores have a mass of **5.861 kg**. The same geometry removes the
same amount of steel at each of the 28 slot positions.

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

**Optional experiment:** Replace only `main` and run `cargo run` to
inspect the stator core on its own. `slot_pitch()` gives a length along the
bore, whereas `360° / N` gives the corresponding mechanical angle.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:core_mass}}
```
