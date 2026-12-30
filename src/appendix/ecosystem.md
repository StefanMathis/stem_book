# The stem ecosystem

![The main crates of the stem ecosystem.](../img/three_layers.svg)

## Description layer

| Crate | Role |
| --- | --- |
| [`stem_types`](https://crates.io/crates/stem_types) | Basic types used throughout stem |
| [`stem_machine`](https://crates.io/crates/stem_machine) | Rotary and linear machines and assemblies; reexports component types |
| [`stem_core`](https://crates.io/crates/stem_core) | Magnetic cores, air-gap geometry and flux barriers |
| [`stem_material`](https://crates.io/crates/stem_material) | Material properties and their dependencies |
| [`stem_slot`](https://crates.io/crates/stem_slot) | Slot cross sections and their properties |
| [`stem_magnet`](https://crates.io/crates/stem_magnet) | Permanent-magnet shapes and surface magnet assemblies |
| [`stem_wire`](https://crates.io/crates/stem_wire) | Conductor and insulation geometry, including stranded conductors |
| [`stem_winding`](https://crates.io/crates/stem_winding) | Winding layouts, conductors and winding calculations |

## Supporting crates

- [`uom`](https://crates.io/crates/uom): physical quantities with compile-time dimensions.
- [`dyn_quantity`](https://crates.io/crates/dyn_quantity): runtime dimensions and unit-aware serialization.
- [`var_quantity`](https://crates.io/crates/var_quantity): physical properties with variable inputs.
- [`planar_geo`](https://crates.io/crates/planar_geo): 2D geometry and drawing.
- [`serde_mosaic`](https://crates.io/crates/serde_mosaic): references between serialized entries.
- [`akima_spline`](https://crates.io/crates/akima_spline): spline interpolation used for material curves.
- [`deserialize_untagged_verbose_error`](https://crates.io/crates/deserialize_untagged_verbose_error):
  detailed errors for alternative serialized representations.

## Physical model and application layers

Physical models use machine descriptions; applications use models to perform
engineering analyses. This reference will grow as those parts of the book
are developed.
