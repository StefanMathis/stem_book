# Serialisation and deserialisation

Once the [machine description](machine_description.md) works in Rust, you
can save it, load it in another program or edit its inputs without
recompiling. We will first save the FLS-364 V1 as a self-contained YAML
document and then load a database version that shares its material
definitions with other machines.

[`stem_machine`][stem-machine] provides serialisation and deserialisation
through its `serde` feature. [Serde][serde] supplies the Rust interfaces;
this chapter uses [`serde_yaml`][serde-yaml] to read and write YAML.

Run the worked example for this chapter from the book repository. It uses
the same [library layout](refactoring_our_cargo_project.md) as `my_machines`,
with additional dependencies for serialisation and a directory of YAML files.
The fragments below show parts of the
[serialisation program][serialization-source] and its
[persistence helpers][persistence-source].

## Save and reload a machine

Start with the `RotMachine` constructed in Rust. The companion example
serialises it to a YAML string and immediately deserialises that string as a
`RotMachine`. This is a *round trip*: the representation changes, but the
machine data should describe the same motor.

```rust
{{#include ../book_examples/src/persistence.rs:round_trip}}
```

Prefer comparing properties of the restored machine to comparing YAML text.
For example, the test evaluates the same stator phase resistance at **120 °C**
on both machines. That checks that the winding and its conductor's
temperature-dependent resistivity survived the round trip. In this test
excerpt, `motor` is the original machine and `restored` comes from
`yaml_round_trip`. The test imports `assert_abs_diff_eq!` from `approxim`.

```rust
{{#include ../book_examples/tests/serialization.rs:check_resistance}}
```

To save the YAML and read it back from disk, run these commands from the
book repository root. The export writes YAML to standard output and status
messages to standard error, so only the description goes into the file.

```console
cargo run --locked --manifest-path book_examples/Cargo.toml --example serialization > fls_364_v1.yaml
cargo run --locked --manifest-path book_examples/Cargo.toml --example serialization -- fls_364_v1.yaml
```

The second command reports `FLS-364 V1: geometric air gap 0.600 mm`. It
opens the file and deserialises it directly, without building the motor in
Rust first:

```rust
{{#include ../book_examples/src/persistence.rs:read_yaml}}
```

## Units and the YAML representation

The self-contained document starts with `name`, `stator` and `rotor`. Each
assembly contains a `core` and may contain a `winding`. A field such as the
core's `air_gap` includes a variant name, `SlottedAirGap` in this example,
followed by that variant's parameters. The variant tells the deserialiser
which concrete geometry to reconstruct. Here `air_gap` describes the shape
of a core's air-gap surface. stem calculates the rotary machine's geometric
air gap from the assembled geometry.

What about the [custom rotor slot](machine_description/slots.md#defining-your-own-slot)?
With `stem_machine`'s `serde` feature enabled, the [companion example][custom-slot]
derives `serde::Serialize` and `serde::Deserialize` for `CustomRotorSlot`
and adds `#[typetag::serde]` to its `impl Slot` block. This registers the
type so the reader can reconstruct it behind `Arc<dyn Slot>`. The dimensions
are fixed in Rust, so the YAML identifies the type but contains no point
coordinates. The program reading the file must include that implementation.

The round-trip example uses [`serialize_with_units`][with-units] to emit
unit strings for fields that support them. The exported
`stator.core.air_gap_radius` is `0.055 m`. Edit it to `55 mm` and re-run the
load command: it should report the same geometric air gap. You can also
write the bare number `0.055`, which this length field interprets in metres.
With a unit string the deserialiser can check the dimension; a bare number
has no explicit dimension to check. Angle fields such as `slot_angle` can
likewise distinguish `10 deg` from a bare value in radians.

For a hand-written file, use explicit units where the field supports them.
The unit parser also accepts expressions: the copper entry below uses
`1 / 56 m/MS` for the reference resistivity, equivalent to
`(1 / 56) × 10⁻⁶ Ω·m`. The database files use compact material definitions
such as `FirstOrderTaylor`; the serialiser may write a more detailed
representation of the same property.

## Reusing materials

An exported file is self-contained: it includes the material data needed
to reconstruct the machine. In a collection of machine descriptions,
repeating the copper or electrical-steel data in every file makes updates
harder. A [`serde_mosaic`][serde-mosaic] database stores those entries
separately and resolves references by name when it loads a machine.

In the database's FLS-364 V1, the winding's `conductor_material` contains
only `name: Copper`. The actual definition is in `Material/Copper.yaml`.
The reference temperature and the relative slope in this file set the same
temperature dependence used by the Rust example.

```yaml
{{#include ../book_examples/database/Material/Copper.yaml}}
```

The companion crate opens its database relative to its own `Cargo.toml`.
That way, all examples can share the same materials regardless of the
directory from which we run Cargo.

```rust
{{#include ../book_examples/src/persistence.rs:database}}
```

`read` takes the entry name, `FLS-364 V1`, and uses the expected
`RotMachine` type to locate and read the machine:

```rust
{{#include ../book_examples/examples/serialization.rs:read_database}}
```

<a id="motor-yaml-example"></a>

The [complete database entry][database-machine] is stored as
`RotMachine/FLS-364 V1.yaml`. It starts with a `RotMachine` key, unlike the
self-contained document, and its named materials must be resolved by the
database manager. The [database][database] uses the same M270-50A magnetisation
data and Jordan coefficients as the [Rust example](machine_description/materials.md#electrical-steel).
It also supplies properties such as heat capacity and thermal conductivity.

If you tried the [linear SPM motor](more_examples.md#linear-spm-motor),
compare its [database entry][linear-yaml] with the rotary example. It
starts with `LinMachine` and specifies `geometric_air_gap: 2 mm` explicitly.
The `surface_magnet_assembly` belongs to `rotor`, alongside `core`.

## Validation and troubleshooting

Valid YAML is only the first requirement. When a file fails to load, check
the input at three levels:

1. **Fields and units.** Check that required fields are present and that each
   unit matches its physical quantity. The example below deliberately puts
   kilograms in a length field.
2. **Component variants and references.** Check the spelling of tags such
   as `SlottedAirGap`. In a database entry, check that the referenced
   material exists under the name given in the machine file.
3. **Construction.** Deserialisation applies the same checks as construction
   in Rust. For example, setting the rotor's air-gap radius to `55 mm` would
   match the stator radius and reduce the geometric air gap to zero. The
   machine is rejected even though both lengths are valid.

```rust
{{#include ../book_examples/tests/serialization.rs:wrong_dimensions}}
```

[stem-machine]: https://docs.rs/stem_machine/0.2.0/stem_machine/#serialization-and-deserialization
[serde]: https://serde.rs/
[serde-yaml]: https://crates.io/crates/serde_yaml
[with-units]: https://docs.rs/dyn_quantity/0.6.2/dyn_quantity/quantity/serde_impl/fn.serialize_with_units.html
[serde-mosaic]: https://crates.io/crates/serde_mosaic
[database]: https://github.com/StefanMathis/stem_book/tree/main/book_examples/database
[database-machine]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/database/RotMachine/FLS-364%20V1.yaml
[linear-yaml]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/database/LinMachine/Linear%20SPM.yaml
[serialization-source]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/examples/serialization.rs
[persistence-source]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/src/persistence.rs
[custom-slot]: https://github.com/StefanMathis/stem_book/blob/main/book_examples/src/machines/fls_364_v1/custom_slot.rs
