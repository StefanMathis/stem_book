# Magnetic cores

A _magnetic core_ (or _core_ for short) forms the backbone of a stator or
rotor assembly. It provides a low-reluctance path for the magnetic flux and
serves as a mounting point for other motor components such as magnets,
windings or sleeves. Magnetic cores are often manufactured by stacking thin
sheets of electrical steel, such as the M270-50A we defined on the
[Materials](materials.md#electrical-steel) page.

For the stator and rotor of the FLS-364 V1, we use two instances of
[`RotCore`][rot-core] from the [`stem_core`](https://crates.io/crates/stem_core)
crate. The basic shape of a `RotCore` is a hollow cylinder. Two radii
characterise its cross section: `air_gap_radius` gives the nominal radius
of the surface facing the air gap, and `yoke_radius` gives the radius of
the opposite surface.

If `air_gap_radius` is smaller than `yoke_radius`, the core surrounds the
air gap and is therefore an _outer core_. Conversely, if `air_gap_radius`
is larger, it is an _inner core_.

| Core | Air-gap radius | Yoke radius |
| --- | ---: | ---: |
| Outer stator | 55.0 mm (bore) | 85.0 mm (outside) |
| Inner rotor | 54.4 mm (outside) | 19.0 mm (bore) |

Notice that the radii tell us which core is on the outside, but not which
one belongs to the stator. In an external-rotor motor, for example, the
outer core belongs to the rotor. We assign the two assemblies their roles
in the machine once we [combine them](machine.md) with `RotMachine::new`.

To describe the exact core geometry, we now add the [slots](slots.md) and
[flux barriers](flux_barriers.md) defined on the previous pages. The slot
profile returned by `stator_slot()` is repeated 36 times around the stator bore. Similarly, the profile returned by `rotor_slot()` is repeated 28 times around
the outer circumference of the rotor. While the stator core has no flux barrier,
the rotor core uses the V-shaped barrier from `rotor_flux_barrier()`, whose
contour is repeated once for each pole. The resulting core geometries are shown
below.

| Stator core | Rotor core |
| --- | --- |
| ![Outer stator core with 36 slots along the inner circumference](../img/generated/stator_core.svg) | ![Inner rotor core with 28 slots along the outer circumference and four V-shaped flux barriers](../img/generated/rotor_core.svg) |

## Stator core

Let's start with the stator. In [`RotCoreBuilder`][rot-core-builder], we
use [`SlottedAirGap`][slotted-air-gap] to specify the slot profile and how
often to repeat it. With two pole pairs, the 36 stator slots give us nine
slots per pole. The stator has no flux barrier.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_core}}
```

Unlike slots and flux barriers, magnetic cores come in only two variants:
[`RotCore`][rot-core] for rotary machines and [`LinCore`][lin-core] for
linear machines. It is neither necessary nor possible to implement additional
core types in stem.

Instead, stem delegates the definition of the more complex geometric
features of a core to two traits:

- [`AirGap`][air-gap] describes the geometry of the core surface facing
  the air gap.
- [`FluxBarrier`][flux-barrier] describes the cutouts within the core and
  any interior magnets they accommodate.

Both traits can be implemented for custom types. In our example, we use
`SlottedAirGap`, a predefined implementation of `AirGap` that distributes
a slot profile along the air-gap surface.

The cross section doesn't show the length of the stack along the shaft
(`axial_length`), which is 165 mm for both cores. To calculate how much
steel each stack contains, we use the same [iron fill factor](materials.md#magnetization-characteristic)
of 0.95 as in the material definition.

Neither core is skewed (`skew_angle: 0.0`). Setting `axial_coil_overhang`
to zero means that the straight coil sides end flush with the stack.
The end windings still connect them.

## Rotor core

For the rotor, we use the same electrical steel and the same builder.
`RotCoreBuilder` accepts `Box<dyn AirGap>` and an optional
`Box<dyn FluxBarrier>`, so we can supply both the slotted air-gap surface
and the V-shaped flux barriers.

This time, pass the slot into the function. `SlottedAirGap::new` accepts
an `Arc<dyn Slot>`, so the caller can choose any profile that implements
`Slot`. We'll use `Arc::new(rotor_slot())` in the [assembly](assemblies.md).

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_core}}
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

[rot-core]: https://docs.rs/stem_core/0.4.6/stem_core/core/rot/struct.RotCore.html
[lin-core]: https://docs.rs/stem_core/0.4.6/stem_core/core/lin/struct.LinCore.html
[air-gap]: https://docs.rs/stem_core/0.4.6/stem_core/air_gap/trait.AirGap.html
[flux-barrier]: https://docs.rs/stem_core/0.4.6/stem_core/flux_barrier/trait.FluxBarrier.html
[rot-core-builder]: https://docs.rs/stem_core/0.4.6/stem_core/core/rot/struct.RotCoreBuilder.html
[slotted-air-gap]: https://docs.rs/stem_core/0.4.6/stem_core/air_gap/slotted/struct.SlottedAirGap.html
