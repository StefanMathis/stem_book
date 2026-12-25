# The stem ecosystem

## Description layer

| Crate | Role |
| --- | --- |
| [`stem_machine`](https://docs.rs/stem_machine/0.2.0) | Rotary and linear machines and assemblies; reexports component types |
| [`stem_core`](https://docs.rs/stem_core) | Magnetic cores, air-gap geometry and flux barriers |
| [`stem_material`](https://docs.rs/stem_material) | Material properties and their dependencies |
| [`stem_slot`](https://docs.rs/stem_slot) | Slot cross sections and their properties |
| [`stem_magnet`](https://docs.rs/stem_magnet) | Permanent-magnet shapes and surface magnet assemblies |
| [`stem_wire`](https://docs.rs/stem_wire) | Conductor and insulation geometry, including stranded conductors |
| [`stem_winding`](https://docs.rs/stem_winding) | Winding layouts, conductors and winding calculations |

## Supporting crates

- [`uom`](https://docs.rs/uom): physical quantities with compile-time dimensions.
- [`dyn_quantity`](https://docs.rs/dyn_quantity): runtime dimensions and unit-aware serialization.
- [`var_quantity`](https://docs.rs/var_quantity): physical properties with variable inputs.
- [`planar_geo`](https://docs.rs/planar_geo): 2D geometry and drawing.
- [`serde_mosaic`](https://docs.rs/serde_mosaic): references between serialized entries.
- [`akima_spline`](https://docs.rs/akima_spline): spline interpolation used for material curves.
- [`deserialize_untagged_verbose_error`](https://docs.rs/deserialize_untagged_verbose_error):
  detailed errors for alternative serialized representations.

## Physical model and application layers

Physical models use machine descriptions; applications use models to perform
engineering analyses. This reference will grow as those parts of the book
are developed.
