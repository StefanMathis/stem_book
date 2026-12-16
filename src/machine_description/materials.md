# Materials

Start with the properties needed for the calculation at hand. The FLS-364 V1
uses electrical steel in both cores, copper in the stator conductors and
rotor cage, and ferrite in the interior magnets. Density is enough to
calculate the mass of a component once its material volume is known. To
calculate winding resistance, we also need the conductor's electrical
resistivity.

## Electrical steel: a constant property

`MassDensity` is a physical quantity from [`uom`](https://docs.rs/uom).
`MassDensity::new::<kilogram_per_cubic_meter>(7650.0)` attaches dimensions
to the numerical value. The unit in `new` specifies how to interpret the
input; the unit in `get` specifies how to express the result. The call to
`.into()` below wraps the density as a constant `VarQuantity<MassDensity>`,
the type that `Material` uses for this property whether it varies or stays
constant.

Append this function to `src/main.rs`, outside the existing `main`.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:steel}}
```

The example sets the name and density of M270-50A. `Material::default()`
supplies the other fields, so this is sufficient for core mass but is not
a full characterization of the steel. Both cores use the same description:
cloning an `Arc<Material>` shares the material rather than duplicating its
data. The core's [lamination fill factor](cores.md) is specified separately.

## Copper: from a reference value to a temperature law

At 20 °C, the copper in this example has resistivity `10⁻⁶/56 Ω·m`.
Start by storing that reference value as a constant. Evaluating it with
`eval(&[])` requires no operating inputs.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:constant_copper}}
```

For a comparison between cold and hot windings, replace the constant with a
first-order law:

> `ρ(T) = ρ_ref [1 + α(T − T_ref)]`

Here `T_ref` is an absolute temperature of 20 °C (293.15 K) and `α` is a
relative coefficient of `0.00393 K⁻¹`. A temperature **difference** of
100 °C is 100 K; the absolute temperatures passed to the function still
need the correct Celsius-to-kelvin conversion. `DynQuantity` carries
dimensions at runtime, allowing the function to accept a temperature and
return a resistivity. `VarQuantity` gives that function a physically typed
result and lets the same material interface accept either a constant or a
function.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:variable_copper}}
```

The `FirstOrderTaylor` coefficient is relative to the reference value:
at 120 °C the law gives `1.393` times the reference resistivity. You will
see the same ratio in the [stator phase resistance](machine.md#evaluate-properties).
The linear law is an approximation around the reference temperature.

## Ferrite: density and remanence

The magnet's density is used for mass. We can also store the ferrite's
remanent flux density, a material property used in magnetic calculations.
The same first-order form applies here with a different reference value
(0.43 T at 20 °C) and a negative coefficient (`−0.001733 K⁻¹`), so the
specified remanence decreases as temperature rises.

<!-- tutorial: append -->
```rust
{{#include ../../book_examples/src/fls_364_v1.rs:ferrite}}
```

The [database example](../serialization_and_deserialization.md#reusing-materials)
has richer descriptions, including tabulated electrical-steel permeability
and additional magnetic and thermal properties. The component geometry can
stay the same as you refine its material data.

**Optional experiment:** Replace only `main` with this function and run
`cargo run` to compare copper resistivity at the two temperatures.

<!-- tutorial: experiment -->
```rust
{{#include ../../book_examples/tutorial/experiments.rs:copper_resistivity}}
```
