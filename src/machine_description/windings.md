# Windings

A _winding_ links the electrical and magnetic circuits of an electric
machine. Currents flowing through its conductors generate a magnetic field.
Conversely, a change in the magnetic flux linking a coil induces a voltage
in it.

The arrangement and interconnection of the coils influence both the
electromagnetic performance of the machine and the cost of manufacturing
it. In stem, a winding specifies which conductors occupy which
[winding zones](cores.md#winding-zones) and how they are connected. For the
FLS-364 V1, we'll use two predefined implementations of the [`Winding`][winding]
trait. The [`stem_winding` README][readme] also demonstrates how to implement
the trait for your own winding type.

In the following sections, we will discuss why the FLS-364 V1 has
[36 stator slots rather than 30](#comparing-winding-layouts), calculate the
[stator phase resistance](#phase-resistance) and investigate how temperature and
rotor current frequency affect the
[resistance and slot leakage inductance of the cage](#which-frequency-does-the-rotor-see).

## Distributed stator winding

### Winding layout

In the _distributed winding_ of the FLS-364 V1, the coil sides of each phase are
spread over several slots per pole. Each coil spans multiple slot pitches, so
the coils overlap at the ends of the stack. Therefore, an alternate term for
this winding type is _overlapping winding_.

The drawing below shows the stator cut open and unrolled. The colours
distinguish the three phases, the grey rectangles represent teeth and
the arrows indicate the reference directions of the coil sides. Follow
one coil from one side to the other: the two sides are nine slot pitches
apart. This is one pole pitch, so we call the coil _full-pitch_.

![Unrolled 36-slot stator winding with three adjacent coil sides per phase belt and overlapping end windings](../img/generated/stator_winding.svg)

With the `cairo` feature of `stem_machine` enabled, you can use
[`Winding::coil_drawables`][drawables] to generate diagrams like this
for any [`Winding`][winding] implementation, including your own.

For *Q* slots, *p* pole pairs and *m* phases, the number of slots per
pole and phase is

<math display="block" aria-label="q equals Q divided by 2 p m, or 36 divided by 4 times 3, which equals 3">
  <mi>q</mi><mo>=</mo>
  <mfrac><mi>Q</mi><mrow><mn>2</mn><mi>p</mi><mi>m</mi></mrow></mfrac>
  <mo>=</mo><mfrac><mn>36</mn><mrow><mn>4</mn><mo>×</mo><mn>3</mn></mrow></mfrac>
  <mo>=</mo><mn>3</mn>
</math>

Since *q* is an integer, we have an _integer-slot winding_.
It is also a _single-layer winding_: each slot contains just one coil side.

Let's build this [`DistributedWinding`][distributed] using
[`DistributedMinimalBuilder`][minimal]. We leave the slot count open so we can
try a second design in a moment.

**Build step:** Append `stator_layout()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_layout}}
```

[`WindingTableConstructor::Tingley`][tingley] assigns a phase and polarity
to each winding zone. `coil_throw_reduction` and `zone_shift` only apply
to double-layer windings and are ignored here.

**Optional experiment:** Replace only `main` and run `cargo run` to
inspect the [winding table][table]. Passing `false` prints just the
repeating part over one pole pair. Try `true` to see all 36 slots.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:winding_table}}
```

<!-- tutorial: output -->
```text
L \ S │  0  1  2  3  4  5  6  7  8  9 10 11 12 13 14 15 16 17
──────┼──────────────────────────────────────────────────────
  0   │  1  1  1 -3 -3 -3  2  2  2 -1 -1 -1  3  3  3 -2 -2 -2
```

Rows represent layers and columns represent slots. Both start at zero,
whereas phase numbers start at one. A zero entry denotes an empty zone.
Compare slots 0–2 with slots 9–11: both groups belong to phase 1, but
the signs are opposite. These are the outgoing and return sides of three
coils.

### Comparing winding layouts

Why did we choose 36 slots in the first place? With 30 slots we'd need
only 15 coils instead of 18, potentially reducing manufacturing costs.
Keeping four poles and three phases gives us *q* = 2.5, a _fractional-slot
winding_. Let's see how this change affects the field produced by the winding.

![Unrolled 30-slot stator winding with 15 coils and phase belts spanning two or three slots](../img/generated/stator_winding_30.svg)

Notice how some groups of adjacent coil sides of the same colour occupy
two slots and others three. These _phase belts_ span 2.5 slots on average.

With balanced sinusoidal three-phase currents, we'd like the stator to
produce a single rotating wave with two pole pairs. In practice, placing
the conductors in discrete slots also produces waves with other pole-pair
counts. In winding theory, these are called _spatial harmonics_.

The _mechanical spatial order_ counts the complete cycles of a wave around
the circumference of the machine. The _electrical spatial order_ counts
the cycles per pole pair of the working wave. The two are related by

<math display="block" aria-label="Mechanical spatial order equals the number of pole pairs times the electrical spatial order">
  <msub><mi>ν</mi><mi mathvariant="normal">mech</mi></msub>
  <mo>=</mo><mi>p</mi>
  <msub><mi>ν</mi><mi mathvariant="normal">el</mi></msub>
</math>

The [`SpatialOrder`][order] enum distinguishes the two conventions.
For the FLS-364 V1 with two pole pairs, `SpatialOrder::Electrical(1)`
and `SpatialOrder::Mechanical(2)` describe the same four-pole wave.

For each order, the _winding factor_ tells us how effectively the contributions
of the coil sides of a phase add up. When we combine all three phases, some
orders cancel. [`Winding::harmonics`][harmonics] returns only the orders that
remain.

**Optional experiment:** Replace only `main` and run `cargo run`. We'll
print the [winding factor][factor] of phase 1 and the [relative amplitude][mmf]
of each resulting magnetomotive force (MMF) wave up to mechanical order 14.
We divide by the working wave's amplitude to express each result as a percentage.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:compare_layouts}}
```

<!-- tutorial: output -->
```text
36 slots: order, winding factor, relative MMF
 2  0.9598  100.00%
10  0.2176    4.53%
14  0.1774    2.64%

30 slots: order, winding factor, relative MMF
 1  0.1000   21.02%
 2  0.9514  100.00%
 4  0.0213    1.12%
 5  0.1000    4.20%
 7  0.1000    3.00%
 8  0.0445    1.17%
10  0.1732    3.64%
11  0.1000    1.91%
13  0.1000    1.62%
14  0.1111    1.67%
```

At orders 10 and 14, the 30-slot winding actually produces smaller
relative amplitudes. But look at mechanical order 1: this two-pole wave
has an electrical order of just 0.5. A winding factor of only 0.1 gives
a wave with 21% of the working wave's amplitude. Why so much?

For the waves that survive the three-phase summation, the MMF amplitude
is proportional to the winding factor *k*<sub>w,ν</sub> divided by the
mechanical order *ν*. Relative to the working wave of order *p*, this gives

<math display="block" aria-label="Relative MMF amplitude equals the winding factor at order nu divided by the working winding factor, times p divided by nu">
  <mfrac>
    <msub><mover><mi>Θ</mi><mo>^</mo></mover><mi>ν</mi></msub>
    <msub><mover><mi>Θ</mi><mo>^</mo></mover><mi>p</mi></msub>
  </mfrac>
  <mo>=</mo>
  <mfrac>
    <msub><mi>k</mi><mrow><mi>w</mi><mo>,</mo><mi>ν</mi></mrow></msub>
    <msub><mi>k</mi><mrow><mi>w</mi><mo>,</mo><mi>p</mi></mrow></msub>
  </mfrac>
  <mfrac><mi>p</mi><mi>ν</mi></mfrac>
</math>

For order 1 we get `(0.1000 / 0.9514) × (2 / 1) ≈ 0.21`. At order 10
the multiplier is only `2 / 10`. This inverse dependence on order is why
the low-order waves deserve particular attention.

The plot extends the comparison to order 40, omitting the working wave at 100%
so the smaller components are easier to see.

![Relative MMF amplitudes for 36 and 30 slots. The 30-slot layout has a pronounced order-1 subharmonic, absent from the 36-slot layout.](../img/generated/stator_harmonics.svg)

The subharmonic wave at order 1 matters particularly for the FLS-364 V1. At
synchronous speed the working wave is stationary relative to the rotor and
induces no voltage in its cage. The two-pole wave of the 30-slot winding rotates
in the opposite direction at twice the speed. At 50 Hz, for example, the rotor
turns at 1500 rpm while this wave travels at 3000 rpm in the opposite direction.
It sweeps past the rotor bars, inducing currents and causing additional losses
even during synchronous operation. Avoiding this subharmonic was a reason for
choosing the 36-slot winding.

### Completing the winding description

We compared the two layouts without specifying a single physical dimension,
material property or turn count. To calculate physical quantities such as
the phase resistance, we now need to complete the winding description. The
[`DistributedBuilder`][builder] used in the following code snippet allows
specifying the parameters for which [`DistributedMinimalBuilder`][minimal]
supplied default values.

**Build step:** Append `stator_winding()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:stator_winding}}
```

Each coil has 30 turns of our [five-strand wire](wires.md#stranded-wire).
With `parallel_paths = 1`, all six coils of a phase are connected in
series. The three phases are connected in star.

[`concentric_coils`][concentric] determines how the outgoing and return
sides are paired. Here the coils all have the same throw. Concentric
coils would nest inside one another with different throws, changing the
end-winding geometry while leaving the winding table unchanged.

We leave `end_winding_half_turn_length_override` at `None` so stem
estimates the length of each end connection. The `end_winding_leakage_coefficient`
is an input to the leakage inductance calculation.

### Phase resistance

Our six coils give us 180 turns in series per phase. Each turn has two
straight sides running through the 165 mm stack. That's already
`180 × 2 × 0.165 m = 59.4 m` of wire before we add the end windings.
This is why [`Winding::resistance`][resistance] needs the core: it provides
the stack length, the slot positions used to estimate the end connections
and the winding zone areas.

**Optional experiment:** Replace only `main` and run `cargo run`. We'll
calculate the resistance of phase 1, then use [`set_wire`][set-wire] to
replace the wire in every coil with the [fill factor description](wires.md#slot-fill-factor-wire).

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:phase_resistance}}
```

<!-- tutorial: output -->
```text
20 °C: StrandedWire 1.0157 Ω, SffWire 1.0157 Ω
120 °C: StrandedWire 1.4148 Ω, SffWire 1.4148 Ω
```

The two descriptions agree for the entire phase, just as they did for
one metre of wire. Try dividing 1.0157 Ω by the resistance per metre at
20 °C (9.4338 mΩ/m). How much of the resulting wire length lies outside
the stack?

## Squirrel-cage rotor winding

### Definition

For the rotor winding, we use a [`SquirrelCageWinding`][cage], which places
a single “wire” (conductor) in each of the 28 rotor slots. In our case,
this is the [rectangular copper bar](wires.md#rotor-wire) defined on the
previous page. Two end rings, one at each end of the core, electrically
connect all the bars. Their dimensions (an axial width of 11 mm and a
radial height of 11.2 mm) are specified by the winding.

**Build step:** Append `rotor_winding()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:rotor_winding}}
```

For the stator, we explicitly specified three phases. In the bar model of a
squirrel-cage winding, each bar represents a separate phase, so the slot
count already determines the number of phases. Slot 0 contains the conductor
of phase 1, slot 1 that of phase 2 and so on.

Unlike a distributed winding, a squirrel cage has no inherent number of
pole pairs. In fact, the winding factor of each individual bar is unity
for every spatial order. We therefore set `pole_pairs` to the mechanical
order of the stator's working wave.

### Current displacement

Recall the [slot leakage field](slots.md#comparing-the-slot-leakage-coefficients)
created by the current in a rotor bar? When the current alternates, the changing
leakage field induces eddy currents within the solid copper. They reinforce the
current near the slot opening and oppose it near the slot bottom. We call this
redistribution of current _current displacement_.

![Longitudinal section through a rotor bar with the rotor core below and the stator across the air gap above. The eddy current reinforces the main current on the air-gap side, where the current density is highest.](../img/generated/current_displacement.svg)

For clarity, the sketch shows the bar extending slightly beyond both ends
of the core. The green curve illustrates how the current density might vary
over the bar height at one instant. The dashed line shows a uniform distribution
of the same total current. The extra current near the slot opening exactly
balances the reduction near the slot bottom.

As the frequency increases, the current becomes more concentrated near
the slot opening. For the same total RMS current, the uneven current
density increases the copper losses. At the same time, less magnetic
energy is stored in the slot. The effective bar resistance therefore
increases and the slot leakage inductance decreases.

Setting [`consider_current_displacement`][displacement] to `true` enables
a [numerical model][calculator] that quantifies the influence of current
displacement on resistance and inductance through two correction factors,
*k*<sub>r</sub> and *k*<sub>x</sub>. Both depend on the rotor current
frequency *f* and, through the conductivity of copper, the temperature *T*.
For our [`SquirrelCageWinding`][cage], the phase resistance and slot leakage
inductance are calculated as follows:

<math display="block" aria-label="Phase resistance equals k r times the DC bar resistance plus the equivalent end-ring resistance">
  <mi>R</mi><mo>(</mo><mi>f</mi><mo>,</mo><mi>T</mi><mo>)</mo><mo>=</mo>
  <msub><mi>k</mi><mi>r</mi></msub><mo>(</mo><mi>f</mi><mo>,</mo><mi>T</mi><mo>)</mo>
  <mo>⋅</mo>
  <msub><mi>R</mi><mtext>bar,DC</mtext></msub><mo>(</mo><mi>T</mi><mo>)</mo>
  <mo>+</mo><msub><mi>R</mi><mtext>ring</mtext></msub><mo>(</mo><mi>T</mi><mo>)</mo>
</math>

<math display="block" style="margin-top: 0.75em" aria-label="Slot leakage inductance equals k x times the slot leakage inductance without current displacement">
  <msub><mi>L</mi><mi>s</mi></msub><mo>(</mo><mi>f</mi><mo>,</mo><mi>T</mi><mo>)</mo><mo>=</mo>
  <msub><mi>k</mi><mi>x</mi></msub><mo>(</mo><mi>f</mi><mo>,</mo><mi>T</mi><mo>)</mo>
  <mo>⋅</mo>
  <msub><mi>L</mi><mrow><mi>s</mi><mo>,</mo><mn>0</mn></mrow></msub>
</math>

Only the bar resistance is corrected. *R*<sub>ring</sub> is the equivalent
contribution of both end rings to one phase. For *L*<sub>s,0</sub>, stem
adds the slot-opening and tooth-tip contributions to the winding-region
inductance we calculated on the [Slots page](slots.md#comparing-the-slot-leakage-coefficients).
At 0 Hz both correction factors equal one.

### Which frequency does the rotor see?

The frequency that matters here is the frequency of the current in the
bar. Even with a fixed 50 Hz supply, it depends on the speed of the rotor
relative to each [spatial harmonic](#comparing-winding-layouts).

| Rotor current frequency | Stator field wave | Rotor speed |
| ---: | --- | ---: |
| 0 Hz | Working wave (zero slip) | 1500 rpm |
| 50 Hz | Working wave at start-up | 0 rpm |
| 75 Hz | Two-pole subharmonic of the 30-slot alternative | 1500 rpm |
| 300 Hz | Fifth and seventh electrical harmonics of the 36-slot winding | 1500 rpm |

For example, the two-pole wave rotates at 3000 rpm opposite to the rotor.
Their relative speed is `3000 + 1500 = 4500 rpm`. With one pole pair,
the wave completes `4500 / 60 = 75` cycles per second as seen by a bar.

Why do two different harmonics give the same frequency? At 1500 rpm a
bar makes 25 revolutions per second. The fifth harmonic (mechanical order
10) travels backwards, so the bar sees `10 × 25 + 50 = 300 Hz`. The
seventh (order 14) travels forwards, but the rotor overtakes it, giving
`14 × 25 − 50 = 300 Hz`. At zero slip the working wave itself induces no
current, so we use 0 Hz as the DC reference.

**Optional experiment:** Replace only `main` and run `cargo run`. We'll
evaluate the same cage at all four frequencies to isolate the effect of
current displacement. We keep `pole_pairs` at two: the harmonics give us
test frequencies, but we're not calculating the currents they induce.
For the tooth-tip contribution to the
[slot leakage inductance][slot-leakage], we'll use the effective air gap
of 0.683 mm that we'll determine when [assembling the machine](machine.md#three-air-gap-widths).

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:current_displacement}}
```

