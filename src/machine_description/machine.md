# Machine

We now have a complete description of both the [stator and the rotor](assemblies.md)
of the FLS-364 V1. What remains to be done?

For one thing, we haven't actually checked whether the rotor fits inside
the stator!

## Definition

To combine our two rotary assemblies into a rotary machine, we use
[`RotMachine::new`][rot-new]. Similarly, [`LinMachine::new`][lin-new] builds
a linear machine out of two linear assemblies.

**Build step:** Append `build()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:machine}}
```

Both assemblies refer to the same steel and copper. Calling `.clone()` on
an `Arc<Material>` gives us another reference to the same material.

[`RotMachine::new`][rot-new] ensures that one assembly is an
[outer assembly][is-outer] and the other is an inner assembly. The air-gap
radius of the outer assembly must be larger than that of the inner one
so the rotor has room to turn. Both assemblies must also have the same
number of pole pairs, but their slot counts may differ.

**Build step:** Replace `main` in `src/main.rs` with the function below
and run `cargo run`. Let's find out how much our motor weighs.

<!-- tutorial: main -->
```rust
{{#include ../../book_examples/examples/fls_364_v1.rs:main}}
```

<!-- tutorial: output -->
```text
FLS-364 V1: 25.599 kg
```

[`MachineExt::mass`][mass] returns the combined mass of both assemblies.
Only the components we've described contribute to this value, so it
excludes the shaft and housing, for example.

This completes the construction of our first electric machine in stem.

## Which assembly is the rotor?

Both arguments after the machine name have the same type, `RotAssembly`.
What happens if we accidentally pass the stator twice? And what if we
merely get the order of the two assemblies wrong?

**Optional experiment:** Replace only `main` and run `cargo run`. Which
of the two calls to `RotMachine::new` do you expect to succeed?

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:assembly_roles}}
```

<!-- tutorial: output -->
```text
two outer assemblies were given, but exactly one inner assembly is required
Before: outer.is_stator() = true
After:  outer.is_stator() = false
Stator slots: 28
Rotor slots: 36
```

Two copies of our stator won't fit together. Swapping the assemblies,
on the other hand, gives us a perfectly valid *external-rotor machine*.
The geometry determines which assembly is on the outside. The order
of the arguments determines which assembly rotates. The constructor
assigns the stator role to the first assembly and the rotor role to the
second, overriding the roles we assigned to them on the previous page.

In the `reversed` machine, the squirrel cage and the ferrite magnets are
stationary. The three-phase winding rotates! We could supply it with
current via slip rings, for example.

Whether building such a machine is a particularly good idea is another question.

## Setting the air-gap widths

Back to the FLS-364 V1. On the previous page, we had to
[calculate and set the air-gap widths ourselves](assemblies.md#setting-the-air-gap-widths)
because neither assembly alone has enough information to determine them.
With both assemblies available, [`RotMachine::new`][rot-new] calculates
the geometric air gap from the assembly radii and the core air gap from
the core radii. It then uses the Carter factors of both cores to calculate
the effective air gap.

**Optional experiment:** Replace only `main` and run `cargo run`. Compare
the air-gap widths of the stator and rotor before and after we combine
them into a machine. Can we still reproduce the rotor slot leakage
inductance of 184.84 nH at 20 °C and 300 Hz?

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:automatic_air_gaps}}
```

<!-- tutorial: output -->
```text
Standalone stator: core   inf mm, effective   inf mm
Standalone rotor:  core   inf mm, effective   inf mm
Assembled stator:  core 0.600 mm, effective 0.683 mm
Assembled rotor:   core 0.600 mm, effective 0.683 mm
Geometric air gap: 0.600 mm
Rotor slot leakage: 184.84 nH
```

Both standalone assemblies default to infinite air-gap widths (`inf`).
During construction, `RotMachine::new` sets the core and effective air
gaps on both assemblies, replacing any previous values. We obtain the same rotor
slot leakage inductance as on the previous page.

