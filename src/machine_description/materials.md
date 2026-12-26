# Materials

On this page, we'll define the copper used in the stator winding and rotor
cage, the ferrite for the interior magnets and the electrical steel used
for the lamination in both cores.

## Copper

As a first approximation, let's treat copper's mass density and electrical
resistivity as constants. We leave the other properties, such as specific
heat capacity, at their defaults.

**Build step:** Append `copper_const()` to `src/main.rs`, outside `main`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:constant_copper}}
```

Four aspects are worth a closer look:

- `Arc<Material>` lets us reuse the return value of the function across multiple
  motor components without copying the material data. For example, each wire of
  a winding has its own `Arc<Material>` instance.
- In the [database example](../serialization_and_deserialization.md#reusing-materials),
  we use the name `Copper` to look up a `Material` entry.
- The [`uom`](https://crates.io/crates/uom) crate encodes the dimensions of a
  [`Quantity`](https://docs.rs/uom/0.36.0/uom/si/struct.Quantity.html) in its
  type. Try passing the resistivity to `set_mass_density` instead. Rust will
  reject the program at compile time.
- `.into()` wraps each quantity in a
  [`VarQuantity`](https://docs.rs/var_quantity/0.7.0/var_quantity/struct.VarQuantity.html)
  that represents a constant.

`VarQuantity` lets us use either a constant or a function without changing how
we evaluate the property. For example, the resistivity of copper can be modeled
with a first-order [Taylor series](https://en.wikipedia.org/wiki/Taylor_series)
instead:

> `ρ(T) = ρ_ref [1 + α(T − T_ref)]`

Here, `ρ_ref` is the resistivity at `T_ref = 20 °C` and `α = 0.00393 K⁻¹`
is the relative change in resistivity per kelvin at that temperature.
The temperature-dependent description uses
[`FirstOrderTaylor`](https://docs.rs/var_quantity/0.7.0/var_quantity/unary/first_order_taylor/struct.FirstOrderTaylor.html)
from [`var_quantity`](https://crates.io/crates/var_quantity).

**Build step:** Keep `copper_const()` and append `copper()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:variable_copper}}
```

At **Note 1**, `FirstOrderTaylor::new` takes three values of type
[`DynQuantity`](https://docs.rs/dyn_quantity/0.6.2/dyn_quantity/quantity/struct.DynQuantity.html)
from the [`dyn_quantity`](https://crates.io/crates/dyn_quantity) crate.
Unlike `Quantity`, `DynQuantity` carries its dimensions at runtime. The
constructor checks that `α` has units of inverse temperature, so that
`α(T − T_ref)` is dimensionless and can be added to 1.

At **Note 2**, `VarQuantity::new` evaluates the function without any inputs
and checks that the result has the dimensions of electrical resistivity.
For `FirstOrderTaylor`, the result in that case is `ρ_ref`.

**Optional experiment:** Replace `main` and run `cargo run` to compare the
two models. We pass the same temperature to both using `.into()` to convert
it to a `DynQuantity`. The constant model ignores this input.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:copper_resistivity}}
```

<!-- tutorial: output -->
```text
Resistivity of copper_const at 20 °C: 1.7857e-8 Ω·m
Resistivity of copper at 20 °C: 1.7857e-8 Ω·m
Resistivity of copper_const at 120 °C: 1.7857e-8 Ω·m
Resistivity of copper at 120 °C: 2.4875e-8 Ω·m
```

