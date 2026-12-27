# Wires

A _wire_ describes the cross section and material of an electrical conductor.
In the stator winding of the FLS-364 V1, we use wires to form the turns of a
coil. In the rotor winding, each wire represents an entire cage bar.

As with slots and flux barriers, the [`Wire`][wire] trait allows us to define
our own wire types. For this machine, however, the predefined types provided
by [`stem_wire`](https://crates.io/crates/stem_wire) are sufficient.

| Stator: Stranded wire | Rotor: Rectangular bar |
| --- | --- |
| ![Two smaller copper strands above three larger ones, each surrounded by blue insulation](../img/generated/stator_wire.svg) | ![A solid rectangular copper bar without insulation](../img/generated/rotor_bar.svg) |

The cross sections are drawn at different scales so we can see the insulation
in blue. The arrangement of the strands is illustrative.

## Stator wire

### Stranded wire

Wire manufacturers usually offer a range of standard diameters. By combining
several individual wires (or _strands_) into a single _stranded wire_, we
can obtain conductor cross sections that aren't available as a single
standard wire. This allows us to make better use of the available slot
space for a given number of turns.

Each turn of the FLS-364 V1 stator winding contains two strands of 0.67 mm
diameter and three of 0.71 mm diameter. The five strands conduct in parallel
within each turn. We'll see how the coils themselves are connected on the
[next page](windings.md#distributed-stator-winding).

In this example, each strand is a [`RoundWire`][round]. The strand diameters
refer to the bare copper, hence twice the insulation thickness must be
added to the bare diameter to obtain the insulated diameter. A
[`WireGroup`][group] records the number of identical strands and all groups
together form a [`StrandedWire`][stranded].

**Build step:** Append `stator_wire()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_wire}}
```

**Optional experiment:** Replace only `main` and run `cargo run`. We'll use
[`Wire::resistance`][resistance] to calculate the DC resistance of 1 m of
our bundle at 20 °C and 120 °C.
We'll also check how much of the [winding zone](cores.md#winding-zones)
the 30 turns of a coil occupy. In our single-layer winding, the zone
occupies the entire winding area of the slot (about 130.81 mm²).

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:wire_resistance}}
```

<!-- tutorial: output -->
```text
Copper: 1.8929 mm²
Including insulation: 2.5033 mm²
Conductor fill factor: 0.43413038
Overall fill factor: 0.57413742
Resistance at 20 °C: 9.4338 mΩ
Resistance at 120 °C: 13.1413 mΩ
```

The first two areas refer to a single turn. Multiplying each by 30 and
dividing by the winding zone area gives the two _slot fill factors_.
Copper alone occupies 43.4% of the zone. Including insulation, the strands
occupy 57.4%.

Notice that most methods of [`Wire`][wire] require both the winding zone
area and the number of turns. Some wire types need this information to
determine their conductor cross section, whereas a `RoundWire` already
knows its cross section from its dimensions.

Try changing `turns` from `30` to `20`. Both fill factors decrease, but
the resistance of 1 m stays the same: the five strand diameters still
determine the copper cross section.

### Slot fill factor wire

Suppose we know the fill factors but have no information about the shape,
dimensions or number of individual conductors. We can still describe the
winding using [`SffWire`][sff]. This time the fill factors are inputs. To find the
copper cross section per turn, stem reverses the slot fill factor equation:

<math display="block" aria-label="Copper area per turn equals the conductor fill factor times the winding zone area divided by the number of turns">
  <msub><mi>A</mi><mi mathvariant="normal">Cu</mi></msub><mo>=</mo>
  <msub><mi>k</mi><mi mathvariant="normal">Cu</mi></msub>
  <mfrac><msub><mi>A</mi><mi mathvariant="normal">zone</mi></msub><mi>N</mi></mfrac>
</math>

Here *k*<sub>Cu</sub> is the conductor fill factor, *A*<sub>zone</sub> is
the winding zone area and *N* is the number of turns. The overall fill
factor gives the area including insulation in the same way.

We use the fill factors from the 30-turn example, keeping eight decimal places
to avoid visible rounding differences in the resistance.

**Build step:** Keep `stator_wire()` and append `stator_wire_sff()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_wire_sff}}
```

**Optional experiment:** Replace only `main` and run `cargo run` to compare
the two descriptions for the same metre of wire.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:compare_wires}}
```