We can calculate the same quantity at different levels of the framework.
The more information the machine description already provides, the fewer
arguments we need to supply:

| Starting point | Calculating the rotor slot leakage inductance |
| --- | --- |
| [Winding](windings.md#which-frequency-does-the-rotor-see) | `cage.slot_leakage_inductance(core_ref, phase, gap)` |
| [Standalone assembly](assemblies.md#setting-the-air-gap-widths) | `rotor.set_effective_air_gap(gap)?;`<br>`rotor.slot_leakage_inductance(phase)` |
| Machine | `motor.rotor().slot_leakage_inductance(phase)` |

## Caching

Like its assemblies, a machine uses a static cache for fixed properties
and, optionally, an LRU cache. Even with the
[`caching` feature](assemblies.md#caching) enabled, the machine's own LRU
cache is initially disabled. Calling [`motor.enable_caching(true)`][caching]
on a mutable machine enables dynamic caching for the machine and both
assemblies. Passing `false` disables it for all three.

## Inspection and visualisation

How can we access the geometry of the individual components of our machine?

Calling [`components()`][components] on either assembly returns an iterator
over its components. Each [`AssemblyComponent`][component] contains the
geometry of one component and, where applicable, additional information
identifying it:

| Variant | What can we retrieve? |
| --- | --- |
| `Core` | Magnetic core shape |
| `Sleeve` | Sleeve shape |
| `SurfaceMagnet`, `InteriorMagnet` | Magnet shape and its pole index |
| `WindingZone` | Winding zone contour and its zone index |

All these shapes and contours are already positioned in the
[common coordinate system of the stator and rotor][coordinates]. For the
FLS-364 V1, the origin lies on the shaft axis. This allows us to export
the entire cross-sectional geometry of the machine without first having
to translate or rotate the individual components.

**Optional experiment:** Let's reproduce the illustration from the beginning of
the chapter. Can we highlight the second magnet of the third rotor pole and find
its centroid?

For this experiment, we'll need the [Cairo development libraries][cairo],
the `cairo` feature of `stem_machine` and the [`cairo_viewport`][viewport]
crate.

Replace the `[dependencies]` section of `Cargo.toml` with the following.
If you've enabled caching, you can keep `"caching"` alongside `"cairo"`.

<!-- tutorial: plot_dependencies -->
```toml
[dependencies]
stem_machine = { version = "=0.2.0", features = ["cairo"] }
cairo_viewport = "0.3"
```

To draw the machine, we use [`drawables()`][drawables], the counterpart to
`components()` for visualisation. In addition to the geometry, it provides
styling information such as line widths and fill colours.

Replace `main` and run `cargo run` from your project directory:

<!-- tutorial: plot_experiment fls_364_v1.svg selected_magnet.svg -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:cross_sections}}
```

<!-- tutorial: output -->
```text
Centroid: (13.37, -31.59) mm
```

| `fls_364_v1.svg` | `selected_magnet.svg` |
| --- | --- |
| ![FLS-364 V1 cross section with stator winding zones coloured by phase and eight interior magnets](../img/generated/fls_364_v1.svg) | ![The same cross section with the second magnet of the third pole highlighted in yellow](../img/generated/selected_magnet.svg) |

Recognise the drawing on the left? We've just reproduced the
[illustration from the beginning of the chapter](../machine_description.md)
using our own machine description!

To select the magnet highlighted in yellow on the right, we used Rust's
iterator API:

1. `filter_map` keeps the [`PositionedMagnetShape`][positioned] of each
   `InteriorMagnet` belonging to the third pole (`m.pole == 2`) and skips
   all other components.
2. `nth(1)` selects the second of the two remaining magnets. Both the
   pole index and the iterator position start at zero.

[`centroid()`][centroid] returns the coordinates of the magnet's centroid
in metres. We convert them to millimetres for the output.

Since `components()` and `drawables()` use the same coordinate system,
we can highlight the selected magnet simply by drawing it again in yellow.

> **Why is the third pole in the top-right quadrant?**
>
> In stem, the pole indices increase [clockwise][coordinates]. For the
> FLS-364 V1, the first pole lies in the second quadrant of the Cartesian
> coordinate system, followed by the poles in the first, fourth and third
> quadrants.
>
> In Cairo's default coordinate system, however, the positive *y*-axis
> points downwards. The poles therefore appear in anticlockwise order in
> our drawing, starting at the bottom left.
>
> This also explains why our magnet, whose centroid lies at
> (13.37 mm, −31.59 mm), appears above and to the right of the shaft centre.

Try changing `nth(1)` to `nth(0)`. Which magnet do we highlight now?
Can you highlight the magnet in the corresponding arm of the V on the
opposite pole?

We can also select magnets by their position rather than their pole index.
Try replacing `m.pole == 2` with `m.shape.centroid()[0] > 0.0`. Can you
select a magnet in the top-left quadrant without using the pole index at all?[^magnet-selection]

## Closing thoughts

Remember the [three questions](../introduction.md#about-this-book) we asked
about the machine description layer at the beginning of this book?

1. What does the machine look like?
2. What materials is it made of?
3. Which spatial harmonics does the winding create?

By now, we've answered all three. We've drawn the cross section of the
FLS-364 V1 and used the [resistivity of copper](materials.md#copper) to
calculate how the stator phase resistance changes with temperature. We've
even discovered why [using 30 instead of 36 stator slots](windings.md#comparing-winding-layouts)
could cause additional losses in the rotor cage during synchronous operation.

We can calculate the resistance of the stator winding at 120 °C. But how
hot will the winding actually get in continuous operation? How much torque
does the motor develop at standstill? Will it accelerate a given load and
pull into synchronism?

To answer these questions, we need physical models. In stem, the machine
description is independent of the model we choose. For example, we can
use the same description of the FLS-364 V1 to calculate its electromagnetic
torque with an analytical model and a finite element model, then compare
the results.

In [Part II](../physical_models.md), we'll explore how physical models
work and how to build them on top of a machine description. Later, we'll
use these models in applications such as simulating the run-up of a
loaded motor.

The remainder of Part I is optional. Feel free to read it now or come
back to it later:

- [More machine descriptions](../more_machine_descriptions.md) explores
  two further examples: a rotary asynchronous motor and a linear synchronous motor.
- [Serialisation and deserialisation](../serialization_and_deserialization.md)
  shows how to save and reload materials and machines. We'll also introduce
  `serde_mosaic`, which allows us to share material definitions between
  multiple machine descriptions.

[^magnet-selection]: For the opposite pole, change `m.pole == 2` to
`m.pole == 0` and keep the same `nth` index. For the top-left quadrant, both
centroid coordinates must be negative. Replace `m.pole == 2` with
`m.shape.centroid().into_iter().all(|c| c < 0.0)` to filter for the two magnets
with such a centroid. Use `nth(0)` or `nth(1)` to choose between them.

[rot-new]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.RotMachine.html#method.new
[is-outer]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.RotAssembly.html#method.is_outer
[lin-new]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.LinMachine.html#method.new
[mass]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/trait.MachineExt.html#method.mass
[caching]: https://docs.rs/stem_machine/0.2.0/stem_machine/machine/struct.RotMachine.html#method.enable_caching
[components]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.components
[component]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/enum.AssemblyComponent.html
[coordinates]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.RotAssembly.html#coordinate-systems-and-dimensions
[positioned]: https://docs.rs/stem_core/0.4.7/stem_core/magnets/struct.PositionedMagnetShape.html
[centroid]: https://docs.rs/planar_geo/0.7.1/planar_geo/composite/trait.Composite.html#tymethod.centroid
[cairo]: https://www.cairographics.org/download/
[viewport]: https://docs.rs/cairo_viewport/0.3.0/cairo_viewport/struct.Viewport.html
[drawables]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.drawables