The models agree at 20 °C. Heating the copper from 20 °C to 120 °C raises
its resistivity by 39.3% in the linear model. We'll see the same increase
in the [stator phase resistance](assemblies.md#stator-phase-resistance).

## Ferrite

For the ferrite in the rotor magnets, we'll assume a constant mass density
of 4950 kg/m³ and a constant relative permeability of 1.05.
We'll reuse `FirstOrderTaylor` for the remanent flux density. At 20 °C the
remanence is 0.43 T. It decreases as the magnets heat up, so this time
the temperature coefficient is negative.

What happens if we extrapolate far enough? The linear model eventually
returns a negative value, even though we're modelling the magnitude of
the remanence. The copper model has a similar limitation: extrapolate to
low enough temperatures and the resistivity becomes negative.

We can keep the linear approximation and impose a lower bound of 0 T with
`VarQuantity::clamp`. This is function composition: for each temperature
`T`, we first evaluate the linear function `f(T)`, then take the larger of
`f(T)` and 0 T. We leave the upper bound at infinity.

**Build step:** Append `ferrite_remanence()` and `ferrite()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:ferrite}}
```

**Optional experiment:** Compare the two functions at 20 °C and 120 °C.
Then deliberately extrapolate to 650 °C to see when the clamp makes a
difference.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:compare_remanence}}
```

<!-- tutorial: output -->
```text
20 °C: linear 0.4300 T, clamped 0.4300 T
120 °C: linear 0.3555 T, clamped 0.3555 T
650 °C: linear -0.0395 T, clamped 0.0000 T
```

The clamp enforces the lower bound without changing any nonnegative result.
It doesn't extend the range of validity of the linear approximation.
In particular, the temperature at which the straight line reaches zero
(about 597 °C) is not a prediction of the ferrite's Curie temperature.
To predict the remanence over a wider temperature range, we'd need a more
detailed model validated against measurements over that range.

> One might argue that clamping the remanence is of little practical
> relevance, since the Curie temperature of the ferrite is considerably
> lower. However, an iterative solver may encounter extreme temperatures
> during intermediate iterations, even if the final solution lies well
> within the intended operating range.
>
> It is therefore important that material models remain numerically
> well-behaved even outside their range of physical validity. Nonphysical
> results, such as a negative remanence magnitude, can adversely affect
> convergence.

## Electrical steel

### Magnetization characteristic

The electrical steel typically used in the laminated cores of electrical
machines is ferromagnetic. Its permeability varies nonlinearly with the
magnetic field strength *H*. In electrical machine design, this behaviour
is often modelled by interpolating between measured data points.

Each data point pairs the magnetic field strength *H* in a sample of
electrical steel with the corresponding magnetic flux density *B*. Here we
neglect hysteresis and represent the relationship between these two quantities
by a single-valued magnetization curve *B(H)*.

For *H* > 0, the ratio `B/H` gives the permeability of the steel at that
point on the curve. Dividing by the
[vacuum permeability](https://en.wikipedia.org/wiki/Vacuum_permeability)
`μ₀` gives the dimensionless relative permeability `μᵣ`:

> `μᵣ = B / (μ₀ H)` or, equivalently, `B = μ₀ μᵣ H`

`stem_material` offers the [`FerromagneticPermeability`][permeability]
function for describing this behaviour. We supply the field strengths and
flux densities in two arrays. Entries at the same index form a point on
the magnetization curve. In this example, we'll use the data for
[M270-50A][steel-data], the electrical steel used in both cores of the example
motor.

**Build step:** Append the data and `steel_permeability()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:permeability}}
```

| Sheet data near the knee of the curve | Permeability of the laminated stack |
| --- | --- |
| ![The tabulated flux density rises steeply at first, then levels off as the field strength approaches 1600 A/m.](../img/generated/steel_magnetization.svg) | ![At low stack flux densities the data points rise towards a maximum, while the model holds the permeability at that maximum. Beyond the peak the curve follows the falling data points.](../img/generated/steel_permeability.svg) |

Why is the green permeability curve flat at low flux densities? The blue dots
in the right-hand plot show `μᵣ` calculated from the measured data, taking into
account the iron fill factor discussed below. To improve stability in iterative
calculations, [`FerromagneticPermeability`][permeability] replaces the initial
rise with a horizontal line at the maximum permeability. The model curve then
decreases as the steel saturates.

When the steel is far from saturation, its permeability is usually so high that
the air gap accounts for most of the reluctance along the main flux path. That
explains why even a model that neglects the steel's reluctance entirely can give
a good estimate of the main flux. As parts of the core saturate,
[accurately modelling their permeability][saturation] becomes much more
important.

What if the initial rise matters in your application? You can define your own
permeability model and implement the [`QuantityFunction`][quantity-function]
trait for it. You can then pass your model to `VarQuantity::new` just like
any of the predefined models introduced so far.

At **Note 1**, we define `IRON_FILL_FACTOR`. In an electrical machine, the
stator and rotor cores are typically built up from thin sheets of electrical
steel, electrically insulated from one another to limit eddy currents. The
magnetization characteristic, however, describes the steel itself, without
the insulation.

The iron fill factor *k*<sub>Fe</sub> specifies the fraction of the
total stack thickness occupied by steel. For the M270-50A used in our
example motor, the data sheet specifies a value of 95%.

Consequently, the magnetization characteristic of the stack differs from
that of an individual steel sheet. For flux parallel to the sheets, the
magnetic field strength *H* is the same in both materials. To obtain the
average flux density across the full cross section of the stack, stem
weights the flux densities in the steel and the nonmagnetic insulation
by their respective area fractions:

> *B*<sub>stack</sub> = *k*<sub>Fe</sub> *B*<sub>steel</sub> + (1 − *k*<sub>Fe</sub>) μ₀ *H*

At 583 A/m, the flux density in the steel is 1.36 T, but the stack
average is about **1.29 T**. We'll use the same factor in the
[cores](cores.md) to calculate how much steel they contain.

At **Note 2**, `MagnetizationCurve::new` checks that the arrays have equal
length and that the fill factor lies between zero and one.
`FerromagneticPermeability::from_magnetization` then builds two splines
so we can evaluate the stack's relative permeability given either *H* or
*B*<sub>stack</sub>.

### Iron losses

We neglected hysteresis when defining the magnetization curve. When the
magnetic field cycles, however, changes in the steel's magnetization dissipate
energy as heat - the so-called hysteresis losses.

A changing flux also induces eddy currents in the electrically conductive
steel. The steel's electrical resistance turns some of that energy into
heat. Insulating the laminations from one another limits these currents.

As a first approximation, let's assume the flux density in the steel varies
sinusoidally. The Jordan loss model[^jordan-model] separates the two
mechanisms: at a fixed peak flux density, hysteresis loss grows linearly
with frequency, while eddy-current loss grows quadratically.

Electrical steel data sheets commonly report specific iron loss at
50 Hz and 1.5 T. The Jordan model in stem uses this established reference
point so that coefficients supplied on the same basis can be used directly.
For frequency *f* and peak flux density *B̂* in the steel, define
`r = f / (50 Hz)` and `b = B̂ / (1.5 T)`. The specific iron loss in W/kg is:

> *p*<sub>Fe</sub> = (*k*<sub>h</sub> *r* + *k*<sub>ec</sub> *r*²) *b*²

For brevity, the following example uses the loss coefficients already
determined for M270-50A.[^m270-loss-coefficients] Alternatively,
[`JordanModel`][jordan_model] can determine the coefficients directly from
measured loss curves by least-squares fitting. See the
[`stem_material` README][jordan] for an example.

**Build step:** Append `steel_losses()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:losses}}
```

### Material

We can now combine the mass density, relative permeability and specific
iron losses into a single material definition for M270-50A.

**Build step:** Append `electrical_steel()` to `src/main.rs`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/machines/fls_364_v1.rs:steel}}
```

