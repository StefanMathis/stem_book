# Interior magnets and flux barriers

The FLS-364 V1 has a pair of interior ferrite magnets at each rotor pole.
Their cavities are cut into the rotor iron, so their geometry belongs to the
[rotor core](cores.md). A `V1rFluxBarrier` describes one V-shaped arrangement;
the core places it around the rotor according to the pole count.

The opening angle is the included angle between the two sides of the V:
90° in this example, written `FRAC_PI_2` in Rust. `yoke_distance` locates the
centre of the V relative to the yoke surface. Each side has a magnet space
defined by a width and a height, with a glue gap between the magnet and the
cavity sides. The relief-path parameters describe separate air and iron
sections near the V; `leakage_path_width` describes the iron path between
the sides of the V and the air gap. These dimensions describe the rotor
cross section independently of how a magnetic model uses it.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:rotor_flux_barrier}}
```

`Some(ferrite)` supplies the [magnet material](materials.md#ferrite-density-and-remanence).
When the barrier is combined with the core, stem constructs the interior
magnets and resolves the geometry in the core's coordinate system. `cache`
starts as `None` because that geometry has not yet been computed. The
[bare-core drawing](cores.md) shows the cavities, and the
[assembly drawing](assemblies.md) shows the magnets in place.

Surface-mounted magnets enter at a different step. Their `MagnetAssembly`
is attached to the outside of an inner core or the inside of an outer core
when making the assembly. The FLS-364 V1 needs no surface magnet assembly.
