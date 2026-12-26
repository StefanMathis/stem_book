# Stator and rotor assemblies

On the [Magnetic cores](cores.md) page, we characterised the core as the
backbone of a stator or rotor assembly, serving as a mounting point for
components such as windings, magnets and sleeves.

We've already encountered a practical reason for combining these components.
To calculate the [stator phase resistance](windings.md#phase-resistance),
we had to tell the winding which core it was wound on. We'd have to supply
the same core again to calculate the slot leakage inductance. Why not
combine the two once and ask the resulting stator assembly for both properties?

In stem, an _assembly_ describes one side of the air gap. It combines a
magnetic core with any winding, surface magnets or sleeve mounted on it.
Like magnetic cores, assemblies come in two variants: [`RotAssembly`][rot-assembly]
for rotary machines and [`LinAssembly`][lin-assembly] for linear machines.
A machine consists of two assemblies of the same type, one representing
the stator and the other the rotor.

## Definition

As a rotary motor, the FLS-364 V1 is composed of two
[`RotAssembly`][rot-assembly] instances. Both contain a winding, but neither has
surface magnets or a sleeve. The ferrite magnets sit inside the rotor core and
are already part of its description.

| Stator assembly | Rotor assembly |
| --- | --- |
| ![Stator assembly with winding zones coloured by phase](../img/generated/stator_assembly.svg) | ![Rotor assembly with cage winding zones near the air gap and magnet pairs in the V-shaped flux barriers](../img/generated/rotor_assembly.svg) |

The two functions below take the materials as arguments, just like our
[core](cores.md) and [winding](windings.md) constructors. This lets us
inspect either assembly on its own or share the same steel and copper
definitions when we build both.

**Build step:** Append `stator()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator}}
```

**Build step:** Append `rotor()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor}}
```

Notice that both functions return the same type. Whether an assembly lies
inside or outside the air gap is determined by its [core geometry](cores.md).
Either assembly can rotate. A standalone [`RotAssembly`][rot-assembly] defaults
to the stator role, so we call `set_is_stator(false)` for our rotor.

Both functions return a `Result` because [`RotAssembly::new`][new] checks
whether the components are compatible. In particular, the components
[must not collide][assembly-check], and if a winding is present, its slot
and pole-pair counts must match those of the core.

If you followed the [custom slot extension](slots.md#defining-your-own-slot),
try replacing `Arc::new(rotor_slot())` with `Arc::new(CustomRotorSlot)` in
`rotor()`. The same cage fits either profile.

## Stator phase resistance

On the [Windings page](windings.md#phase-resistance), we calculated the
phase resistance by calling `winding.resistance(core.as_core_ref(), phase)`.
Now that our `RotAssembly` holds both the winding and its core, we can ask
the stator directly: `stator.resistance(phase)`. The same approach works
for inductances, as we'll see when calculating the rotor slot leakage
inductance below.

The [`AssemblyExt`][ext] extension trait provides these methods for both
`RotAssembly` and `LinAssembly`. We brought the trait into scope at the
start of the tutorial with `use stem_machine::prelude::*;`.

**Optional experiment:** Replace only `main` and run `cargo run`. How do
the results for phase 1 compare with those from the winding experiment?

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:assembly_resistance}}
```

<!-- tutorial: output -->
```text
20 °C: 1.0157 Ω
120 °C: 1.4148 Ω
```

Both values match. The assembly delegates the calculation to its winding and
supplies its own core.

## Three air-gap widths?

In the [current displacement experiment](windings.md#which-frequency-does-the-rotor-see)
we supplied an _effective air gap_ of 0.683 mm to calculate the tooth-tip
contribution to the rotor slot leakage inductance. But with a stator bore
radius of 55.0 mm and a rotor radius of 54.4 mm, isn't the _geometric air gap_
just 0.600 mm? And what about the _core air gap_ required by methods such
as [`AssemblyExt::carter_factor`][carter]?

### Geometric and core air gaps

The _geometric air gap_ is the clearance between the stator and rotor.
The _core air gap_ is the distance between the nominal air-gap surfaces
of the two magnetic cores. Since no component of the FLS-364 V1 protrudes
into the gap, both widths are 0.600 mm. The [`stem_machine` documentation][air-gap]
illustrates an example where both values differ.

### Effective air gap

If the surface of a magnetic core facing the air gap is not smooth, the
magnetic field is generally distributed unevenly along the air gap.
Recesses in the core surface, such as slot openings, reduce the magnetic
permeance of the air gap.

In electrical machine theory, we account for this effect by introducing
an _effective air gap_. Imagine replacing both cores with smooth ones.
How far apart would we have to place them to obtain the same air-gap
permeance?

To calculate this distance, we multiply the core air gap by two correction
factors, the _Carter factors_ of the stator and rotor:

<math display="block" aria-label="Effective air gap equals the stator Carter factor times the rotor Carter factor times the core air gap">
  <msub><mi>δ</mi><mtext>eff</mtext></msub><mo>=</mo>
  <msub><mi>k</mi><mtext>C,s</mtext></msub><mo>⋅</mo>
  <msub><mi>k</mi><mtext>C,r</mtext></msub><mo>⋅</mo>
  <msub><mi>δ</mi><mtext>core</mtext></msub>
</math>

Remember the [Carter factor model](cores.md#definition) we specified when
defining the cores? This model determines the Carter factor for each core.
For a smooth core, the Carter factor is simply 1.

### Setting the air-gap widths

Unlike [`Winding::slot_leakage_inductance`][winding-leakage] on the previous
page, [`AssemblyExt::slot_leakage_inductance`][assembly-leakage] doesn't
require us to specify the effective air gap. Since assemblies are usually
part of a machine whose air-gap widths are known, we can simply call
`machine.stator().slot_leakage_inductance(phase)`.

But where does the air-gap width come from?

Each assembly stores its [core air gap][core-gap] and
[effective air gap][effective-gap] internally. By default, both are set
to infinity, representing a standalone assembly without a counterpart.
We can supply positive finite values to account for the presence of a second
assembly. When we combine two assemblies into a machine, stem calculates
and sets these values automatically.

**Optional experiment:** Replace only `main` and run `cargo run`. Instead
of letting stem determine the air-gap widths automatically, let's calculate
them ourselves.

Since our stator surrounds the rotor, we subtract the rotor radius from the
stator radius. Use the assembly radii for the clearance and the core radii for
the core gap. Set the core gap on both assemblies *before* asking for their
[Carter factors][carter]: each factor depends on the width of that gap.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:air_gaps}}
```

<!-- tutorial: output -->
```text
Geometric air gap: 0.600 mm
Core air gap: 0.600 mm
Carter factors: stator 1.0914, rotor 1.0424
Effective air gap: 0.683 mm
Rotor slot leakage at 20 °C and 300 Hz: 184.84 nH
```

The stator slots alone increase the effective gap by about 9%, while the
rotor slots increase it by a further 4% relative to that value. Neither
correction changes the clearance available to the rotor.

| Width | FLS-364 V1 | Where to query it |
| --- | ---: | --- |
| Geometric | 0.600 mm | `machine.geometric_air_gap()` |
| Core | 0.600 mm | `stator.core_air_gap()` or `rotor.core_air_gap()` |
| Effective | ≈ 0.683 mm | `stator.effective_air_gap()` or `rotor.effective_air_gap()` |

Did you notice the small difference from the 184.88 nH we obtained on the
Windings page? We rounded the effective gap to 0.683 mm there. Here the
rotor uses the full calculated value. Try passing `Length::new::<millimeter>(0.683)`
to `rotor.set_effective_air_gap()` to reproduce the earlier result.

## Caching

In a simulation, we might call `stator.resistance(phase)` thousands of times.
Calculating the phase resistance involves determining the wire length,
including the end windings, and the conductor cross-sectional area. Why
repeat these calculations if neither the core nor the winding has changed?

Some properties that require no further inputs, such as the pole coverage,
are calculated once during assembly construction. Calling
[`pole_coverage()`][pole-coverage] simply returns the precomputed value.

For calculations that depend on additional arguments, such as
[`AssemblyExt::resistance`][resistance], stem offers bounded, thread-safe
LRU caches. When a cache fills up, it evicts the **L**east **R**ecently
**U**sed entries to make room for new ones. These caches require an extra
dependency, so stem makes them optional. To enable the `caching` feature,
change the dependency in `Cargo.toml`:

```toml
stem_machine = { version = "=0.2.0", features = ["caching"] }
```

With this feature enabled, assemblies with a winding use these caches by
default. You can check whether caching is active using
[`caching_enabled()`][enabled] and [enable or disable it][enable] for each
assembly individually.

For example, `stator.resistance(phase)` caches the
`VarQuantity<ElectricalResistance>` for the specified phase rather than
its numerical value at a particular temperature. We can therefore still
evaluate it at both 20 °C and 120 °C, just as we did above.

Changing the core air gap or the effective air gap automatically clears the
assembly's dynamic caches so that subsequent calculations use the new
air-gap widths.

## Closing thoughts

We could calculate the stator phase resistance without knowing anything
about the rotor. For the rotor slot leakage inductance, even the openings
of the *stator* slots mattered.

On the [next page](machine.md), we'll combine both assemblies into a
machine and let stem determine the air gaps for us.

[rot-assembly]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.RotAssembly.html
[lin-assembly]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.LinAssembly.html
[air-gap]: https://docs.rs/stem_machine/0.2.0/stem_machine/#air-gap
[new]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.RotAssembly.html#method.new
[ext]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html
[core-gap]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.core_air_gap
[effective-gap]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.effective_air_gap
[winding-leakage]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.slot_leakage_inductance
[assembly-leakage]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.slot_leakage_inductance
[carter]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.carter_factor
[pole-coverage]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.pole_coverage
[resistance]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.resistance
[enabled]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/trait.AssemblyExt.html#method.caching_enabled
[enable]: https://docs.rs/stem_machine/0.2.0/stem_machine/assembly/struct.RotAssembly.html#method.enable_caching
[assembly-check]: https://docs.rs/stem_core/0.4.7/stem_core/core/ext/trait.CoreExt.html#method.assembly_check