<!-- tutorial: output -->
```text
 20 °C    0 Hz   97.03 µΩ  192.00 nH
 20 °C   50 Hz   98.48 µΩ  191.77 nH
 20 °C   75 Hz  100.27 µΩ  191.48 nH
 20 °C  300 Hz  143.33 µΩ  184.88 nH
120 °C    0 Hz  135.16 µΩ  192.00 nH
120 °C   50 Hz  136.20 µΩ  191.88 nH
120 °C   75 Hz  137.50 µΩ  191.73 nH
120 °C  300 Hz  170.31 µΩ  188.04 nH
```

Sweeping the frequency from 0 to 500 Hz gives us the following curves:

| Phase resistance | Slot leakage inductance |
| --- | --- |
| ![Resistance rises with frequency and is higher at 120 °C than at 20 °C.](../img/generated/rotor_resistance.svg) | ![Slot leakage inductance falls with frequency, more steeply at 20 °C than at 120 °C.](../img/generated/rotor_slot_leakage.svg) |

At 20 °C, increasing the frequency from 0 to 300 Hz raises the phase
resistance by about 48%. At 120 °C the increase is only 26%. Hotter copper
has a higher DC resistance, but its lower conductivity also weakens the
induced eddy currents. You can see the same effect in the smaller drop
in slot leakage inductance at 120 °C.

