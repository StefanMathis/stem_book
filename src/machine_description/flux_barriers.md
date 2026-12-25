# Flux barriers with interior magnets

A _flux barrier_ consists of one or more cutouts inside a magnetic core.
Since air has a much lower magnetic permeability than the surrounding iron,
the magnetic flux tends to avoid these cutouts. By deliberately shaping the
flux paths, we can generate a reluctance force or torque.

Flux barriers can also accommodate interior permanent magnets, or serve both
purposes at once. The FLS-364 V1 has a V-shaped flux barrier at each of its
four rotor poles, with one ferrite magnet mounted in each arm of the V.

Like the [slots](slots.md) from the previous page, flux barriers are part of
the core geometry. The following image shows the contour of the
[`V1rFluxBarrier`][v1r] for a single rotor pole, with the two arms of the V
pointing towards the air gap. On the [next page](cores.md), we'll see how
it fits into the rotor core.

![V-shaped cutout for one rotor pole, with a magnet space in each arm and a narrow connection at the base](../img/generated/rotor_flux_barrier.svg)

The name `V1rFluxBarrier` stands for "V-shaped flux barrier with one relief
path". In the FLS-364 V1, this path lies at the centre of the V.

During asynchronous run-up, the stator current can reach several times its
rated value. Where the resulting magnetic field opposes the magnetisation
of the ferrite magnets, it can cause irreversible demagnetisation.

The relief path reduces this risk by allowing part of the stator flux to
bypass the magnets. However, the permanent magnets also drive flux through
this path. A small air gap in the relief path increases its magnetic
reluctance, limiting the amount of permanent-magnet flux that bypasses the
main air gap.[^relief-path]

Let's parametrise the `V1rFluxBarrier` for the FLS-364 V1. The
[struct documentation][v1r] contains a dimensioned drawing and explains
the individual parameters.

**Build step:** Append `rotor_flux_barrier()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_flux_barrier}}
```

Two fields deserve a closer look.

At **Note 1**, we specify the [material for the interior magnets](materials.md#ferrite).
Had we supplied `None` instead of `Some(ferrite)`, the flux barrier would
have retained its shape, but the magnet spaces would have remained empty.

This behaviour is an implementation detail of `V1rFluxBarrier`. The
[`FluxBarrier`][flux_barrier] trait itself leaves the number and types of
magnets up to the implementation. You could define a flux barrier that
holds no magnets at all, or one that combines several magnet types, for
example a rare-earth main magnet and supporting ferrite magnets.

The `cache` field (**Note 2**) is likewise an implementation detail of
`V1rFluxBarrier`. Unlike the slot profiles we defined on the previous page,
the contour of this flux barrier cannot be determined from its parameters
alone. For example, `yoke_distance` specifies a distance from the yoke
surface, but we haven't specified the yoke radius yet. Even the shape of
the outer ends of the V depends on the neighbouring rotor slots.

We therefore initialise the cache with `None`. When we construct the rotor
core, stem calls [`FluxBarrier::combine`][combine], which calculates the
missing geometric information and stores it in the cache.

A synchronous motor can also have permanent magnets mounted on the rotor
surface. In stem, these magnets are part of the [rotor assembly](assemblies.md)
rather than the rotor core. After the chapter on serialization and
deserialization, we'll see how to describe a [linear motor with surface-mounted
permanent magnets (SPM)](../more_machine_descriptions.md#linear-spm-motor).

[v1r]: https://docs.rs/stem_core/0.4.7/stem_core/flux_barrier/v1r/struct.V1rFluxBarrier.html
[flux_barrier]: https://docs.rs/stem_core/0.4.7/stem_core/flux_barrier/trait.FluxBarrier.html
[combine]: https://docs.rs/stem_core/0.4.7/stem_core/flux_barrier/trait.FluxBarrier.html#method.combine

[^relief-path]: S. Mathis, [*Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik*](https://doi.org/10.26204/KLUEDO/8192), PhD thesis, 2019. Section 8.5.2 (p. 125) introduces the relief path concept; § 8.5.3 (p. 127) discusses its dimensioning.
