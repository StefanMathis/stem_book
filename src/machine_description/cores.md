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
[`stem_core`](https://crates.io/crates/stem_core) crate). The
[`CoreExt`][core-ext] trait is sealed, therefore it is not possible to implement
additional core variants.

Instead, we customise the surface of the core facing the air gap through
the [`AirGap`][air-gap] trait. Its implementation determines, for example,
whether the surface is smooth or slotted and where the slots are placed.
As with the [`FluxBarrier`][flux-barrier] trait from the previous page,
we can use one of stem's predefined implementations or supply our own.
Every core requires an `AirGap`, whereas the `FluxBarrier` is optional.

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
outer core belongs to the rotor. The role of an assembly (and therefore, a core)
is only defined when it is [combined](machine.md) with a second one into a
machine.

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

**Build step:** Append `stator_core()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_core}}
```

Both cores have an `axial_length` of 165 mm, measured along the shaft.
The `axial_coil_overhang` specifies the total length by which the straight
coil sides extend beyond both ends of the stack, for example due to
insulation caps. A value of zero means that the straight coil sides end
flush with the stack and the end windings begin immediately afterwards.

The `skew_angle` specifies the angular displacement between the two ends
of the stack in radians. Since neither core of the FLS-364 V1 is skewed,
we set it to zero for both.

The `iron_fill_factor` is set to the same value of 0.95 as in the
[material definition](materials.md#magnetization-characteristic). When defining
the material, it influenced the magnetisation characteristic of the laminated
stack. Here, it determines how much of the geometric core volume is actually
occupied by steel. For the `material` itself, we use the return value of
[`electrical_steel()`](materials.md#material).

The number of `pole_pairs` defines the magnetic periodicity of the core.
In our four-pole machine, one pole pitch spans nine stator slots.
Later, when combining the core with a winding, stem will check that their
pole-pair counts agree. In the rotor, the pole count also determines how often
to repeat the V-shaped flux barrier.

For the `air_gap`, we use the predefined [`SlottedAirGap`][slotted-air-gap]
type. It distributes `STATOR_SLOTS` copies of the profile returned by
`stator_slot()` evenly around the bore.

The `starts_in_slot_middle` argument determines the position of the first
slot relative to the positive x-axis. If `true`, the centre of the first slot
is on that axis. Otherwise, the axis passes through the centre of a tooth.
For the FLS-364 V1, the centre of the first slot is offset by half a slot
pitch, or 5° mechanically.

The slot openings increase the magnetic reluctance of the air gap. We model
this effect by using a magnetically effective air gap that is wider than the
geometric air gap. [`CarterFactorModel`][carter] lets us choose how to
calculate the correction factor. We'll revisit the [three air-gap widths](assemblies.md#three-air-gap-widths)
once we've built the stator and rotor assemblies.

Since the stator has no flux barrier, `flux_barrier` is set to `None`.

If we were to construct a [`LinCore`][lin-core] instead, we would use a
[`LinCoreBuilder`][lin-core-builder]. In place of the two radii, it requires the
width and height of the cross section. All other parameters are shared between
the two builders. See the
[linear SPM motor](../more_machine_descriptions.md#linear-spm-motor) description
for an example.

### Winding zones

Even though no winding has been defined yet, we can already determine the space
available for each coil side. This requires specifying the
[`CoilLayout`][coil-layout], which gives both the number of winding layers as
well as their relative positioning (i.e. stacked on top of each other or side by
side). With this information, the core can determine the contours of the
_winding zones_, each of which accommodates one coil side.

The FLS-364 V1 has a single-layer stator winding, so each of its 36 slots
contains one winding zone. For comparison, the image on the right shows a
`CoilLayout::DoubleVertical`, where two zones are stacked on top of each other,
resulting in 72 winding zones. The colours distinguish the layers: orange
for layer 0 and blue for layer 1.

| Single layer | Double layer |
| --- | --- |
| ![Three stator slots with one orange winding zone each](../img/generated/stator_single.svg) | ![The same slots with an orange zone at the slot bottom and a blue zone towards the opening](../img/generated/stator_double.svg) |

**Optional experiment:** We know from [Slots](slots.md#stator-slot) that
each slot has a winding area of 130.81 mm². How much of it is available
to each coil side in the double-layer layout?

Replace only `main` and run `cargo run`. We select each winding zone in
the first slot with [`Zone::new(0, layer)`][zone]. Both slot and layer
indices start at zero. The contour coordinates are in metres, so `area()`
gives the numerical value in square metres.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:winding_zones}}
```

<!-- tutorial: output -->
```text
Single, layer 0: 130.81 mm²
DoubleVertical, layer 0: 65.40 mm²
DoubleVertical, layer 1: 65.40 mm²
```

The two layers have equal area; together they fill the winding area of
the slot (the 0.01 mm² difference from the single-layer result is display
rounding). For `DoubleVertical`, the default implementation of
[`Slot::layer_contours`][layer-contours] splits the winding area with a
horizontal dividing line that leaves the same area on either side.

## Rotor core

### Definition

For the rotor, we adjust the radii but otherwise use the same inputs up to the
`air_gap`. This field again uses a [`SlottedAirGap`][slotted-air-gap], but
this time with the number of rotor slots. For the `flux_barrier`, we use the
`V1rFluxBarrier` defined on the previous page.

> **Why `Box` instead of `Arc` for `air_gap` and `flux_barrier`?**
>
> When constructing a core, stem needs mutable access to these objects to
> combine them with the core geometry. For example, this is where the `cache`
> field of [`V1rFluxBarrier`](flux_barriers.md) is populated.

**Build step:** Append `rotor_core()` to `src/main.rs`:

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

<!-- tutorial: output -->
```text
Rotor core mass: 5.861 kg
Rotor core mass: 5.861 kg
```

Both descriptions give the same mass. The same slot geometry removes the
same amount of steel at each of the 28 slot positions.

### Winding zones and interior magnets

Each of the 28 rotor slots has a single winding zone for a rotor bar. Inside the
core, each V-shaped cutout holds two ferrite magnets. The following detail shows
one of the four poles.

![One rotor pole with orange winding zones near the air gap and two block magnets in the V-shaped cutout](../img/generated/rotor_pole.svg)

The red and green halves indicate the north and south sides of each
magnet, respectively. Each pair of colours represents a single block.

The flux barrier defined the width and thickness of each magnet. The core
now provides the third dimension, the axial length. Together with the
[ferrite density](materials.md#ferrite), this gives us everything we need
to calculate the mass of all eight magnets.

**Optional experiment:** Replace only `main` and run `cargo run` to
calculate the total magnet mass and the magnetomotive force of a single
magnet. Since we assumed a constant density, we can evaluate the mass
with an empty slice. For the magnetomotive force, we'll supply the
temperature as we did for the remanence.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:interior_magnets}}
```

<!-- tutorial: output -->
```text
Total magnet mass: 1.3068 kg
One magnet at 20 °C: 3258.89 A
One magnet at 120 °C: 2694.12 A
```

The magnetomotive force of a permanent magnet drives magnetic flux through
a magnetic circuit, much like a voltage source drives current through an
electrical circuit. For a block magnet, we calculate it as follows:[^magnet-mmf]

<math display="block" aria-label="F equals the fraction of B sub r times t over mu sub r times mu nought">
  <mi>F</mi><mo>=</mo>
  <mfrac>
    <mrow><msub><mi>B</mi><mi mathvariant="normal">r</mi></msub><mi>t</mi></mrow>
    <mrow><msub><mi>μ</mi><mi mathvariant="normal">r</mi></msub><msub><mi>μ</mi><mn>0</mn></msub></mrow>
  </mfrac>
</math>

Here *B*<sub>r</sub> is the remanent flux density, *t* is the magnet
thickness, *μ*<sub>r</sub> is the relative permeability and *μ*<sub>0</sub>
is the vacuum permeability. Since thickness and relative permeability remain
constant, the magnetomotive force decreases by the same fraction as the
remanence.

Notice that we never specified the magnet type or the number of distinct
magnet assemblies. Here, the flux barrier defines a single assembly using
the predefined [`BlockMagnet`][block-magnet] type. With two block magnets
per pole and four poles, we have eight magnets in total.

[^magnet-mmf]: S. Mathis, [*Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik*](https://doi.org/10.26204/KLUEDO/8192), PhD thesis, 2019, Eq. (5.12).

[carter]: https://docs.rs/stem_core/0.4.7/stem_core/air_gap/slotted/enum.CarterFactorModel.html
[core-ext]: https://docs.rs/stem_core/0.4.7/stem_core/core/ext/trait.CoreExt.html
[zone]: https://docs.rs/stem_types/0.1.0/stem_types/struct.Zone.html#method.new
[layer-contours]: https://docs.rs/stem_slot/0.5.5/stem_slot/slot/trait.Slot.html#method.layer_contours
[block-magnet]: https://docs.rs/stem_magnet/0.6.4/stem_magnet/block/struct.BlockMagnet.html
[coil-layout]: https://docs.rs/stem_types/0.1.0/stem_types/enum.CoilLayout.html
[lin-core]: https://docs.rs/stem_core/0.4.7/stem_core/core/lin/struct.LinCore.html
[rot-core]: https://docs.rs/stem_core/0.4.7/stem_core/core/rot/struct.RotCore.html
[air-gap]: https://docs.rs/stem_core/0.4.7/stem_core/air_gap/trait.AirGap.html
[flux-barrier]: https://docs.rs/stem_core/0.4.7/stem_core/flux_barrier/trait.FluxBarrier.html
[lin-core-builder]: https://docs.rs/stem_core/0.4.7/stem_core/core/lin/struct.LinCoreBuilder.html
[rot-core-builder]: https://docs.rs/stem_core/0.4.7/stem_core/core/rot/struct.RotCoreBuilder.html
[slotted-air-gap]: https://docs.rs/stem_core/0.4.7/stem_core/air_gap/slotted/struct.SlottedAirGap.html