## Closing thoughts

Recall our [comparison of the 36-slot and 30-slot stator windings](#comparing-winding-layouts).
We identified the counter-rotating two-pole wave in the 30-slot design
without having to specify the core dimensions or the wire.

Once we added information about the wire and the core geometry, we could use
the same winding abstraction to calculate the stator phase resistance. For the
rotor winding, we revisited the
[slot leakage field](slots.md#comparing-the-slot-leakage-coefficients).
By again combining the winding with its core, we investigated how current
displacement affects both the phase resistance and the slot leakage inductance.

This is what we meant in the [introduction](../introduction.md) by using
stem as a toolbox. If you're interested in winding theory alone, you can
use [`stem_winding`][readme] directly, without having to construct a core
or even depend on `stem_machine`. Enabling the `stem_core` feature of
`stem_winding` gives you access to additional functionality such as
resistance and leakage inductance calculations.

So far, we've passed the core explicitly to the winding whenever a calculation
required it. On the [next page](assemblies.md), we'll combine each winding
with its corresponding core in an assembly.

[cage]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/squirrel_cage/struct.SquirrelCageWinding.html
[displacement]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/squirrel_cage/struct.SquirrelCageWinding.html#method.consider_current_displacement
[calculator]: https://docs.rs/stem_slot/0.5.5/stem_slot/current_displacement/struct.CurrentDisplacementCalculator.html
[slot-leakage]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.slot_leakage_inductance
[winding]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html
[readme]: https://crates.io/crates/stem_winding/0.3.0
[drawables]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.coil_drawables
[minimal]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/distributed/struct.DistributedMinimalBuilder.html
[tingley]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding_table/enum.WindingTableConstructor.html#variant.Tingley
[table]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.winding_table
[order]: https://docs.rs/stem_types/0.1.0/stem_types/enum.SpatialOrder.html
[harmonics]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.harmonics
[factor]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.winding_factor
[mmf]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.relative_mmf_amplitude
[distributed]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/distributed/struct.DistributedWinding.html
[builder]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/distributed/struct.DistributedBuilder.html
[concentric]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/distributed/struct.DistributedWinding.html#method.concentric_coils
[resistance]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/trait.Winding.html#method.resistance
[set-wire]: https://docs.rs/stem_winding/0.3.0/stem_winding/winding/distributed/struct.DistributedWinding.html#method.set_wire