<!-- tutorial: output -->
```text
20 °C: StrandedWire 9.4338 mΩ, SffWire 9.4338 mΩ
120 °C: StrandedWire 13.1413 mΩ, SffWire 13.1413 mΩ
```

Now try 20 turns again. With `SffWire`, the same amount of copper in the
zone is shared among fewer turns. Each turn gets a larger cross section,
so the resistance per metre falls to two thirds of its previous value
(from 9.4338 mΩ to 6.2892 mΩ at 20 °C).

On the [next page](windings.md#distributed-stator-winding), try replacing
`stator_wire(copper)` with `stator_wire_sff(copper)` in `stator_winding()`.
With the original 30 turns and slot geometry, you should get the same
[stator phase resistance](assemblies.md#stator-phase-resistance) and
[combined mass of both assemblies](machine.md#definition) to the precision shown.

## Rotor wire

Each of the 28 rotor slots contains a single rectangular copper bar,
5.5 mm high and 6.7 mm wide. Unlike the stator winding, the rotor cage
has no adjacent turns within a slot that need to be insulated from one
another. The voltages induced in the individual bars are also typically
low. Rotor bars are therefore usually installed without electrical
insulation.

We use a [`RectangularWire`][rectangular] to describe the bar cross section.
The end rings connecting the bars have a different cross section, which
we'll specify when defining the
[rotor winding](windings.md#squirrel-cage-rotor-winding).

**Build step:** Append `rotor_bar()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_bar}}
```

**Optional experiment:** Replace only `main` and run `cargo run` to
calculate the conductor and overall cross-sectional areas of a rotor bar.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:bar_area}}
```

<!-- tutorial: output -->
```text
Rotor bar: 36.85 mm² of copper, 36.85 mm² overall
```

Both areas are identical because the bar has no insulation.

Notice that [`conductor_area()`][conductor-area] and
[`overall_area()`][overall-area] require neither the winding zone area nor
the number of turns. These are inherent methods of
[`RectangularWire`][rectangular], whose dimensions already determine both
areas.

Their counterparts in the [`Wire`][wire] trait are
[`Wire::effective_conductor_area`][effective-conductor-area] and
[`Wire::effective_overall_area`][effective-overall-area], which we
encountered in the [first experiment](#stranded-wire) on this page.

[wire]: https://docs.rs/stem_wire/0.4.1/stem_wire/wire/trait.Wire.html
[rectangular]: https://docs.rs/stem_wire/0.4.1/stem_wire/rectangular/struct.RectangularWire.html
[conductor-area]: https://docs.rs/stem_wire/0.4.1/stem_wire/rectangular/struct.RectangularWire.html#method.conductor_area
[overall-area]: https://docs.rs/stem_wire/0.4.1/stem_wire/rectangular/struct.RectangularWire.html#method.overall_area
[effective-conductor-area]: https://docs.rs/stem_wire/0.4.1/stem_wire/wire/trait.Wire.html#tymethod.effective_conductor_area
[effective-overall-area]: https://docs.rs/stem_wire/0.4.1/stem_wire/wire/trait.Wire.html#tymethod.effective_overall_area
[resistance]: https://docs.rs/stem_wire/0.4.1/stem_wire/wire/trait.Wire.html#method.resistance
[round]: https://docs.rs/stem_wire/0.4.1/stem_wire/round/struct.RoundWire.html
[group]: https://docs.rs/stem_wire/0.4.1/stem_wire/stranded/struct.WireGroup.html
[stranded]: https://docs.rs/stem_wire/0.4.1/stem_wire/stranded/struct.StrandedWire.html
[sff]: https://docs.rs/stem_wire/0.4.1/stem_wire/sff/struct.SffWire.html