When evaluating the electrical resistivity of copper, we supplied a single
temperature. The Jordan model, however, needs both the frequency and the peak
flux density. This is why `eval` accepts a slice of `DynQuantity`: different
material properties can depend on different numbers of operating conditions.

In case of a missing condition, each function wrapped by `VarQuantity` needs to
handle missing inputs individually. The `FirstOrderTaylor` function from the
copper section, for example, returns the reference copper resistivity `ρ_ref` if
no temperature is supplied. `JordanModel` treats a missing frequency or peak
flux density as zero. Hence, if one of frequency or peak flux density is
missing, the model returns zero loss without reporting an error.

**Optional experiment:** Keep the peak flux density in the steel at 1.5 T
and compare the losses at 50 Hz and 100 Hz. Then supply only the peak flux
density to see what happens when the frequency is missing.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:iron_losses}}
```

<!-- tutorial: output -->
```text
50 Hz: 2.7067 W/kg
100 Hz: 6.6088 W/kg
Frequency omitted: 0.0000 W/kg
```

## Closing thoughts

All functionality shown in this chapter is provided by the
[`stem_material`](https://crates.io/crates/stem_material) crate and is simply
reexported by `stem_machine`. As stated in the introduction, stem is a modular
toolbox. If you only need the shown functionality to build your own physics
program on top of it, you can depend on `stem_material` directly - it is
designed to stand on its own. This is true for all crates within the framework.

On the next page, we'll define the [stator and rotor slots](slots.md).

[steel-data]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/database/Material/M270-50A.yaml
[permeability]: https://docs.rs/stem_material/latest/stem_material/ferromagnetic_permeability/struct.FerromagneticPermeability.html
[jordan_model]: https://docs.rs/stem_material/latest/stem_material/jordan_loss_model/struct.JordanModel.html
[saturation]: https://modelica.org/events/conference2008/sessions/session2d2.pdf
[quantity-function]: https://docs.rs/var_quantity/latest/var_quantity/trait.QuantityFunction.html
[jordan]: https://crates.io/crates/stem_material

[^jordan-model]: A. Krings and J. Soulard, [*Overview and Comparison of Iron Loss Models for Electrical Machines*](https://kth.diva-portal.org/smash/get/diva2:472996/FULLTEXT01.pdf), 2010, Eq. (2). The paper writes the model in terms of unnormalized frequency and peak flux density.

[^m270-loss-coefficients]: S. Mathis, [*Permanentmagneterregte Line-Start-Antriebe in Ferrittechnik*](https://doi.org/10.26204/KLUEDO/8192), PhD thesis, 2019, § 5.2, pp. 78–79. Equation (5.38) gives the normalized model; p. 79 reports the fitted M270-50A coefficients: 2.109 W/kg for hysteresis and 0.5977 W/kg for eddy currents.
