# Magnetic cores

A _magnetic core_ (or _core_ for short) forms the backbone of a stator or
rotor assembly. It provides a low-reluctance path for the magnetic flux and
serves as a mounting point for other motor components such as magnets,
windings or sleeves. Magnetic cores are often manufactured by stacking thin
sheets of electrical steel, such as the M270-50A we defined on the
[Materials](materials.md#electrical-steel) page.

Unlike slots and flux barriers, magnetic cores come in only two variants:
[`RotCore`][rot-core] for rotary machines and [`LinCore`][lin-core] for
linear machines (both provided by the
[`stem_core`](https://crates.io/crates/stem_core) crate). It is neither
necessary nor possible to implement additional core types in stem.

Instead, the core geometry is customized by providing an [`AirGap`][air-gap]
trait object and optionally a [`FluxBarrier`][flux-barrier] trait object to the
core constructor. Similar to `FluxBarrier`, there are both predefined `AirGap`
implementors as well as the possibility to use your own type which implements
the trait.

For the stator and rotor of the FLS-364 V1, we use two instances of
[`RotCore`][rot-core]. The basic shape of a `RotCore` is a hollow cylinder. Two
radii characterise its cross section: `air_gap_radius` gives the nominal radius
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
profile returned by `stator_slot()` is repeated 36 times around the stator bore.
Similarly, the profile returned by `rotor_slot()` is repeated 28 times around
the outer circumference of the rotor. While the stator core has no flux barrier,
the rotor core uses the V-shaped barrier from `rotor_flux_barrier()`, whose
contour is repeated once for each pole. The resulting core geometries are shown
below.

| Stator core | Rotor core |
| --- | --- |
| ![Outer stator core with 36 slots along the inner circumference](../img/generated/stator_core.svg) | ![Inner rotor core with 28 slots along the outer circumference and four V-shaped flux barriers](../img/generated/rotor_core.svg) |

## Stator core

### Definition

Due to the number of required parameters, a [`RotCore`][rot-core] is built using
the [`RotCoreBuilder`][rot-core-builder] struct shown below.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_core}}
```

Besides the already discussed radii, the `axial_length` of the stack along the
shaft is defined to 165 mm. The `axial_coil_overhang` describes how
much the straight part of the coils protrudes outside the stack (e.g. due to
insulation caps). Setting this value to zeri means that the straight coil sides
end flush with the stack and the actual end winding part starts immediately
afterwards. The `skew_angle` of the core is given in radians; a value of zero
means the individual sheets are not twisted against each other over the length
of the core.

The `iron_fill_factor` is set to the same value of 0.95 as in the
[material definition](materials.md#magnetization-characteristic). When defining
the material, it influenced the permeability curve; here it is used to determine
the actual iron volume in the stack and derived properties like the core weight.
For the `material` itself, we use the return value from the `electrical_steel()`
function, also defined in the
[material definition page](materials.md#magnetization-characteristic).

A core also requires specifying the number of `pole_pairs`. For example, if a
core has a flux barrier like the rotor core, the number of pole pairs can
define the number of repetitions of the basic flux barrier contour.

For the `air_gap`, we use the predefined [`SlottedAirGap`][slotted-air-gap]
type, which evenly distributes the given slot around the air gap surface
`STATOR_SLOTS` times. The `stator_starts_in_slot_middle` argument specifies the
angular offset of the first slot from the x-axis; false means that the slot
starts at half a slot pitch as in the image shown above. Since the slotting
introduces cavities inside the air gap, the mean air gap width for the magnetic
flux is larger than the 0.6 mm resulting from the stator and rotor radii alone.
This effect is quantified by the specified `CarterFactorModel`. Lastly, the slot
itself needs to be provided to `SlottedAirGap::new`.

Since the stator has no flux barrier, this field is simply set to `None`.

If we were to construct a [`LinCore`][lin-core] instead, we would use a
[`LinCoreBuilder`][lin-core-builder]. In place of the two radii, it requires
specifying the width and height of the cross section instead. All other
parameters are shared betweem the two builders. See the
[linear SPM motor](../more_machine_descriptions.md#linear-spm-motor) description
for an example.

### Coil positions

Because the core serves as the mounting point for the stator winding, the space
available for individual coils can also be derived directly from the core if the
[`CoilLayout`][coil-layout] is known. The image below compares the winding zone
contours for a single- and a double-layer winding mounted in the stator core.

TODO: Image with winding zones + explanation (show single- and double-layer side
by side as examples).

**Optional experiment:** Replace only `main` with the following code to
calculate the available coil area for the shown single- and double-layer layouts
in the first slot. The separation of the slot into the layers is done by the
`Slot` trait.

TODO: Code snippet here with coil area calculation comparison.

## Rotor core

### Definition

For the rotor, we adjust the radii but otherwise use the same inputs up to the
`air_gap`. There, we again provide a [`SlottedAirGap`][slotted-air-gap], but
this time with the number of rotor slots. For the `flux_barrier`, we use the
`V1rFluxBarrier` defined on the previous page. Note that both air gap and
flux barrier are contained in a `Box`, not in an `Arc` as most other trait
object members. The reason is that the core builder may modify the input; in
this specific instance, it populates the `cache` field of `V1rFluxBarrier`.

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

Both cores have a mass of 5.861 kg. The same slot geometry removes the
same amount of steel at each of the 28 slot positions.

### Coil and magnet positions

In addition to the winding coils, the rotor core also mounts interior magnets
within the flux barrier cutouts thanks to the magnet material definition we
provided in the previous chapter. The following image shows the resulting
magnets positioned within the core.

TODO: Image with winding zones and magnets (single-layer and split magnets)

While the flux barrier alone defined width and thickness of the magnet, the core 
rovides the third dimension (axial length), allowing us to inspect the magnet
properties.

**Optional experiment:** Replace only `main` with the following code to
calculate the total mass of all magnets, which is the magnet volume times the
magnet material density. Since the density is a `VarQuantity`, we need to `eval`
it first. Then, we take an individual magnet from the assembly, asserting that
it is a [`BlockMagnet`][block-magnet] via downcasting and and determine its
magnetomotive force at different temperatures. Note that we didn't specify the
magnet type explicitly; it is determined by the flux barrier.

TODO: Code snippet for the aforementioned experiment.




TODO: Delete this experiment; we already have a mass calculation in the rotor example.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:core_mass}}
```

[block-magnet]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/block/struct.BlockMagnet.html
[coil-layout]: https://docs.rs/stem_types/0.1.0/stem_types/enum.CoilLayout.html
[lin-core]: https://docs.rs/stem_core/0.4.6/stem_core/core/lin/struct.LinCore.html
[rot-core]: https://docs.rs/stem_core/0.4.6/stem_core/core/rot/struct.RotCore.html
[air-gap]: https://docs.rs/stem_core/0.4.6/stem_core/air_gap/trait.AirGap.html
[flux-barrier]: https://docs.rs/stem_core/0.4.6/stem_core/flux_barrier/trait.FluxBarrier.html
[lin-core-builder]: https://docs.rs/stem_core/0.4.6/stem_core/core/lin/struct.LinCoreBuilder.html
[rot-core-builder]: https://docs.rs/stem_core/0.4.6/stem_core/core/rot/struct.RotCoreBuilder.html
[slotted-air-gap]: https://docs.rs/stem_core/0.4.6/stem_core/air_gap/slotted/struct.SlottedAirGap.html
