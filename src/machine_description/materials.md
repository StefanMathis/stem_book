# Materials

On this page, we will define the electrical steel lamination steel used in
stator and rotor core, the copper used in both stator and rotor windings and the
ferrite for the interior magnets.

## Copper: from a reference value to a temperature law

The FLS-364 V1 uses copper in both the stator winding and the rotor cage.
Let's start with its density and electrical resistivity at 20 °C.
Append this function to `src/main.rs`, outside `main`:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:constant_copper}}
```

`MassDensity::new::<kilogram_per_cubic_meter>(8920.0)` tells stem what
the number `8920.0` means. The [`uom`](https://docs.rs/uom) crate keeps
track of the physical dimensions. Try passing the resistivity to
`set_mass_density` instead. Rust will reject the program.

Why the `.into()`? A `Material` stores its resistivity as a
`VarQuantity<ElectricalResistivity>`. So far we've supplied a constant.
What if we want to calculate the winding resistance at **120 °C**?

Keep `copper_at_20_c()` and append a second function. It uses the first
one to obtain the reference resistivity and replaces it with a linear
approximation around 20 °C:

> `ρ(T) = ρ_ref [1 + α(T − T_ref)]`

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:variable_copper}}
```

`eval(&[])` needs no inputs because the original resistivity is constant.
The new law takes a temperature. `DynQuantity` carries the dimensions of
the inputs at runtime, while `VarQuantity` fixes the result type.

The reference temperature is 20 °C (293.15 K). The coefficient
`α = 0.00393 K⁻¹` describes the **relative** change per kelvin of
temperature difference. Heating the winding from 20 °C to 120 °C therefore
increases its resistivity by 39.3%.

We return the material in an `Arc` so that both windings can share it.
Cloning the `Arc` gives us another reference to the same material.

**Optional experiment:** Replace `main` and run `cargo run`. The unit
in `get::<ohm_meter>()` specifies how to express the result. You'll see
the same 39.3% increase later in the [stator phase resistance](machine.md#evaluate-properties).

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:copper_resistivity}}
```

## Ferrite: density and remanence

The remanent flux density of the rotor magnets also changes with
temperature. We can reuse `FirstOrderTaylor`, this time with a **negative**
coefficient: the remanence falls from 0.43 T at 20 °C as the magnets heat up.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:ferrite}}
```

## Electrical steel

### Magnetization characteristic

Both cores use M270-50A laminations. Near saturation, increasing the
field strength *H* from 583 to 1583 A/m raises the flux density *B* in
the steel by only about 0.1 T. How do we describe that behaviour?

Supply the magnetization curve as two arrays. Entries at the same index
form a pair of values from the [M270-50A data][steel-data].

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:permeability}}
```

| Sheet data near the knee of the curve | Permeability of the laminated stack |
| --- | --- |
| ![The tabulated flux density rises steeply at first, then levels off as the field strength approaches 1600 A/m.](../img/generated/steel_magnetization.svg) | ![The effective relative permeability falls rapidly as the stack flux density rises from 0.6 to 1.5 T.](../img/generated/steel_permeability.svg) |

Why specify `IRON_FILL_FACTOR` here? Only 95% of the stack thickness
is steel. For flux parallel to the sheets, stem averages the flux densities
in the steel and the nonmagnetic insulation. At 582.98 A/m, for example,
the sheet carries 1.3588 T, but the stack average is about **1.291 T**.
We'll use the same factor in the [cores](cores.md) to calculate how
much steel they contain.

[`FerromagneticPermeability`][permeability] builds two splines, so you
can ask for the relative permeability given either *H* or *B*. The flat
part of the right-hand curve is deliberate: for stability in iterative
calculations, stem holds the permeability at its maximum towards zero
field instead of reproducing the initial rise.

### Iron losses

Suppose the flux density in a sheet varies sinusoidally. How much power
does the steel dissipate per kilogram? The Jordan model separates
hysteresis and eddy-current losses. For M270-50A we already have the two
coefficients:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:losses}}
```

With frequency *f* and peak flux density *B̂*, define
`r = f / (50 Hz)` and `b = B̂ / (1.5 T)`. The specific iron loss is

> *p*<sub>Fe</sub> = (*k*<sub>h</sub> *r* + *k*<sub>ec</sub> *r*²) *b*²

At 50 Hz and 1.5 T, both ratios are one. We can simply add the two
coefficients: **2.109 + 0.5977 = 2.7067 W/kg**.

### Putting the steel properties together

Add both functions to the material just as we did for copper's
temperature-dependent resistivity:

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:steel}}
```

**Optional experiment:** Keep the peak flux density at 1.5 T and double
the frequency. Will the losses double too? This time `eval` needs two inputs.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:iron_losses}}
```

<!-- tutorial: output -->
```text
50 Hz: 2.7067 W/kg
100 Hz: 6.6088 W/kg
```

The hysteresis loss doubles, but the eddy-current loss quadruples.
At 100 Hz we get **2 × 2.109 + 4 × 0.5977 = 6.6088 W/kg**.

![Specific iron losses increase quadratically with peak flux density at both 50 and 100 Hz.](../img/generated/steel_losses.svg)

What if your data sheet gives loss curves instead of coefficients?
stem can fit the two coefficients by least squares. The
[`stem_material` README][jordan] plots the model curves alongside
measured points at several frequencies.

[steel-data]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/database/Material/M270-50A.yaml
[permeability]: https://docs.rs/stem_material/0.5.1/stem_material/ferromagnetic_permeability/struct.FerromagneticPermeability.html
[jordan]: https://crates.io/crates/stem_material
